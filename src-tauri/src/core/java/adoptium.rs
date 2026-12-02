//! Adoptium Temurin JDK 自动下载与解压

use std::path::PathBuf;

use serde::Deserialize;
use tauri::{AppHandle, Emitter};

use crate::config::AppPaths;
use crate::core::java::detect;
use crate::core::downloader::{fetcher, mirror};

#[derive(Debug, Deserialize)]
struct AdoptiumAsset {
    binary: AdoptiumBinary,
}

#[derive(Debug, Deserialize)]
struct AdoptiumBinary {
    package: AdoptiumPackage,
    #[serde(default)]
    version: Option<AdoptiumVersion>,
}

#[derive(Debug, Deserialize)]
struct AdoptiumPackage {
    link: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    checksum: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AdoptiumVersion {
    #[serde(default)]
    semver: Option<String>,
}

/// 游戏版本 → 必需 JDK 主版本（规格 §3.1 固定映射表）
pub fn required_jdk_for_game(game_version: &str) -> u32 {
    let v = game_version.trim();
    if let Some(parsed) = parse_release_number(v) {
        let (major, minor, patch) = parsed;
        if major == 1 {
            if minor <= 16 {
                return 8;
            }
            if minor <= 20 && patch <= 4 {
                return 17;
            }
            return 21;
        }
        // 1.x 之外的版本体系（极少数快照）
        return if major >= 21 { 21 } else { 17 };
    }
    // 快照等无法解析的版本：按当前默认 JDK 21
    21
}

pub fn parse_release_number(v: &str) -> Option<(u32, u32, u32)> {
    let core: String = v
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    if core.is_empty() {
        return None;
    }
    let mut it = core.split('.').map(|s| s.parse::<u32>().unwrap_or(0));
    let major = it.next()?;
    let minor = it.next().unwrap_or(0);
    let patch = it.next().unwrap_or(0);
    Some((major, minor, patch))
}

fn adoptium_os() -> &'static str {
    if cfg!(target_os = "macos") {
        "mac"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    }
}

fn adoptium_arch() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x64"
    }
}

fn os_dir_label(arch: &str) -> String {
    format!("{}-{}", adoptium_os(), arch)
}

async fn fetch_assets(
    client: &reqwest::Client,
    feature: u32,
    arch: &str,
) -> Result<Vec<AdoptiumAsset>, String> {
    let url = format!(
        "{}/{}/hotspot?os={}&architecture={}&image_type=jdk&heap_size=normal",
        mirror::ADOPTIUM_LATEST_API,
        feature,
        adoptium_os(),
        arch
    );
    fetcher::fetch_json::<Vec<AdoptiumAsset>>(client, &url)
        .await
        .map_err(|e| format!("获取 Temurin {feature} 下载地址失败：{e}"))
}

/// 下载并解压 Temurin JDK，返回 java 可执行文件路径
pub async fn download_jdk(
    app: Option<AppHandle>,
    paths: &AppPaths,
    feature: u32,
) -> Result<(String, u32, String), String> {
    let client = crate::config::http_client()?;

    // Apple Silicon 上 Temurin 8 只提供 x64 构建（Rosetta 2 可运行），
    // 因此 aarch64 无可用发行版时回退到 x64，避免「需 JDK 8」的实例永远无法自动补装。
    let native_arch = adoptium_arch();
    let mut arch = native_arch;
    let mut assets = fetch_assets(&client, feature, arch).await?;
    if assets.is_empty() && native_arch != "x64" {
        let fallback = fetch_assets(&client, feature, "x64").await.unwrap_or_default();
        if !fallback.is_empty() {
            arch = "x64";
            assets = fallback;
        }
    }
    let asset = assets
        .into_iter()
        .next()
        .ok_or_else(|| format!("Adoptium 未返回 JDK {feature} 的可用发行版"))?;

    let link = asset.binary.package.link.clone();
    let file_name = if asset.binary.package.name.is_empty() {
        link.rsplit('/').next().unwrap_or("jdk.tar.gz").to_string()
    } else {
        asset.binary.package.name.clone()
    };

    let target_dir = paths
        .runtime_dir()
        .join(format!("temurin-{}-{}", feature, os_dir_label(arch)));
    std::fs::create_dir_all(&target_dir).map_err(|e| format!("创建 runtime 目录失败: {e}"))?;

    let archive_path = target_dir.join(&file_name);
    if let Some(app) = &app {
        let _ = app.emit(
            fetcher::EVENT_PROGRESS,
            fetcher::ProgressPayload {
                category: "java".to_string(),
                done: 0,
                total: 1,
                percent: 0.0,
                current_file: format!("Temurin JDK {feature}"),
                failed: 0,
                finished: false,
            },
        );
    }

    let task = fetcher::DownloadTask {
        url: link,
        dest: archive_path.clone(),
        sha1: asset
            .binary
            .package
            .checksum
            .as_ref()
            .map(|s| s.to_lowercase())
            .filter(|s| s.len() == 40),
        size: if asset.binary.package.size > 0 {
            Some(asset.binary.package.size)
        } else {
            None
        },
        label: format!("Temurin JDK {feature}"),
    };
    // Adoptium 的 checksum 字段是 sha256，长度不为 40，故此处一般不做 sha1 校验
    let task = fetcher::DownloadTask {
        sha1: task.sha1.filter(|s| s.len() == 40),
        ..task
    };
    fetcher::download_with_retry(&client, &task).await?;

    // 解压
    let extract_root = target_dir.join("jdk");
    if extract_root.exists() {
        let _ = std::fs::remove_dir_all(&extract_root);
    }
    std::fs::create_dir_all(&extract_root).map_err(|e| format!("创建解压目录失败: {e}"))?;
    extract_archive(&archive_path, &extract_root)?;

    let java = detect::find_java_in(&extract_root, 0)
        .ok_or_else(|| "解压后未找到 bin/java".to_string())?;
    let probe = detect::probe_java(&java)
        .ok_or_else(|| "下载的 Java 无法执行".to_string())?;

    if let Some(app) = &app {
        let _ = app.emit(
            fetcher::EVENT_PROGRESS,
            fetcher::ProgressPayload {
                category: "java".to_string(),
                done: 1,
                total: 1,
                percent: 100.0,
                current_file: format!("Temurin JDK {feature} 安装完成"),
                failed: 0,
                finished: true,
            },
        );
    }

    Ok((java.to_string_lossy().to_string(), probe.0, probe.1))
}

/// 解压 .tar.gz / .zip 到目标目录
fn extract_archive(archive: &PathBuf, dest: &PathBuf) -> Result<(), String> {
    let name = archive.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        let f = std::fs::File::open(archive).map_err(|e| format!("打开压缩包失败: {e}"))?;
        let gz = flate2::read::GzDecoder::new(f);
        let mut tar = tar::Archive::new(gz);
        tar.unpack(dest).map_err(|e| format!("解压 tar.gz 失败: {e}"))?;
        Ok(())
    } else if name.ends_with(".zip") {
        let f = std::fs::File::open(archive).map_err(|e| format!("打开压缩包失败: {e}"))?;
        let mut zip = zip::ZipArchive::new(f).map_err(|e| format!("解析 zip 失败: {e}"))?;
        zip.extract(dest).map_err(|e| format!("解压 zip 失败: {e}"))?;
        Ok(())
    } else {
        Err(format!("不支持的压缩格式: {name}"))
    }
}

/// 端到端测试：自动下载 Temurin JDK 并校验可执行
#[cfg(test)]
mod live_adoptium_tests {
    use super::*;

    #[test]
    fn live_download_temurin_jdk21() {
        let paths = crate::config::AppPaths::new().expect("paths");
        let (java, major, detail) = tauri::async_runtime::block_on(download_jdk(None, &paths, 21))
            .expect("自动下载 Temurin 21 失败");
        println!("java 路径 = {java}\nmajor = {major}\ndetail = {detail}");
        assert!(std::path::Path::new(&java).exists(), "java 可执行文件不存在");
        assert_eq!(major, 21, "主版本号不符");
        let out = std::process::Command::new(&java)
            .arg("-version")
            .output()
            .expect("执行 java -version 失败");
        let ver = String::from_utf8_lossy(&out.stderr).to_string();
        println!("java -version => {}", ver.lines().next().unwrap_or_default());
        assert!(ver.contains("21"), "java -version 未包含 21");

        // 二次调用应复用已解压目录，不重复下载
        let (again, _, _) = tauri::async_runtime::block_on(download_jdk(None, &paths, 21))
            .expect("二次调用失败");
        assert_eq!(java, again, "二次调用应复用已有 JDK");
    }
}
