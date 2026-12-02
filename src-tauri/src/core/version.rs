//! 版本清单与版本 JSON 解析

use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::config::AppPaths;
use crate::core::downloader::fetcher::{download_simple, fetch_json, fetch_text};
use crate::core::downloader::mirror;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionManifest {
    pub latest: LatestVersions,
    pub versions: Vec<VersionEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LatestVersions {
    pub release: String,
    pub snapshot: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionEntry {
    pub id: String,
    /// 官方清单字段名为 `type`，前端按 camelCase 读取 `versionType`
    #[serde(rename = "versionType", alias = "type")]
    pub version_type: String,
    pub url: String,
    #[serde(default)]
    pub time: Option<String>,
    #[serde(default)]
    pub release_time: Option<String>,
    #[serde(default)]
    pub sha1: Option<String>,
    #[serde(default)]
    pub compliance_level: Option<u32>,
}

impl VersionEntry {
    /// 类型展示名
    pub fn type_label(&self) -> &'static str {
        match self.version_type.as_str() {
            "release" => "正式版",
            "snapshot" => "快照",
            "old_beta" => "远古 beta",
            "old_alpha" => "远古 alpha",
            _ => "未知",
        }
    }
}

// ---------- 版本 JSON ----------

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VersionDetail {
    #[serde(default)]
    pub id: String,
    #[serde(default, rename = "mainClass")]
    pub main_class: String,
    #[serde(default, rename = "minecraftArguments")]
    pub minecraft_arguments: Option<String>,
    #[serde(default)]
    pub arguments: Option<Arguments>,
    #[serde(default, rename = "assetIndex")]
    pub asset_index: Option<AssetIndex>,
    #[serde(default)]
    pub assets: Option<String>,
    #[serde(default)]
    pub downloads: Option<Downloads>,
    #[serde(default)]
    pub libraries: Vec<Library>,
    #[serde(default, rename = "javaVersion")]
    pub java_version: Option<JavaVersion>,
    #[serde(default, rename = "type")]
    pub version_type: Option<String>,
    #[serde(default, rename = "inheritsFrom")]
    pub inherits_from: Option<String>,
    #[serde(default)]
    pub release_time: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Arguments {
    #[serde(default)]
    pub game: Vec<serde_json::Value>,
    #[serde(default)]
    pub jvm: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AssetIndex {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub sha1: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub total_size: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Downloads {
    #[serde(default)]
    pub client: Option<Artifact>,
    #[serde(default)]
    pub server: Option<Artifact>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Artifact {
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub sha1: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
    #[serde(default)]
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LibraryDownloads {
    #[serde(default)]
    pub artifact: Option<Artifact>,
    #[serde(default)]
    pub classifiers: Option<HashMap<String, Artifact>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Library {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub downloads: Option<LibraryDownloads>,
    #[serde(default)]
    pub natives: Option<HashMap<String, String>>,
    #[serde(default)]
    pub rules: Option<Vec<Rule>>,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Rule {
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub os: Option<OsInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OsInfo {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub arch: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct JavaVersion {
    #[serde(default)]
    pub component: Option<String>,
    #[serde(default)]
    pub major_version: u32,
}

/// 当前操作系统在 Mojang 规则中的名字
pub fn current_os_name() -> &'static str {
    if cfg!(target_os = "macos") {
        "osx"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    }
}

pub fn current_os_arch() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x64"
    }
}

/// 判断库在当前系统下是否适用
pub fn rules_allow(rules: &Option<Vec<Rule>>) -> bool {
    let rules = match rules {
        None => return true,
        Some(r) if r.is_empty() => return true,
        Some(r) => r,
    };
    let mut allow = false;
    for rule in rules {
        let mut matched = true;
        if let Some(os) = &rule.os {
            if let Some(name) = &os.name {
                if name != current_os_name() {
                    matched = false;
                }
            }
            if let Some(arch) = &os.arch {
                let cur = if cfg!(target_arch = "aarch64") { "arm64" } else { "x86_64" };
                if arch != cur && arch != current_os_arch() {
                    matched = false;
                }
            }
        }
        if matched {
            allow = rule.action != "disallow";
        }
    }
    allow
}

impl Library {
    /// 该库是否需要解压 natives
    pub fn native_classifier(&self) -> Option<(String, Artifact)> {
        let os_key = current_os_name();
        let natives = self.natives.as_ref()?;
        let classifier = natives.get(os_key)?;
        let downloads = self.downloads.as_ref()?;
        let classifiers = downloads.classifiers.as_ref()?;
        let artifact = classifiers.get(classifier)?;
        Some((classifier.clone(), artifact.clone()))
    }

    /// 是否为 natives 库（新版以普通 artifact 形式下发）
    pub fn is_native_library(&self) -> bool {
        self.natives.is_some() || self.name.contains(":natives-")
    }

    pub fn artifact(&self) -> Option<Artifact> {
        self.downloads.as_ref()?.artifact.clone()
    }
}

/// 从 maven 坐标推导路径：group:artifact:version[:classifier]
pub fn maven_path(name: &str) -> String {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 {
        return name.replace(':', "/");
    }
    let group = parts[0].replace('.', "/");
    let artifact = parts[1];
    let version = parts[2];
    let ext = if parts.len() >= 4 && parts[3] == "natives-osx" {
        "jar"
    } else {
        "jar"
    };
    format!("{group}/{artifact}/{version}/{artifact}-{version}.{ext}")
}

// ---------- 网络请求 ----------

/// 读取版本清单：优先本地缓存，force 时刷新；刷新失败仍返回缓存
pub async fn load_manifest(
    client: &reqwest::Client,
    paths: &AppPaths,
    source: &str,
    force: bool,
) -> Result<VersionManifest, String> {
    let cache = paths.manifest_cache();
    if !force && cache.exists() {
        if let Ok(text) = std::fs::read_to_string(&cache) {
            if let Ok(m) = serde_json::from_str::<VersionManifest>(&text) {
                if !m.versions.is_empty() {
                    return Ok(m);
                }
            }
        }
    }
    let url = mirror::manifest_url(mirror::normalize_source(source));
    match fetch_text(client, &url).await {
        Ok(text) => {
            let manifest: VersionManifest =
                serde_json::from_str(&text).map_err(|e| format!("清单解析失败: {e}"))?;
            if let Some(parent) = cache.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(&cache, &text);
            Ok(manifest)
        }
        Err(e) => {
            // 回退到缓存
            if cache.exists() {
                if let Ok(text) = std::fs::read_to_string(&cache) {
                    if let Ok(m) = serde_json::from_str::<VersionManifest>(&text) {
                        return Ok(m);
                    }
                }
            }
            Err(e)
        }
    }
}

/// 下载并缓存版本 json，返回解析结果
pub async fn fetch_version_detail(
    client: &reqwest::Client,
    paths: &AppPaths,
    source: &str,
    entry_url: &str,
    version_id: &str,
) -> Result<VersionDetail, String> {
    let dest = paths.version_json(version_id);
    let rewritten = mirror::rewrite(entry_url, mirror::normalize_source(source));
    // 本地已有合法 json 则跳过下载
    if dest.exists() {
        if let Ok(text) = std::fs::read_to_string(&dest) {
            if let Ok(d) = serde_json::from_str::<VersionDetail>(&text) {
                if !d.main_class.is_empty() {
                    return Ok(d);
                }
            }
        }
    }
    download_simple(client, &rewritten, &dest, None, None, version_id).await?;
    let text = std::fs::read_to_string(&dest).map_err(|e| format!("读取版本 json 失败: {e}"))?;
    serde_json::from_str::<VersionDetail>(&text).map_err(|e| format!("版本 json 解析失败: {e}"))
}

/// 只从本地读取版本 json（不联网）
pub fn read_local_version_detail(paths: &AppPaths, version_id: &str) -> Option<VersionDetail> {
    let dest = paths.version_json(version_id);
    let text = std::fs::read_to_string(dest).ok()?;
    serde_json::from_str::<VersionDetail>(&text).ok()
}

/// 合并 Fabric profile 到原版版本详情（libraries 追加、mainClass 覆盖）
pub fn merge_inherited(base: &mut VersionDetail, child: &VersionDetail) {
    if !child.main_class.is_empty() {
        base.main_class = child.main_class.clone();
    }
    for lib in &child.libraries {
        if !base.libraries.iter().any(|l| l.name == lib.name) {
            base.libraries.push(lib.clone());
        }
    }
    if child.arguments.is_some() {
        let base_args = base.arguments.get_or_insert_with(Arguments::default);
        if let Some(child_args) = &child.arguments {
            for a in &child_args.game {
                if !base_args.game.contains(a) {
                    base_args.game.push(a.clone());
                }
            }
            for a in &child_args.jvm {
                if !base_args.jvm.contains(a) {
                    base_args.jvm.push(a.clone());
                }
            }
        }
    }
    if base.asset_index.is_none() {
        base.asset_index = child.asset_index.clone();
    }
    if base.java_version.is_none() {
        base.java_version = child.java_version.clone();
    }
    if base.downloads.is_none() {
        base.downloads = child.downloads.clone();
    }
}

/// Fabric profile 路径
pub fn fabric_profile_path(paths: &AppPaths, instance_version_id: &str) -> PathBuf {
    paths
        .versions_dir()
        .join(instance_version_id)
        .join("fabric-profile.json")
}

/// 需要下载的库任务由 downloader 模块构造
pub fn library_relative_path(lib: &Library) -> Option<String> {
    if let Some(a) = lib.artifact() {
        if let Some(p) = a.path {
            return Some(p);
        }
    }
    if let Some((_, a)) = lib.native_classifier() {
        if let Some(p) = a.path {
            return Some(p);
        }
    }
    Some(maven_path(&lib.name))
}

pub async fn fetch_json_generic<T: serde::de::DeserializeOwned>(
    client: &reqwest::Client,
    url: &str,
) -> Result<T, String> {
    fetch_json(client, url).await
}

/// 联网集成测试：需外网可访问 Mojang / BMCLAPI
#[cfg(test)]
mod live_tests {
    use super::*;

    #[test]
    fn live_manifest_and_version_detail() {
        let paths = crate::config::AppPaths::new().expect("初始化数据目录失败");
        let client = crate::config::http_client().expect("HTTP 客户端初始化失败");

        let manifest = tauri::async_runtime::block_on(load_manifest(&client, &paths, "official", true))
            .expect("拉取版本清单失败");
        assert!(manifest.versions.len() > 100, "清单条目过少: {}", manifest.versions.len());
        let entry = manifest
            .versions
            .iter()
            .find(|v| v.id == "1.21.4")
            .expect("清单中缺少 1.21.4");
        assert_eq!(entry.version_type, "release");
        assert!(entry.url.contains("1.21.4.json"));

        let detail = tauri::async_runtime::block_on(fetch_version_detail(
            &client, &paths, "official", &entry.url, "1.21.4",
        ))
        .expect("下载 1.21.4 版本元数据失败");
        assert_eq!(detail.id, "1.21.4");
        assert!(!detail.main_class.is_empty(), "mainClass 为空");
        assert!(!detail.libraries.is_empty(), "libraries 为空");
        println!(
            "1.21.4: libraries={} client_jar={} java={:?} assets={:?}",
            detail.libraries.len(),
            detail.downloads.as_ref().and_then(|d| d.client.as_ref()).is_some(),
            detail.java_version.as_ref().map(|j| j.major_version),
            detail.asset_index.as_ref().map(|a| a.id.clone())
        );
    }
}

#[cfg(test)]
mod manifest_entry_tests {
    use super::*;

    /// 官方清单字段为 `type`，传给前端时必须序列化为 `versionType`，
    /// 否则下载中心四类分组全部退化为兜底分组。
    #[test]
    fn version_entry_type_field_roundtrip() {
        let raw = r#"{"id":"1.21.4","type":"release","url":"https://x/1.21.4.json"}"#;
        let entry: VersionEntry = serde_json::from_str(raw).expect("解析清单条目失败");
        assert_eq!(entry.version_type, "release");

        let out = serde_json::to_value(&entry).expect("序列化清单条目失败");
        assert_eq!(
            out.get("versionType").and_then(|v| v.as_str()),
            Some("release"),
            "序列化字段名必须是 versionType"
        );
        assert!(
            out.get("type").is_none(),
            "不应再输出官方原始字段名 type"
        );
    }

    #[test]
    fn version_entry_classify_groups() {
        let cases = [
            ("1.21.4", "release"),
            ("25w45a", "snapshot"),
            ("1.21.4-pre1", "pre-release"),
            ("b1.7.3", "old_beta"),
            ("a1.2.6", "old_alpha"),
        ];
        for (id, ty) in cases {
            let raw = format!(r#"{{"id":"{id}","type":"{ty}","url":"u"}}"#);
            let entry: VersionEntry = serde_json::from_str(&raw).expect("解析失败");
            assert_eq!(entry.version_type, ty, "{id} 类型丢失");
        }
    }
}
