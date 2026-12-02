//! 本地实例元数据读写（instance.json）

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config::write_json_atomic;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceMeta {
    pub name: String,
    pub version: String,
    /// vanilla / fabric
    #[serde(default = "default_loader")]
    pub loader: String,
    #[serde(default)]
    pub loader_version: Option<String>,
    #[serde(default)]
    pub java_path: Option<String>,
    #[serde(default = "default_min_mem")]
    pub min_memory_mb: u32,
    #[serde(default = "default_max_mem")]
    pub max_memory_mb: u32,
    #[serde(default = "default_width")]
    pub window_width: u32,
    #[serde(default = "default_height")]
    pub window_height: u32,
    #[serde(default)]
    pub active_shaderpack: Option<String>,
    #[serde(default)]
    pub resource_packs: Vec<String>,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub last_played_at: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    /// 自定义 JVM 附加参数（以空白分隔追加到 JVM 参数后）
    #[serde(default)]
    pub jvm_args: Option<String>,
}

fn default_loader() -> String {
    "vanilla".to_string()
}
fn default_min_mem() -> u32 {
    2048
}
fn default_max_mem() -> u32 {
    4096
}
fn default_width() -> u32 {
    854
}
fn default_height() -> u32 {
    480
}

impl InstanceMeta {
    pub fn new(name: &str, version: &str, loader: &str, loader_version: Option<String>) -> Self {
        Self {
            name: name.to_string(),
            version: version.to_string(),
            loader: loader.to_string(),
            loader_version,
            java_path: None,
            min_memory_mb: default_min_mem(),
            max_memory_mb: default_max_mem(),
            window_width: default_width(),
            window_height: default_height(),
            active_shaderpack: None,
            resource_packs: Vec::new(),
            created_at: chrono::Utc::now().to_rfc3339(),
            last_played_at: None,
            icon: None,
            jvm_args: None,
        }
    }

    /// 加载器展示名
    pub fn loader_label(&self) -> &'static str {
        match self.loader.as_str() {
            "fabric" => "Fabric",
            "forge" => "Forge",
            "neoforge" => "NeoForge",
            _ => "原版",
        }
    }
}

/// 实例概要：目录名作为 id
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceItem {
    pub id: String,
    pub dir: String,
    pub meta: InstanceMeta,
    #[serde(default)]
    pub mod_count: usize,
    #[serde(default)]
    pub loader_label: String,
    /// 实例所用版本的类型标签（release / snapshot / old_beta / old_alpha / 其它），
    /// 从本机 versions/{version}/{version}.json 的 type 字段读取，不依赖远程清单。
    #[serde(default)]
    pub version_type: String,
}

/// 本机 versions/ 目录下已下载的游戏版本（不含远程清单）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalVersionItem {
    /// 版本 id，如 1.21.4 / 24w14a
    pub id: String,
    /// 版本 json 里的 type 字段（release / snapshot / old_beta / old_alpha）
    pub version_type: String,
    /// 核心 jar 是否已落盘（未下载完时为 false）
    pub installed: bool,
}

/// 列出本机已下载版本：只扫描 `versions/{id}/{id}.json`，不访问网络。
pub fn list_local_versions(paths: &crate::config::AppPaths) -> Vec<LocalVersionItem> {
    let root = paths.versions_dir();
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(&root) else {
        return out;
    };
    for e in entries.flatten() {
        let dir = e.path();
        if !dir.is_dir() {
            continue;
        }
        let Some(name) = dir.file_name().map(|n| n.to_string_lossy().to_string()) else {
            continue;
        };
        if name.starts_with('_') {
            continue;
        }
        let json = paths.version_json(&name);
        if !json.is_file() {
            continue;
        }
        let version_type = std::fs::read_to_string(&json)
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .and_then(|v| v.get("type").and_then(|t| t.as_str()).map(|s| s.to_string()))
            .unwrap_or_default();
        out.push(LocalVersionItem {
            installed: paths.version_jar(&name).is_file(),
            id: name,
            version_type,
        });
    }
    out.sort_by(|a, b| b.id.cmp(&a.id));
    out
}

pub fn meta_path(dir: &Path) -> PathBuf {
    dir.join("instance.json")
}

pub fn read_meta(dir: &Path) -> Result<InstanceMeta, String> {
    let text = std::fs::read_to_string(meta_path(dir))
        .map_err(|e| format!("读取 instance.json 失败: {e}"))?;
    serde_json::from_str::<InstanceMeta>(&text).map_err(|e| format!("解析 instance.json 失败: {e}"))
}

pub fn write_meta(dir: &Path, meta: &InstanceMeta) -> Result<(), String> {
    write_json_atomic(&meta_path(dir), meta)
}
