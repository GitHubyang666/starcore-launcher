//! 启动 / 停止 / 日志命令

use std::io::Write;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, State};

use crate::config;
use crate::core::auth;
use crate::core::downloader;
use crate::core::instance;
use crate::core::java;
use crate::core::launch::process::{self, LaunchInputs, RunningInfo};
use crate::core::version;
use crate::AppState;

#[tauri::command]
pub async fn launch_instance(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<u32, String> {
    let item = instance::find_instance(&state.paths, &id).ok_or_else(|| format!("实例 {id} 不存在"))?;
    {
        let games = state.games.lock().map_err(|_| "运行状态读取失败".to_string())?;
        if games.contains_key(&id) {
            return Err("该实例已在运行中".to_string());
        }
    }
    let mut meta = item.meta.clone();
    let instance_dir = PathBuf::from(&item.dir);
    let cfg = config::load_config(&state.paths);

    // 设置页「版本隔离」：开启时 --gameDir 指向实例目录（互不串档）；
    // 关闭时多个实例共用 instances/_shared 作为游戏目录（存档/模组共享）。
    let game_dir = if cfg.version_isolation {
        instance_dir.clone()
    } else {
        let shared = state.paths.instances_dir().join("_shared");
        let _ = state.paths.ensure_instance_dirs("_shared");
        let _ = std::fs::create_dir_all(&shared);
        shared
    };

    let account =
        auth::current_account(&state.paths).ok_or_else(|| "请先在账号页添加并选择账号".to_string())?;

    if !downloader::is_version_installed(&state.paths, &meta.version) {
        return Err(format!(
            "版本 {} 尚未下载完成，请先到下载页安装",
            meta.version
        ));
    }

    let detail = if meta.loader != "vanilla" {
        downloader::load_merged_detail(&state.paths, &meta.version)?
    } else {
        version::read_local_version_detail(&state.paths, &meta.version)
            .ok_or_else(|| format!("缺少版本 {} 的版本文件", meta.version))?
    };

    // Java 需求判定：按实例 MC 版本 + 加载器推导（Legacy Forge / ≤1.13 强制 JDK 8）
    let json_java = detail
        .java_version
        .as_ref()
        .map(|j| j.major_version)
        .filter(|v| *v > 0);
    let req = java::requirement_for(
        &meta.version,
        &meta.loader,
        meta.loader_version.as_deref(),
        json_java,
    );
    process::emit_log(
        &app,
        &id,
        format!(
            "[启动器] Java 预检：实例 {} 需要 JDK {}（{}）",
            meta.name, req.major, req.reason
        ),
    );

    // 启动前兼容性预检：实际 java 主版本与需求不符时拒绝启动并给出中文提示
    let selection = match java::ensure_java(Some(app.clone()), &state.paths, &cfg, &req, meta.java_path.as_deref())
        .await {
        Ok(sel) => sel,
        Err(msg) => {
            process::emit_log(&app, &id, format!("[启动器] 启动已中止：{msg}"));
            return Err(msg);
        }
    };
    if let Some(note) = &selection.note {
        process::emit_log(&app, &id, format!("[启动器] {note}"));
    }
    process::emit_log(
        &app,
        &id,
        format!(
            "[启动器] Java 预检通过：Java {} · {}（来源 {}）",
            selection.major, selection.path, selection.source
        ),
    );
    let java_path = Path::new(&selection.path);
    let version_type = detail
        .version_type
        .clone()
        .unwrap_or_else(|| "release".to_string());

    let inputs = LaunchInputs {
        paths: &state.paths,
        instance_id: &id,
        instance_dir: &game_dir,
        meta: &meta,
        account: &account,
        java: java_path,
        detail: &detail,
        version_type: &version_type,
    };
    let pid = process::spawn_game(&app, &inputs)?;

    // 记录最后启动时间
    meta.last_played_at = Some(chrono::Utc::now().to_rfc3339());
    let _ = crate::core::manifest::write_meta(&instance_dir, &meta);

    Ok(pid)
}

#[tauri::command]
pub fn stop_instance(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let games = state.games.lock().map_err(|_| "运行状态读取失败".to_string())?;
    let game = games
        .get(&id)
        .ok_or_else(|| "该实例当前未在运行".to_string())?;
    let mut child = game
        .child
        .lock()
        .map_err(|_| "进程句柄不可用".to_string())?;
    child
        .kill()
        .map_err(|e| format!("停止游戏进程失败: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn running_instances(state: State<'_, AppState>) -> Vec<RunningInfo> {
    match state.games.lock() {
        Ok(games) => games.values().map(|g| g.info()).collect(),
        Err(_) => Vec::new(),
    }
}

#[tauri::command]
pub fn export_log(
    state: State<'_, AppState>,
    instance_id: String,
    lines: Vec<String>,
) -> Result<String, String> {
    let dir = state.paths.logs_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建日志目录失败: {e}"))?;
    let name = format!(
        "{}-{}.log",
        if instance_id.is_empty() {
            "starcore".to_string()
        } else {
            instance_id.clone()
        },
        chrono::Local::now().format("%Y%m%d-%H%M%S")
    );
    let path = dir.join(name);
    let mut f = std::fs::File::create(&path).map_err(|e| format!("创建日志文件失败: {e}"))?;
    for line in &lines {
        writeln!(f, "{line}").map_err(|e| format!("写入日志失败: {e}"))?;
    }
    Ok(path.to_string_lossy().to_string())
}
