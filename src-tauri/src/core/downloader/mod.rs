//! 下载编排：原版安装、资源索引、Fabric 加载器

pub mod fetcher;
pub mod mirror;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::AppHandle;

use crate::config::AppPaths;
use crate::core::version::{
    fetch_version_detail, maven_path, merge_inherited, rules_allow, Library, VersionDetail,
    VersionEntry,
};
use fetcher::{download_all, fetch_json, fetch_text, DownloadTask};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct InstallReport {
    pub version: String,
    pub game_ok: bool,
    pub libraries_total: usize,
    pub assets_total: usize,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct AssetIndexFile {
    #[serde(default)]
    pub objects: HashMap<String, AssetObject>,
}

#[derive(Debug, Clone, Deserialize)]
struct AssetObject {
    pub hash: String,
    #[serde(default)]
    pub size: u64,
}

/// 构造单个库的下载任务
fn library_task(lib: &Library, paths: &AppPaths, source: &str) -> Option<DownloadTask> {
    // 1) 现代格式：downloads.artifact
    if let Some(a) = lib.artifact() {
        let rel = a.path.clone().unwrap_or_else(|| maven_path(&lib.name));
        return Some(DownloadTask {
            url: mirror::rewrite(&a.url, source),
            dest: paths.libraries_dir().join(&rel),
            sha1: a.sha1.clone(),
            size: a.size,
            label: rel,
        });
    }
    // 2) 带 natives 分类的库（1.18 及更早）
    if let Some((_, a)) = lib.native_classifier() {
        let rel = a.path.clone().unwrap_or_else(|| maven_path(&lib.name));
        return Some(DownloadTask {
            url: mirror::rewrite(&a.url, source),
            dest: paths.libraries_dir().join(&rel),
            sha1: a.sha1.clone(),
            size: a.size,
            label: rel,
        });
    }
    // 3) 仅有 maven base url（旧格式 / Fabric profile）
    if let Some(base) = &lib.url {
        let rel = maven_path(&lib.name);
        return Some(DownloadTask {
            url: format!("{}{}", base.trim_end_matches('/'), format!("/{rel}")),
            dest: paths.libraries_dir().join(&rel),
            sha1: None,
            size: None,
            label: rel,
        });
    }
    None
}

/// 安装（下载）一个原版版本
pub async fn install_version(
    app: Option<AppHandle>,
    paths: &AppPaths,
    source: &str,
    entry: &VersionEntry,
) -> Result<InstallReport, String> {
    let client = crate::config::http_client()?;
    let detail = fetch_version_detail(&client, paths, source, &entry.url, &entry.id).await?;

    let mut report = InstallReport {
        version: entry.id.clone(),
        ..Default::default()
    };

    // ---- 1. 游戏核心 jar ----
    if let Some(client_dl) = detail.downloads.as_ref().and_then(|d| d.client.as_ref()) {
        let dest = paths.version_jar(&entry.id);
        let task = DownloadTask {
            url: mirror::rewrite(&client_dl.url, source),
            dest,
            sha1: client_dl.sha1.clone(),
            size: client_dl.size,
            label: format!("{}.jar", entry.id),
        };
        let (ok, errs) = download_all(app.clone(), vec![task], "game", 1).await;
        report.game_ok = ok == 1;
        report.errors.extend(errs);
    } else {
        return Err(format!("版本 {} 缺少 client jar 下载信息", entry.id));
    }

    // ---- 2. 依赖库 ----
    let mut tasks: Vec<DownloadTask> = Vec::new();
    for lib in &detail.libraries {
        if !rules_allow(&lib.rules) {
            continue;
        }
        if let Some(t) = library_task(lib, paths, source) {
            if !tasks.iter().any(|x| x.dest == t.dest) {
                tasks.push(t);
            }
        }
    }
    report.libraries_total = tasks.len();
    let (_, errs) = download_all(app.clone(), tasks, "libraries", fetcher::DEFAULT_CONCURRENCY).await;
    report.errors.extend(errs);

    // ---- 3. 资源索引 + 资源对象 ----
    if let Some(idx) = &detail.asset_index {
        let idx_path = paths.assets_dir().join("indexes").join(format!("{}.json", idx.id));
        let task = DownloadTask {
            url: mirror::rewrite(&idx.url, source),
            dest: idx_path.clone(),
            sha1: idx.sha1.clone(),
            size: idx.size,
            label: format!("assets/indexes/{}.json", idx.id),
        };
        let (ok, errs) = download_all(app.clone(), vec![task], "assets", 1).await;
        report.errors.extend(errs);
        if ok == 1 {
            if let Ok(text) = std::fs::read_to_string(&idx_path) {
                if let Ok(f) = serde_json::from_str::<AssetIndexFile>(&text) {
                    let mut asset_tasks: Vec<DownloadTask> = Vec::new();
                    for (_name, obj) in f.objects {
                        let rel = mirror::asset_object_relative(&obj.hash);
                        let dest = paths.assets_dir().join(&rel);
                        if dest.exists() {
                            continue;
                        }
                        asset_tasks.push(DownloadTask {
                            url: mirror::rewrite(
                                &format!("{}/{}", mirror::OFFICIAL_RESOURCES, rel.replace("objects/", "")),
                                source,
                            ),
                            dest,
                            sha1: Some(obj.hash.clone()),
                            size: Some(obj.size),
                            label: rel,
                        });
                    }
                    report.assets_total = asset_tasks.len();
                    let (_, errs) =
                        download_all(app.clone(), asset_tasks, "assets", fetcher::DEFAULT_CONCURRENCY)
                            .await;
                    report.errors.extend(errs);
                }
            }
        }
    }

    Ok(report)
}

/// 判断某个版本是否已安装完整
pub fn is_version_installed(paths: &AppPaths, version: &str) -> bool {
    paths.version_json(version).exists() && paths.version_jar(version).exists()
}

// ---------- Fabric ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FabricLoaderOption {
    pub version: String,
    pub stable: bool,
}

pub async fn fabric_loader_versions(game_version: &str) -> Result<Vec<FabricLoaderOption>, String> {
    let client = crate::config::http_client()?;
    let url = format!("{}/versions/loader/{}", mirror::FABRIC_META, game_version);
    let raw: Vec<Value> = fetch_json(&client, &url).await?;
    let mut out = Vec::new();
    for item in raw {
        let loader = item.get("loader");
        let version = loader
            .and_then(|l| l.get("version"))
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let stable = loader
            .and_then(|l| l.get("stable"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if !version.is_empty() {
            out.push(FabricLoaderOption { version, stable });
        }
    }
    Ok(out)
}

/// 安装 Fabric：下载 profile json + 全部库
pub async fn install_fabric(
    app: Option<AppHandle>,
    paths: &AppPaths,
    source: &str,
    game_version: &str,
    loader_version: &str,
) -> Result<String, String> {
    let client = crate::config::http_client()?;
    // 确保原版已就绪
    if !paths.version_json(game_version).exists() {
        return Err(format!("请先下载原版 {game_version}"));
    }
    let url = format!(
        "{}/versions/loader/{}/{}/profile/json",
        mirror::FABRIC_META,
        game_version,
        loader_version
    );
    let text = fetch_text(&client, &url).await?;
    let profile: VersionDetail =
        serde_json::from_str(&text).map_err(|e| format!("Fabric profile 解析失败: {e}"))?;

    let dest = crate::core::version::fabric_profile_path(paths, game_version);
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建目录失败: {e}"))?;
    }
    std::fs::write(&dest, &text).map_err(|e| format!("写入 Fabric profile 失败: {e}"))?;

    // 下载 Fabric 依赖库
    let mut tasks: Vec<fetcher::DownloadTask> = Vec::new();
    for lib in &profile.libraries {
        if !rules_allow(&lib.rules) {
            continue;
        }
        if let Some(t) = library_task(lib, paths, source) {
            if !tasks.iter().any(|x| x.dest == t.dest) {
                tasks.push(t);
            }
        }
    }
    let (_, errs) = download_all(app, tasks, "libraries", fetcher::DEFAULT_CONCURRENCY).await;
    if !errs.is_empty() {
        return Err(format!("Fabric 库下载失败: {}", errs.join("; ")));
    }
    // profile 以「游戏版本」命名落盘（versions/<game>/fabric-profile.json），
    // 启动时由 load_merged_detail(meta.version) 合并，因此这里返回游戏版本号，
    // 供前端写入实例的 version 字段（loader=fabric + loaderVersion 另行记录）。
    crate::core::logging::log_line(&format!(
        "Fabric 加载器 {} 已安装到 {}（profile id = {}）",
        loader_version, game_version, profile.id
    ));
    Ok(game_version.to_string())
}

/// 读取本地 Fabric profile 并合并到原版详情
pub fn load_merged_detail(paths: &AppPaths, version: &str) -> Result<VersionDetail, String> {
    let mut base = crate::core::version::read_local_version_detail(paths, version)
        .ok_or_else(|| format!("缺少版本 {version} 的版本文件，请先完成下载"))?;
    if let Ok(text) = std::fs::read_to_string(crate::core::version::fabric_profile_path(paths, version))
    {
        if let Ok(profile) = serde_json::from_str::<VersionDetail>(&text) {
            merge_inherited(&mut base, &profile);
        }
    }
    Ok(base)
}

/// 端到端联网测试：完整下载 1.21.4（client jar + 依赖库 + 资源）
#[cfg(test)]
mod live_download_tests {
    use super::*;
    use crate::core::version;

    #[test]
    fn live_install_1_21_4_official() {
        let paths = crate::config::AppPaths::new().expect("paths");
        let client = crate::config::http_client().expect("client");
        let manifest = tauri::async_runtime::block_on(version::load_manifest(&client, &paths, "official", true))
            .expect("manifest");
        let entry = manifest
            .versions
            .iter()
            .find(|v| v.id == "1.21.4")
            .expect("1.21.4 不在清单中")
            .clone();

        let report = tauri::async_runtime::block_on(install_version(None, &paths, "official", &entry))
            .expect("下载失败");

        println!("report = {:?}", report);
        assert!(report.game_ok, "client jar 下载失败");
        assert!(report.libraries_total > 50, "依赖库数量异常: {}", report.libraries_total);
        let objects_dir = paths.assets_dir().join("objects");
        let prefix_dirs = std::fs::read_dir(&objects_dir).map(|d| d.count()).unwrap_or(0);
        let index_file = paths.assets_dir().join("indexes").join("19.json");
        println!(
            "assets/objects 前缀目录数 = {}，assets/indexes/19.json 存在 = {}",
            prefix_dirs,
            index_file.exists()
        );
        assert!(prefix_dirs > 0, "assets/objects 为空");
        assert!(index_file.exists(), "assets 索引文件未落盘");
        assert!(report.errors.is_empty(), "存在错误: {:?}", report.errors);
        assert!(paths.version_jar("1.21.4").exists(), "client jar 未落盘");
    }
}

/// 镜像源联通性测试：通过 BMCLAPI 拉取清单与 1.21.4 版本元数据
#[cfg(test)]
mod live_mirror_tests {
    use super::*;
    use crate::core::version;

    #[test]
    fn live_bmclapi_manifest() {
        let paths = crate::config::AppPaths::new().expect("paths");
        let client = crate::config::http_client().expect("client");
        let manifest = tauri::async_runtime::block_on(version::load_manifest(&client, &paths, "bmclapi", true))
            .expect("BMCLAPI 清单拉取失败");
        assert!(manifest.versions.iter().any(|v| v.id == "1.21.4"));
        let entry = manifest.versions.iter().find(|v| v.id == "1.20.1").expect("缺 1.20.1").clone();
        let detail = tauri::async_runtime::block_on(version::fetch_version_detail(
            &client, &paths, "bmclapi", &entry.url, "1.20.1",
        ))
        .expect("BMCLAPI 版本元数据下载失败");
        println!("bmclapi 1.20.1: libraries={} java={:?}", detail.libraries.len(),
            detail.java_version.as_ref().map(|j| j.major_version));
        assert!(!detail.main_class.is_empty());

        // 通过 BMCLAPI 真实下载 1.20.1 客户端 jar，验证镜像直链改写 + sha1 校验
        let paths = crate::config::AppPaths::new().expect("paths");
        let downloads = detail.downloads.clone().expect("缺少 downloads 字段");
        let client_art = downloads.client.clone().expect("缺少 client 下载项");
        let raw_url = client_art.url.clone();
        let sha1 = client_art.sha1.clone();
        let dest = paths
            .version_jar("1.20.1")
            .with_file_name("1.20.1-bmclapi-check.jar");
        if dest.exists() {
            let _ = std::fs::remove_file(&dest);
        }
        let task = crate::core::downloader::fetcher::DownloadTask {
            url: mirror::rewrite(&raw_url, "bmclapi"),
            dest: dest.clone(),
            sha1: sha1.clone(),
            size: client_art.size,
            label: "1.20.1 client.jar (bmclapi)".to_string(),
        };
        let (done, errors) = tauri::async_runtime::block_on(
            crate::core::downloader::fetcher::download_all(None, vec![task], "game", 4),
        );
        println!(
            "bmclapi 客户端下载 done={done} errors={errors:?} 大小={:?}",
            std::fs::metadata(&dest).map(|m| m.len())
        );
        assert_eq!(done, 1, "BMCLAPI 下载客户端 jar 失败: {errors:?}");
        assert_eq!(
            crate::core::downloader::fetcher::file_sha1(&dest).expect("计算 sha1 失败"),
            sha1.expect("清单缺少 sha1"),
            "BMCLAPI 下载文件 sha1 与清单不一致"
        );
        let _ = std::fs::remove_file(&dest);
    }

    /// 验收 3：BMCLAPI 镜像全量安装 1.21.4（client jar + libraries + assets），
    /// 在隔离的临时数据根下执行，全部文件的 sha1 均由下载器校验，
    /// 只要 errors 为空即代表无 sha1 失败；结束后清理临时目录。
    #[test]
    fn live_full_install_1_21_4_bmclapi() {
        let base = crate::config::AppPaths::new().expect("paths").root;
        let root = base.join("selftest-bmclapi");
        let _ = std::fs::remove_dir_all(&root);
        let paths = crate::config::AppPaths::with_root(root.clone());
        let client = crate::config::http_client().expect("client");
        let manifest =
            tauri::async_runtime::block_on(version::load_manifest(&client, &paths, "bmclapi", true))
                .expect("BMCLAPI 清单拉取失败");
        let entry = manifest
            .versions
            .iter()
            .find(|v| v.id == "1.21.4")
            .expect("清单缺少 1.21.4")
            .clone();
        let report = tauri::async_runtime::block_on(crate::core::downloader::install_version(
            None, &paths, "bmclapi", &entry,
        ))
        .expect("BMCLAPI 全量安装 1.21.4 失败");
        println!(
            "bmclapi 全量 1.21.4: game_ok={} libraries={} assets={} errors={}",
            report.game_ok,
            report.libraries_total,
            report.assets_total,
            report.errors.len()
        );
        assert!(report.game_ok, "客户端 jar 未下载成功");
        assert!(
            report.errors.is_empty(),
            "存在下载或 sha1 校验失败: {:?}",
            report.errors
        );
        assert!(paths.version_jar("1.21.4").exists(), "缺少客户端 jar");
        assert!(paths.assets_dir().exists(), "缺少 assets 目录");
        assert!(report.assets_total > 100, "资源文件数量异常偏少");
        let _ = std::fs::remove_dir_all(&root);
    }
}

/// 端到端测试：Fabric 加载器元数据拉取、profile 合并、库下载与实例绑定
#[cfg(test)]
mod live_fabric_tests {
    use super::*;

    #[test]
    fn live_install_fabric_1_21_4() {
        let paths = crate::config::AppPaths::new().expect("paths");
        let options = tauri::async_runtime::block_on(fabric_loader_versions("1.21.4"))
            .expect("拉取 Fabric 加载器版本失败");
        println!("Fabric 1.21.4 可用加载器数 = {}", options.len());
        assert!(!options.is_empty(), "Fabric 未返回可用加载器版本");
        let loader = options
            .iter()
            .find(|o| o.stable)
            .or_else(|| options.first())
            .expect("无加载器版本")
            .version
            .clone();
        println!("选用加载器版本 = {loader}");

        let version_id = tauri::async_runtime::block_on(install_fabric(
            None,
            &paths,
            "official",
            "1.21.4",
            &loader,
        ))
        .expect("Fabric 安装失败");
        println!("install_fabric 返回 = {version_id}");
        assert_eq!(version_id, "1.21.4", "返回值应为游戏版本号");

        let merged = load_merged_detail(&paths, &version_id).expect("合并版本 json 失败");
        println!(
            "合并后 mainClass = {}，libraries = {}",
            merged.main_class,
            merged.libraries.len()
        );
        assert!(
            merged.main_class.contains("KnotClient"),
            "Fabric 合并后主类应为 KnotClient，实际 {}",
            merged.main_class
        );
        assert!(merged.libraries.len() > 10, "Fabric 依赖库数量异常");
    }
}
