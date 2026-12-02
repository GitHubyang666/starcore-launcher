// StarCore 星核启动器 —— 后端入口
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod config;
mod core;

use std::sync::{Arc, Mutex};

use tauri::Manager;

use crate::config::AppPaths;
use crate::core::launch::process::RunningGames;

pub struct AppState {
    pub paths: AppPaths,
    pub games: RunningGames,
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let paths = AppPaths::new()?;
            paths.ensure_all()?;
            app.manage(AppState {
                paths,
                games: Arc::new(Mutex::new(std::collections::HashMap::new())),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // 配置
            commands::get_config,
            commands::save_config,
            commands::get_data_dir,
            commands::open_path,
            commands::open_url,
            // 版本与下载
            commands::download::fetch_version_manifest,
            commands::download::install_version,
            commands::download::is_version_installed,
            // Java
            commands::java::detect_java_list,
            commands::java::java_manage_list,
            commands::java::test_java,
            commands::java::delete_cached_java,
            commands::java::ensure_java_for_version,
            commands::java::java_check,
            commands::java::pick_java_file,
            // 账号
            commands::account::list_accounts,
            commands::account::add_offline_account,
            commands::account::delete_account,
            commands::account::set_current_account,
            commands::account::microsoft_login_status,
            commands::account::microsoft_login_start,
            commands::account::microsoft_login_poll,
            commands::account::microsoft_refresh_account,
            // 实例
            commands::instance::list_instances,
            commands::instance::list_local_versions,
            commands::instance::create_instance,
            commands::instance::get_instance,
            commands::instance::update_instance,
            commands::instance::delete_instance,
            commands::instance::instance_dirs,
            // 启动
            commands::launch::launch_instance,
            commands::launch::stop_instance,
            commands::launch::running_instances,
            commands::launch::export_log,
            // 模组 / 光影 / 资源包
            commands::mods::list_mods,
            commands::mods::set_mod_enabled,
            commands::mods::delete_mod,
            commands::mods::import_mods,
            commands::mods::list_shaderpacks,
            commands::mods::set_active_shaderpack,
            commands::mods::delete_shaderpack,
            commands::mods::import_shaderpacks,
            commands::mods::list_resourcepacks,
            commands::mods::delete_resourcepack,
            commands::mods::import_resourcepacks,
            commands::mods::modrinth_search,
            commands::mods::modrinth_versions,
            commands::mods::modrinth_install,
            commands::mods::curseforge_status,
            // Fabric
            commands::download::fabric_loader_versions,
            commands::download::install_fabric,
        ])
        .run(tauri::generate_context!())
        .expect("StarCore 启动失败");
}
