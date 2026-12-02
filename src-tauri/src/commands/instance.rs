//! 实例相关命令

use std::collections::HashMap;

use tauri::State;

use crate::config;
use crate::core::instance;
use crate::core::manifest::{InstanceItem, InstanceMeta, LocalVersionItem};
use crate::AppState;

#[tauri::command]
pub fn list_instances(state: State<'_, AppState>) -> Vec<InstanceItem> {
    instance::list_instances(&state.paths)
}

/// 列出本机 `versions/` 已下载的游戏版本（供新建实例选择，不访问远程清单）
#[tauri::command]
pub fn list_local_versions(state: State<'_, AppState>) -> Vec<LocalVersionItem> {
    crate::core::manifest::list_local_versions(&state.paths)
}

#[tauri::command]
pub fn create_instance(
    state: State<'_, AppState>,
    name: String,
    version: String,
    loader: Option<String>,
    loader_version: Option<String>,
) -> Result<InstanceItem, String> {
    let cfg = config::load_config(&state.paths);
    let loader = loader.unwrap_or_else(|| "vanilla".to_string());
    instance::create_instance(
        &state.paths,
        &name,
        &version,
        &loader,
        loader_version,
        cfg.default_min_memory_mb,
        cfg.default_max_memory_mb,
    )
}

#[tauri::command]
pub fn get_instance(state: State<'_, AppState>, id: String) -> Result<InstanceItem, String> {
    instance::find_instance(&state.paths, &id).ok_or_else(|| format!("实例 {id} 不存在"))
}

#[tauri::command]
pub fn update_instance(
    state: State<'_, AppState>,
    id: String,
    meta: InstanceMeta,
) -> Result<InstanceItem, String> {
    instance::update_instance(&state.paths, &id, meta)
}

#[tauri::command]
pub fn delete_instance(state: State<'_, AppState>, id: String) -> Result<(), String> {
    instance::delete_instance(&state.paths, &id)
}

/// 返回实例内各子目录的绝对路径，供前端「打开目录」使用
#[tauri::command]
pub fn instance_dirs(
    state: State<'_, AppState>,
    id: String,
) -> Result<HashMap<String, String>, String> {
    let item = instance::find_instance(&state.paths, &id).ok_or_else(|| format!("实例 {id} 不存在"))?;
    let dir = item.dir.clone();
    let mut map = HashMap::new();
    map.insert("root".to_string(), dir.clone());
    for sub in ["mods", "saves", "resourcepacks", "shaderpacks", "screenshots"] {
        map.insert(sub.to_string(), format!("{dir}/{sub}"));
    }
    Ok(map)
}
