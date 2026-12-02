//! 顶层与通用 Tauri 命令

pub mod account;
pub mod download;
pub mod instance;
pub mod java;
pub mod launch;
pub mod mods;

use tauri::State;

use crate::config::{self, AppConfig};
use crate::AppState;

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> AppConfig {
    config::load_config(&state.paths)
}

#[tauri::command]
pub fn save_config(state: State<'_, AppState>, config: AppConfig) -> Result<AppConfig, String> {
    config::save_config(&state.paths, &config)
}

#[tauri::command]
pub fn get_data_dir(state: State<'_, AppState>) -> String {
    state.paths.root.to_string_lossy().to_string()
}

/// 用系统文件管理器打开目录或文件
#[tauri::command]
pub fn open_path(path: String) -> Result<(), String> {
    let p = std::path::PathBuf::from(&path);
    if !p.exists() {
        return Err(format!("路径不存在: {path}"));
    }
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = std::process::Command::new("open");
        c.arg(&p);
        c
    };
    #[cfg(target_os = "linux")]
    let mut cmd = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(&p);
        c
    };
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = std::process::Command::new("explorer");
        c.arg(&p);
        c
    };
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("打开路径失败: {e}"))
}

/// 用系统默认浏览器打开网页链接（仅允许 http / https）
#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    let target = url.trim();
    if !(target.starts_with("https://") || target.starts_with("http://")) {
        return Err("只允许打开 http 或 https 链接".to_string());
    }
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = std::process::Command::new("open");
        c.arg(target);
        c
    };
    #[cfg(target_os = "linux")]
    let mut cmd = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(target);
        c
    };
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = std::process::Command::new("cmd");
        c.args(["/C", "start", "", target]);
        c
    };
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("打开链接失败: {e}"))
}
