//! 版本清单与下载相关命令

use tauri::{AppHandle, State};

use crate::config;
use crate::core::downloader::{self, FabricLoaderOption, InstallReport};
use crate::core::version::{self, VersionManifest};
use crate::AppState;

#[tauri::command]
pub async fn fetch_version_manifest(
    state: State<'_, AppState>,
    force: Option<bool>,
) -> Result<VersionManifest, String> {
    let cfg = config::load_config(&state.paths);
    let client = config::http_client()?;
    version::load_manifest(
        &client,
        &state.paths,
        &cfg.download_source,
        force.unwrap_or(false),
    )
    .await
}

#[tauri::command]
pub async fn install_version(
    app: AppHandle,
    state: State<'_, AppState>,
    version: String,
) -> Result<InstallReport, String> {
    let cfg = config::load_config(&state.paths);
    let client = config::http_client()?;
    let manifest =
        version::load_manifest(&client, &state.paths, &cfg.download_source, false).await?;
    let entry = manifest
        .versions
        .iter()
        .find(|v| v.id == version)
        .cloned()
        .ok_or_else(|| format!("版本清单中找不到 {version}"))?;
    downloader::install_version(Some(app), &state.paths, &cfg.download_source, &entry).await
}

#[tauri::command]
pub fn is_version_installed(state: State<'_, AppState>, version: String) -> bool {
    downloader::is_version_installed(&state.paths, &version)
}

#[tauri::command]
pub async fn fabric_loader_versions(
    game_version: String,
) -> Result<Vec<FabricLoaderOption>, String> {
    downloader::fabric_loader_versions(&game_version).await
}

#[tauri::command]
pub async fn install_fabric(
    app: AppHandle,
    state: State<'_, AppState>,
    game_version: String,
    loader_version: String,
) -> Result<String, String> {
    let cfg = config::load_config(&state.paths);
    downloader::install_fabric(
        Some(app),
        &state.paths,
        &cfg.download_source,
        &game_version,
        &loader_version,
    )
    .await
}
