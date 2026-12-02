//! 在线源：Modrinth（免 Key）/ CurseForge（需 Key）

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::core::downloader::fetcher::{self, DownloadTask};
use crate::core::downloader::mirror;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModrinthHit {
    #[serde(rename = "project_id", default)]
    pub project_id: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(rename = "icon_url", default)]
    pub icon_url: Option<String>,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub follows: u64,
    #[serde(rename = "date_modified", default)]
    pub date_modified: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub versions: Vec<String>,
    #[serde(rename = "project_type", default)]
    pub project_type: String,
    #[serde(default)]
    pub gallery: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModrinthSearchResponse {
    #[serde(default)]
    pub hits: Vec<ModrinthHit>,
    #[serde(default)]
    pub total_hits: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModrinthFile {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub filename: String,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub primary: bool,
    #[serde(default)]
    pub hashes: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModrinthVersion {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(rename = "version_number", default)]
    pub version_number: String,
    #[serde(rename = "version_type", default)]
    pub version_type: String,
    #[serde(rename = "game_versions", default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub loaders: Vec<String>,
    #[serde(rename = "date_published", default)]
    pub date_published: String,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub files: Vec<ModrinthFile>,
}

fn default_loader_for(loader: &str) -> Option<&'static str> {
    match loader {
        "fabric" => Some("fabric"),
        "forge" => Some("forge"),
        "neoforge" => Some("neoforge"),
        "quilt" => Some("quilt"),
        _ => None,
    }
}

/// 按项目类型 + 游戏版本 + 加载器检索
pub async fn modrinth_search(
    query: &str,
    project_type: &str,
    game_version: Option<&str>,
    loader: Option<&str>,
) -> Result<ModrinthSearchResponse, String> {
    let client = crate::config::http_client()?;
    // Modrinth 光影的项目类型实际取值为 shader（规格书写作 shaderpack），此处统一归一化
    let pt = match project_type {
        "shaderpack" | "shaders" | "shader" => "shader",
        other => other,
    };
    let mut facets: Vec<String> = vec![format!(r#"["project_type:{pt}"]"#)];
    if let Some(gv) = game_version {
        if !gv.is_empty() {
            facets.push(format!(r#"["versions:{gv}"]"#));
        }
    }
    if project_type == "mod" {
        if let Some(l) = loader {
            if let Some(l) = default_loader_for(l) {
                facets.push(format!(r#"["loaders:{l}"]"#));
            }
        }
    }
    let facet_str = format!("[{}]", facets.join(","));
    let url = format!("{}/search", mirror::MODRINTH_API);
    let resp = client
        .get(&url)
        .query(&[
            ("query", query.to_string()),
            ("facets", facet_str),
            ("limit", "20".to_string()),
            ("index", "relevance".to_string()),
        ])
        .send()
        .await
        .map_err(|e| format!("Modrinth 搜索失败: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Modrinth 搜索失败：HTTP {}", resp.status()));
    }
    let parsed = resp
        .json::<ModrinthSearchResponse>()
        .await
        .map_err(|e| format!("解析 Modrinth 结果失败: {e}"))?;
    if parsed.hits.is_empty() && facets.len() > 1 {
        // 光影 / 资源包等项目常不按具体 MC 版本标注，退回宽松检索保证有结果
        let relaxed = format!("[{}]", facets[0]);
        let retry = client
            .get(&url)
            .query(&[
                ("query", query.to_string()),
                ("facets", relaxed),
                ("limit", "20".to_string()),
                ("index", "relevance".to_string()),
            ])
            .send()
            .await
            .map_err(|e| format!("Modrinth 搜索失败: {e}"))?;
        if retry.status().is_success() {
            if let Ok(r) = retry.json::<ModrinthSearchResponse>().await {
                return Ok(r);
            }
        }
    }
    Ok(parsed)
}

/// 某项目的版本列表（可按游戏版本/加载器过滤）
pub async fn modrinth_versions(
    project_id: &str,
    game_version: Option<&str>,
    loader: Option<&str>,
) -> Result<Vec<ModrinthVersion>, String> {
    let client = crate::config::http_client()?;
    let mut url = format!("{}/project/{}/version", mirror::MODRINTH_API, project_id);
    let mut params: Vec<(String, String)> = Vec::new();
    if let Some(gv) = game_version {
        if !gv.is_empty() {
            params.push(("game_versions".to_string(), format!(r#"["{gv}"]"#)));
        }
    }
    if let Some(l) = loader {
        if let Some(l) = default_loader_for(l) {
            params.push(("loaders".to_string(), format!(r#"["{l}"]"#)));
        }
    }
    if !params.is_empty() {
        let qs: Vec<String> = params
            .iter()
            .map(|(k, v)| format!("{}={}", k, urlencode(v)))
            .collect();
        url = format!("{url}?{}", qs.join("&"));
    }
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("获取版本列表失败: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("获取版本列表失败：HTTP {}", resp.status()));
    }
    let versions = resp
        .json::<Vec<ModrinthVersion>>()
        .await
        .map_err(|e| format!("解析版本列表失败: {e}"))?;
    if versions.is_empty() && !params.is_empty() {
        // 宽松回退：不带版本 / 加载器过滤
        let plain = format!("{}/project/{}/version", mirror::MODRINTH_API, project_id);
        let retry = client
            .get(&plain)
            .send()
            .await
            .map_err(|e| format!("获取版本列表失败: {e}"))?;
        if retry.status().is_success() {
            if let Ok(v) = retry.json::<Vec<ModrinthVersion>>().await {
                return Ok(v);
            }
        }
    }
    Ok(versions)
}

fn urlencode(s: &str) -> String {
    s.replace('[', "%5B")
        .replace(']', "%5D")
        .replace('"', "%22")
        .replace(' ', "%20")
}

/// 在线安装：下载到实例对应目录
pub async fn install_from_url(
    app: Option<AppHandle>,
    target_dir: &PathBuf,
    url: &str,
    file_name: &str,
    sha1: Option<String>,
) -> Result<String, String> {
    std::fs::create_dir_all(target_dir).map_err(|e| format!("创建目录失败: {e}"))?;
    let dest = target_dir.join(file_name);
    if dest.exists() {
        return Ok(dest.to_string_lossy().to_string());
    }
    let task = DownloadTask {
        url: url.to_string(),
        dest: dest.clone(),
        sha1,
        size: None,
        label: file_name.to_string(),
    };
    let (ok, errs) = fetcher::download_all(app, vec![task], "online", 1).await;
    if ok == 0 {
        return Err(errs
            .first()
            .cloned()
            .unwrap_or_else(|| "下载失败".to_string()));
    }
    Ok(dest.to_string_lossy().to_string())
}

// ---------- CurseForge ----------

#[derive(Debug, Deserialize)]
struct CfResponse<T> {
    data: T,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CfMod {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub download_count: f64,
    #[serde(default)]
    pub logo: Option<CfLogo>,
    #[serde(default)]
    pub authors: Vec<CfAuthor>,
    #[serde(default)]
    pub links: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CfLogo {
    #[serde(default)]
    pub thumbnail_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CfAuthor {
    #[serde(default)]
    pub name: String,
}

fn cf_class_id(project_type: &str) -> u32 {
    match project_type {
        "mod" => 6,
        "resourcepack" => 12,
        _ => 6,
    }
}

pub async fn curseforge_search(
    api_key: &str,
    query: &str,
    project_type: &str,
    game_version: Option<&str>,
) -> Result<Vec<CfMod>, String> {
    if api_key.trim().is_empty() {
        return Err("未配置 CurseForge API Key".to_string());
    }
    let client = crate::config::http_client()?;
    let url = format!("{}/v1/mods/search", mirror::CURSEFORGE_API);
    let mut req = client
        .get(&url)
        .header("x-api-key", api_key)
        .query(&[
            ("gameId", mirror::CURSEFORGE_MINECRAFT_GAME_ID.to_string()),
            ("classId", cf_class_id(project_type).to_string()),
            ("searchFilter", query.to_string()),
            ("sortField", "2".to_string()),
            ("sortOrder", "desc".to_string()),
            ("pageSize", "20".to_string()),
        ]);
    if let Some(gv) = game_version {
        if !gv.is_empty() {
            req = req.query(&[("gameVersion", gv.to_string())]);
        }
    }
    let resp = req.send().await.map_err(|e| format!("CurseForge 搜索失败: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("CurseForge 搜索失败：HTTP {}", resp.status()));
    }
    let body: CfResponse<Vec<CfMod>> = resp
        .json()
        .await
        .map_err(|e| format!("解析 CurseForge 结果失败: {e}"))?;
    Ok(body.data)
}
