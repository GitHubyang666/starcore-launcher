//! 模组 / 光影 / 资源包命令

use tauri::{AppHandle, State};

use crate::config;
use crate::core::instance;
use crate::core::manifest::InstanceMeta;
use crate::core::mods::manager;
use crate::core::mods::metadata::ModMeta;
use crate::core::mods::online::{self, ModrinthSearchResponse, ModrinthVersion};
use crate::core::mods::PackItem;
use crate::AppState;

fn instance_ctx(state: &State<'_, AppState>, id: &str) -> Result<(std::path::PathBuf, InstanceMeta), String> {
    let item = instance::find_instance(&state.paths, id).ok_or_else(|| format!("实例 {id} 不存在"))?;
    Ok((std::path::PathBuf::from(&item.dir), item.meta))
}

// ---------- 模组 ----------

#[tauri::command]
pub fn list_mods(state: State<'_, AppState>, id: String) -> Result<Vec<ModMeta>, String> {
    let (dir, meta) = instance_ctx(&state, &id)?;
    Ok(manager::list_mods(&dir, &meta))
}

#[tauri::command]
pub fn set_mod_enabled(
    state: State<'_, AppState>,
    id: String,
    file_name: String,
    enabled: bool,
) -> Result<String, String> {
    let (dir, _) = instance_ctx(&state, &id)?;
    manager::set_mod_enabled(&dir, &file_name, enabled)
}

#[tauri::command]
pub fn delete_mod(
    state: State<'_, AppState>,
    id: String,
    file_name: String,
) -> Result<(), String> {
    let (dir, _) = instance_ctx(&state, &id)?;
    manager::delete_mod(&dir, &file_name)
}

#[tauri::command]
pub fn import_mods(
    state: State<'_, AppState>,
    id: String,
    sources: Vec<String>,
) -> Result<Vec<String>, String> {
    let (dir, _) = instance_ctx(&state, &id)?;
    manager::import_files(&dir, "mods", &sources, &[".jar"])
}

// ---------- 光影 ----------

#[tauri::command]
pub fn list_shaderpacks(state: State<'_, AppState>, id: String) -> Result<Vec<PackItem>, String> {
    let (dir, meta) = instance_ctx(&state, &id)?;
    Ok(manager::list_shaderpacks(&dir, &meta))
}

#[tauri::command]
pub fn set_active_shaderpack(
    state: State<'_, AppState>,
    id: String,
    file_name: Option<String>,
) -> Result<(), String> {
    let (dir, mut meta) = instance_ctx(&state, &id)?;
    meta.active_shaderpack = file_name;
    crate::core::manifest::write_meta(&dir, &meta)
}

#[tauri::command]
pub fn delete_shaderpack(
    state: State<'_, AppState>,
    id: String,
    file_name: String,
) -> Result<(), String> {
    let (dir, mut meta) = instance_ctx(&state, &id)?;
    manager::delete_in_subdir(&dir, "shaderpacks", &file_name)?;
    if meta.active_shaderpack.as_deref() == Some(file_name.as_str()) {
        meta.active_shaderpack = None;
        crate::core::manifest::write_meta(&dir, &meta)?;
    }
    Ok(())
}

#[tauri::command]
pub fn import_shaderpacks(
    state: State<'_, AppState>,
    id: String,
    sources: Vec<String>,
) -> Result<Vec<String>, String> {
    let (dir, _) = instance_ctx(&state, &id)?;
    manager::import_files(&dir, "shaderpacks", &sources, &[".zip", ".jar"])
}

// ---------- 资源包 ----------

#[tauri::command]
pub fn list_resourcepacks(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<PackItem>, String> {
    let (dir, meta) = instance_ctx(&state, &id)?;
    Ok(manager::list_resourcepacks(&dir, &meta))
}

#[tauri::command]
pub fn delete_resourcepack(
    state: State<'_, AppState>,
    id: String,
    file_name: String,
) -> Result<(), String> {
    let (dir, _) = instance_ctx(&state, &id)?;
    manager::delete_in_subdir(&dir, "resourcepacks", &file_name)
}

#[tauri::command]
pub fn import_resourcepacks(
    state: State<'_, AppState>,
    id: String,
    sources: Vec<String>,
) -> Result<Vec<String>, String> {
    let (dir, _) = instance_ctx(&state, &id)?;
    manager::import_files(&dir, "resourcepacks", &sources, &[".zip"])
}

// ---------- 在线源 ----------

#[tauri::command]
pub async fn modrinth_search(
    query: String,
    project_type: String,
    game_version: Option<String>,
    loader: Option<String>,
) -> Result<ModrinthSearchResponse, String> {
    online::modrinth_search(
        &query,
        &project_type,
        game_version.as_deref(),
        loader.as_deref(),
    )
    .await
}

#[tauri::command]
pub async fn modrinth_versions(
    project_id: String,
    game_version: Option<String>,
    loader: Option<String>,
) -> Result<Vec<ModrinthVersion>, String> {
    online::modrinth_versions(
        &project_id,
        game_version.as_deref(),
        loader.as_deref(),
    )
    .await
}

#[tauri::command]
pub async fn modrinth_install(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    project_type: String,
    url: String,
    file_name: String,
    sha1: Option<String>,
) -> Result<String, String> {
    let (dir, _) = instance_ctx(&state, &id)?;
    let sub = match project_type.as_str() {
        "shaderpack" | "shader" => "shaderpacks",
        "resourcepack" => "resourcepacks",
        _ => "mods",
    };
    online::install_from_url(Some(app), &dir.join(sub), &url, &file_name, sha1).await
}

#[tauri::command]
pub fn curseforge_status(state: State<'_, AppState>) -> bool {
    let cfg = config::load_config(&state.paths);
    cfg.curseforge_api_key
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false)
}
