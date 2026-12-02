//! Java 检测与安装命令

use std::time::Duration;

use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::config;
use crate::core::instance;
use crate::core::java::{self, detect::JavaInfo, JavaCheckInfo, JavaSelection};
use crate::core::version;
use crate::AppState;

#[tauri::command]
pub fn detect_java_list(state: State<'_, AppState>) -> Vec<JavaInfo> {
    java::list_all(&state.paths)
}

/// Java 管理列表：区分「自动下载缓存」与「系统安装」，供设置页 Java 管理区展示
#[tauri::command]
pub fn java_manage_list(state: State<'_, AppState>) -> Vec<java::JavaManageItem> {
    java::manage_list(&state.paths)
}

/// 测试某个 Java 是否可执行（实际运行 java -version）
#[tauri::command]
pub fn test_java(path: String) -> Result<String, String> {
    java::test_java(&path).map(|(_major, label)| label)
}

/// 删除本启动器自动下载的缓存 JDK（仅 runtime/java/temurin-*，越界路径直接拒绝）
#[tauri::command]
pub fn delete_cached_java(state: State<'_, AppState>, path: String) -> Result<String, String> {
    java::remove_cached(&state.paths, &path).map(|home| format!("已删除 {}", home.display()))
}

#[tauri::command]
pub async fn ensure_java_for_version(
    app: AppHandle,
    state: State<'_, AppState>,
    version: String,
) -> Result<JavaSelection, String> {
    let cfg = config::load_config(&state.paths);
    let json_java = version_java_major(&state, &version);
    let req = java::requirement_for(&version, "vanilla", None, json_java);
    let sel = java::ensure_java(Some(app), &state.paths, &cfg, &req, None).await?;
    // 记录到配置，下次优先复用
    let mut cfg = cfg;
    cfg.java_path = Some(sel.path.clone());
    let _ = config::save_config(&state.paths, &cfg);
    Ok(sel)
}

/// 读取本地版本文件声明的 javaVersion 主版本（缺失返回 None）
fn version_java_major(state: &State<'_, AppState>, version: &str) -> Option<u32> {
    version::read_local_version_detail(&state.paths, version)
        .and_then(|d| d.java_version)
        .map(|j| j.major_version)
        .filter(|v| *v > 0)
}

/// 查询某实例的 Java 需求与实际 Java 状态（「需要 JDK X / 当前 Java Y」）
#[tauri::command]
pub fn java_check(state: State<'_, AppState>, instance_id: String) -> Result<JavaCheckInfo, String> {
    let item = instance::find_instance(&state.paths, &instance_id)
        .ok_or_else(|| format!("实例 {instance_id} 不存在"))?;
    let meta = item.meta;
    let cfg = config::load_config(&state.paths);
    let json_java = version_java_major(&state, &meta.version);
    let req = java::requirement_for(
        &meta.version,
        &meta.loader,
        meta.loader_version.as_deref(),
        json_java,
    );
    Ok(java::check_info(&state.paths, &cfg, &req, meta.java_path.as_deref()))
}

#[tauri::command]
pub async fn pick_java_file(app: AppHandle) -> Result<Option<String>, String> {
    let (tx, rx) = std::sync::mpsc::channel::<Option<String>>();
    app.dialog().file().pick_file(move |p| {
        let v = p.map(|f| f.to_string());
        let _ = tx.send(v);
    });
    match rx.recv_timeout(Duration::from_secs(300)) {
        Ok(v) => Ok(v),
        Err(_) => Err("选择文件超时".to_string()),
    }
}
