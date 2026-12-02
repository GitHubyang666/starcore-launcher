//! 拉起游戏进程、转发日志

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::config::AppPaths;
use crate::core::auth::Account;
use crate::core::launch::classpath::{
    build_classpath, expand_argument, extract_natives, Placeholders,
};
use crate::core::manifest::InstanceMeta;
use crate::core::version::VersionDetail;

pub struct RunningGame {
    pub child: Arc<Mutex<std::process::Child>>,
    pub pid: u32,
    pub instance_id: String,
    pub version: String,
    pub started_at: String,
}

/// 运行中的游戏进程表
pub type RunningGames = Arc<Mutex<std::collections::HashMap<String, RunningGame>>>;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunningInfo {
    pub instance_id: String,
    pub pid: u32,
    pub version: String,
    pub started_at: String,
}

impl RunningGame {
    pub fn info(&self) -> RunningInfo {
        RunningInfo {
            instance_id: self.instance_id.clone(),
            pid: self.pid,
            version: self.version.clone(),
            started_at: self.started_at.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameLogPayload {
    pub instance_id: String,
    pub line: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameExitPayload {
    pub instance_id: String,
    pub code: Option<i32>,
}

/// 向日志面板追加一行启动器自身的日志（如 Java 预检结论），保证不静默失败
pub fn emit_log(app: &tauri::AppHandle, instance_id: &str, line: impl Into<String>) {
    let payload = GameLogPayload {
        instance_id: instance_id.to_string(),
        line: line.into(),
        timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
    };
    let _ = app.emit("game-log", payload);
}

fn split_args(template: &str) -> Vec<String> {
    template
        .split_whitespace()
        .map(|s| s.to_string())
        .collect()
}

pub struct LaunchInputs<'a> {
    pub paths: &'a AppPaths,
    pub instance_id: &'a str,
    pub instance_dir: &'a Path,
    pub meta: &'a InstanceMeta,
    pub account: &'a Account,
    pub java: &'a Path,
    pub detail: &'a VersionDetail,
    pub version_type: &'a str,
}

/// 构造完整命令（供自测与日志展示）
pub fn build_command(inputs: &LaunchInputs) -> Result<(Vec<String>, String), String> {
    let natives = extract_natives(inputs.detail, inputs.paths, &inputs.meta.version)?;
    let classpath = build_classpath(inputs.detail, inputs.paths, &inputs.meta.version);
    if classpath.is_empty() {
        return Err("classpath 为空：版本文件可能未下载完整".to_string());
    }
    let assets_dir = inputs.paths.assets_dir();
    let assets_index = inputs
        .detail
        .asset_index
        .as_ref()
        .map(|a| a.id.clone())
        .unwrap_or_else(|| "legacy".to_string());

    let ph = Placeholders {
        auth_player_name: inputs.account.username.clone(),
        auth_uuid: inputs.account.uuid.clone(),
        auth_access_token: inputs.account.access_token.clone(),
        version_name: inputs.meta.version.clone(),
        game_directory: inputs.instance_dir.to_string_lossy().to_string(),
        assets_root: assets_dir.to_string_lossy().to_string(),
        game_assets: assets_dir.to_string_lossy().to_string(),
        assets_index_name: assets_index,
        user_type: inputs.account.user_type().to_string(),
        version_type: inputs.version_type.to_string(),
        natives_directory: natives.to_string_lossy().to_string(),
        classpath: classpath.clone(),
        launcher_name: "StarCore".to_string(),
        launcher_version: env!("CARGO_PKG_VERSION").to_string(),
        user_properties: "{}".to_string(),
    };

    // ---- JVM 参数 ----
    let mut jvm_args: Vec<String> = vec![
        format!("-Xms{}M", inputs.meta.min_memory_mb),
        format!("-Xmx{}M", inputs.meta.max_memory_mb),
    ];
    let mut from_json: Vec<String> = Vec::new();
    if let Some(args) = inputs.detail.arguments.as_ref().map(|a| &a.jvm) {
        for v in args {
            from_json.extend(expand_argument(v));
        }
    }
    if from_json.is_empty() {
        from_json.push(format!("-Djava.library.path={}", natives.to_string_lossy()));
        from_json.push("-cp".to_string());
        from_json.push(classpath.clone());
    } else {
        let has_cp = from_json
            .iter()
            .any(|s| s == "-cp" || s == "-classpath" || s == "${classpath}");
        if !has_cp {
            from_json.push("-cp".to_string());
            from_json.push(classpath.clone());
        }
        if !from_json.iter().any(|s| s.starts_with("-Djava.library.path")) {
            from_json.insert(
                0,
                format!("-Djava.library.path={}", natives.to_string_lossy()),
            );
        }
    }
    for a in from_json {
        jvm_args.push(ph.apply(&a));
    }
    // 实例自定义 JVM 附加参数（版本设置弹窗写入 instance.json）
    if let Some(extra) = inputs.meta.jvm_args.as_ref() {
        for token in extra.split_whitespace() {
            jvm_args.push(token.to_string());
        }
    }

    // ---- 游戏参数 ----
    let mut game_args: Vec<String> = Vec::new();
    if let Some(args) = inputs.detail.arguments.as_ref().map(|a| &a.game) {
        for v in args {
            game_args.extend(expand_argument(v));
        }
    } else if let Some(tpl) = &inputs.detail.minecraft_arguments {
        game_args.extend(split_args(tpl));
    }
    if game_args.is_empty() {
        game_args = split_args(
            "--username ${auth_player_name} --version ${version_name} --gameDir ${game_directory} \
             --assetsDir ${assets_root} --assetIndex ${assets_index_name} --uuid ${auth_uuid} \
             --accessToken ${auth_access_token} --userType ${user_type} --versionType ${version_type}",
        );
    }
    let has_width = game_args.iter().any(|a| a == "--width");
    if !has_width {
        game_args.push("--width".to_string());
        game_args.push(inputs.meta.window_width.to_string());
        game_args.push("--height".to_string());
        game_args.push(inputs.meta.window_height.to_string());
    }
    let expanded: Vec<String> = game_args.iter().map(|a| ph.apply(a)).collect();
    // 占位符解析为空 / 未定义时整对丢弃；quick play 类参数至多保留一个
    let game_args = sanitize_game_args(&expanded);

    let mut all = jvm_args;
    all.push(inputs.detail.main_class.clone());
    all.extend(game_args);
    Ok((all, classpath))
}

/// quick play 类参数：Minecraft 至多允许指定一个，
/// 否则主类抛 `Only one quick play option can be specified`（退出码 255）
const QUICK_PLAY_FLAGS: [&str; 4] = [
    "--quickPlaySingleplayer",
    "--quickPlayMultiplayer",
    "--quickPlayRealms",
    "--quickPlayPath",
];

/// 参数值是否等价于「空」：空串、纯空白，或未被替换的 `${...}` 占位符
fn is_blank_arg(s: &str) -> bool {
    let t = s.trim();
    t.is_empty() || (t.starts_with("${") && t.ends_with('}'))
}

/// 清理游戏参数：
/// 1) 「--参数名 + 占位符」中占位符解析为空串或未定义时，参数名与值整对丢弃，
///    不留空串值、也不留裸参数名；
/// 2) quick play 类参数（--quickPlaySingleplayer / --quickPlayMultiplayer /
///    --quickPlayRealms / --quickPlayPath）严格只保留一个，其余整对丢弃；
/// 3) 无值开关（如 --demo、--fullscreen）与正常有值参数原样保留。
pub fn sanitize_game_args(args: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(args.len());
    let mut quick_play_kept = false;
    let mut i = 0usize;
    while i < args.len() {
        let cur = args[i].as_str();
        if is_blank_arg(cur) {
            i += 1;
            continue;
        }
        if !cur.starts_with("--") {
            out.push(cur.to_string());
            i += 1;
            continue;
        }
        // 形如 `--key value` 的成对参数
        let has_value = matches!(args.get(i + 1), Some(v) if !v.starts_with('-'));
        if !has_value {
            out.push(cur.to_string());
            i += 1;
            continue;
        }
        let value = args[i + 1].as_str();
        if is_blank_arg(value) {
            // 占位符为空或未定义：整对丢弃
            i += 2;
            continue;
        }
        if QUICK_PLAY_FLAGS.contains(&cur) {
            if quick_play_kept {
                i += 2;
                continue;
            }
            quick_play_kept = true;
        }
        out.push(cur.to_string());
        out.push(value.to_string());
        i += 2;
    }
    out
}

/// 启动游戏进程
pub fn spawn_game(app: &AppHandle, inputs: &LaunchInputs) -> Result<u32, String> {
    if !inputs.java.exists() {
        return Err(format!(
            "Java 不可用: {}",
            inputs.java.to_string_lossy()
        ));
    }
    let (args, _cp) = build_command(inputs)?;

    let mut cmd = Command::new(inputs.java);
    cmd.args(&args)
        .current_dir(inputs.instance_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("启动游戏进程失败: {e}"))?;
    let pid = child.id();

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let token = inputs.account.access_token.clone();
    let instance_id = inputs.instance_id.to_string();

    spawn_log_reader(app.clone(), stdout, instance_id.clone(), token.clone());
    spawn_log_reader(app.clone(), stderr, instance_id.clone(), token.clone());

    let child = Arc::new(Mutex::new(child));
    let child_for_wait = child.clone();
    let app_for_wait = app.clone();
    let iid = instance_id.clone();
    let games_for_wait = {
        use tauri::Manager;
        app_for_wait.state::<crate::AppState>().games.clone()
    };

    std::thread::spawn(move || {
        let code = {
            let mut guard = match child_for_wait.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            guard.wait().ok().and_then(|s| s.code())
        };
        // 从运行表移除
        {
            if let Ok(mut games) = games_for_wait.lock() {
                games.remove(&iid);
            }
        }
        let _ = app_for_wait.emit(
            "game-exit",
            GameExitPayload {
                instance_id: iid.clone(),
                code,
            },
        );
        let _ = app_for_wait.emit(
            "game-log",
            GameLogPayload {
                instance_id: iid,
                line: format!("[StarCore] 游戏进程已退出（退出码 {}）", code.map(|c| c.to_string()).unwrap_or_else(|| "未知".to_string())),
                timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
            },
        );
    });

    // 注册到运行表
    {
        use tauri::Manager;
        let games_handle = app.state::<crate::AppState>().games.clone();
        if let Ok(mut games) = games_handle.lock() {
            games.insert(
                instance_id.clone(),
                RunningGame {
                    child,
                    pid,
                    instance_id: instance_id.clone(),
                    version: inputs.meta.version.clone(),
                    started_at: chrono::Utc::now().to_rfc3339(),
                },
            );
        };
    }

    Ok(pid)
}

fn spawn_log_reader<R: std::io::Read + Send + 'static>(
    app: AppHandle,
    stream: Option<R>,
    instance_id: String,
    token: String,
) {
    let Some(stream) = stream else { return };
    std::thread::spawn(move || {
        let reader = BufReader::new(stream);
        for line in reader.lines().map_while(Result::ok) {
            let mut text = line;
            // accessToken 脱敏
            if token.len() > 4 && token != "0" {
                text = text.replace(&token, "***");
            }
            let payload = GameLogPayload {
                instance_id: instance_id.clone(),
                line: text,
                timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
            };
            let _ = app.emit("game-log", payload);
        }
    });
}

/// 启动参数组装单元测试（离线，不依赖网络与本地版本文件）
#[cfg(test)]
mod launch_arg_tests {
    use super::*;

    /// 与 1.20.1 / 1.21.4 / 26.3 版本 json 一致的参数片段：
    /// quick play 类条目仅带 features 规则，不含 os 规则
    fn version_arguments() -> Vec<serde_json::Value> {
        serde_json::from_str(
            r#"[
                {"rules":[{"action":"allow","features":{"has_quick_plays_support":true}}],"value":["--quickPlayPath","${quickPlayPath}"]},
                {"rules":[{"action":"allow","features":{"is_quick_play_singleplayer":true}}],"value":["--quickPlaySingleplayer","${quickPlaySingleplayer}"]},
                {"rules":[{"action":"allow","features":{"is_quick_play_multiplayer":true}}],"value":["--quickPlayMultiplayer","${quickPlayMultiplayer}"]},
                {"rules":[{"action":"allow","features":{"is_quick_play_realms":true}}],"value":["--quickPlayRealms","${quickPlayRealms}"]},
                "--username","${auth_player_name}",
                "--version","${version_name}",
                "--gameDir","${game_directory}",
                "--assetsDir","${assets_root}",
                "--assetIndex","${assets_index_name}",
                "--uuid","${auth_uuid}",
                "--accessToken","${auth_access_token}",
                "--userType","${user_type}",
                "--versionType","${version_type}"
            ]"#,
        )
        .expect("解析参数片段失败")
    }

    fn expand_all(values: &[serde_json::Value]) -> Vec<String> {
        let mut out = Vec::new();
        for v in values {
            out.extend(expand_argument(v));
        }
        out
    }

    fn count_quick_play(args: &[String]) -> usize {
        args.iter()
            .filter(|a| QUICK_PLAY_FLAGS.contains(&a.as_str()))
            .count()
    }

    fn ph_empty() -> Placeholders {
        Placeholders {
            auth_player_name: "Steve".into(),
            auth_uuid: "0".into(),
            auth_access_token: "0".into(),
            version_name: "26.3".into(),
            game_directory: "/tmp/inst".into(),
            assets_root: "/tmp/assets".into(),
            assets_index_name: "26".into(),
            user_type: "legacy".into(),
            version_type: "release".into(),
            natives_directory: "/tmp/natives".into(),
            classpath: "/tmp/x.jar".into(),
            launcher_name: "StarCore".into(),
            launcher_version: "1.0.0".into(),
            user_properties: "{}".into(),
            game_assets: String::new(),
        }
    }

    #[test]
    fn quick_play_rules_without_os_are_filtered() {
        // 根因回归：仅带 features 的 quick play 条目过去被整体放行
        let raw = expand_all(&version_arguments());
        assert_eq!(
            count_quick_play(&raw),
            0,
            "quick play 参数不应被展开: {raw:?}"
        );
        // 必需参数不受影响
        for need in [
            "--username",
            "--version",
            "--gameDir",
            "--assetsDir",
            "--assetIndex",
            "--uuid",
            "--accessToken",
            "--userType",
            "--versionType",
        ] {
            assert!(raw.iter().any(|a| a == need), "缺少必需参数 {need}");
        }
    }

    #[test]
    fn empty_quick_play_placeholders_produce_zero_options() {
        // 三个 quick play 占位符全部为空 → 组装结果中 quick play 参数出现 0 次
        let ph = ph_empty();
        let expanded: Vec<String> = version_arguments()
            .iter()
            .flat_map(expand_argument)
            .chain(vec![
                "--quickPlaySingleplayer".to_string(),
                "${quickPlaySingleplayer}".to_string(),
                "--quickPlayMultiplayer".to_string(),
                "${quickPlayMultiplayer}".to_string(),
                "--quickPlayRealms".to_string(),
                "${quickPlayRealms}".to_string(),
            ])
            .map(|a| ph.apply(&a))
            .collect();
        let cleaned = sanitize_game_args(&expanded);
        assert_eq!(count_quick_play(&cleaned), 0, "清理后仍有 quick play 参数: {cleaned:?}");
        assert!(!cleaned.iter().any(|a| a.starts_with("${")), "残留未替换占位符");
        assert!(!cleaned.iter().any(|a| a.is_empty()), "残留空串参数");
    }

    #[test]
    fn single_quick_play_value_keeps_exactly_one() {
        let args: Vec<String> = [
            "--username",
            "Steve",
            "--quickPlaySingleplayer",
            "我的世界",
            "--quickPlayMultiplayer",
            "${quickPlayMultiplayer}",
            "--quickPlayRealms",
            "${quickPlayRealms}",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let cleaned = sanitize_game_args(&args);
        assert_eq!(count_quick_play(&cleaned), 1, "应只保留一个 quick play: {cleaned:?}");
        assert!(cleaned.windows(2).any(|w| w[0] == "--quickPlaySingleplayer" && w[1] == "我的世界"));
        assert!(cleaned.windows(2).any(|w| w[0] == "--username" && w[1] == "Steve"));
    }

    #[test]
    fn multiple_quick_play_values_keep_first_only() {
        let args: Vec<String> = [
            "--quickPlaySingleplayer",
            "存档A",
            "--quickPlayMultiplayer",
            "example.org:25565",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let cleaned = sanitize_game_args(&args);
        assert_eq!(cleaned, vec!["--quickPlaySingleplayer", "存档A"]);
    }

    #[test]
    fn generic_empty_placeholder_drops_whole_pair() {
        // 通用加固：任意 --key + 空/未定义占位符一律整对丢弃
        let args: Vec<String> = [
            "--username",
            "Steve",
            "--extraOption",
            "${undefined_option}",
            "--blankOption",
            "",
            "--width",
            "854",
            "--demo",
            "--gameDir",
            "/tmp/inst",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let cleaned = sanitize_game_args(&args);
        assert_eq!(
            cleaned,
            vec![
                "--username",
                "Steve",
                "--width",
                "854",
                "--demo",
                "--gameDir",
                "/tmp/inst"
            ]
        );
    }

    /// 用本地已安装的 26.3 版本 json 真实组装一次命令，
    /// 校验 JVM / 游戏参数完整且 quick play 至多一个（需本机已下载该版本，默认忽略）
    #[test]
    #[ignore]
    fn inspect_local_26_3_args() {
        let paths = AppPaths::new().expect("初始化数据目录失败");
        let detail = match crate::core::version::read_local_version_detail(&paths, "26.3") {
            Some(d) => d,
            None => {
                println!("跳过：本地缺少 26.3 版本 json");
                return;
            }
        };
        let meta: InstanceMeta = serde_json::from_str(
            r#"{"name":"参数核对","version":"26.3","loader":"vanilla","minMemoryMb":1024,"maxMemoryMb":4096}"#,
        )
        .expect("解析实例元数据失败");
        let uuid = crate::core::auth::offline::offline_uuid("Steve");
        let account: Account = serde_json::from_str(&format!(
            r#"{{"id":"t","username":"Steve","uuid":"{}","accountType":"offline","accessToken":"0"}}"#,
            uuid
        ))
        .expect("解析账号失败");
        let inst_id = "selftest-args-26.3";
        let _ = paths.ensure_instance_dirs(inst_id);
        let inst_dir = paths.instance_dir(inst_id);

        let inputs = LaunchInputs {
            paths: &paths,
            instance_id: inst_id,
            instance_dir: &inst_dir,
            meta: &meta,
            account: &account,
            java: std::path::Path::new("/nonexistent/java"),
            detail: &detail,
            version_type: "release",
        };
        let (args, classpath) = build_command(&inputs).expect("组装启动命令失败");
        println!("--- 组装结果 {} 项 ---", args.len());
        for a in &args {
            println!("{a}");
        }

        assert!(args.iter().any(|a| a.starts_with("-Xmx")), "缺少 -Xmx");
        assert!(args.iter().any(|a| a.starts_with("-Xms")), "缺少 -Xms");
        assert!(
            args.iter().any(|a| a.starts_with("-Djava.library.path=")),
            "缺少 -Djava.library.path"
        );
        assert!(args.iter().any(|a| a == "-cp"), "缺少 -cp");
        assert!(args.iter().any(|a| a == &classpath), "缺少 classpath 值");
        assert_eq!(count_quick_play(&args), 0, "不应出现任何 quick play 参数");
        let gi = args.iter().position(|a| a == "--gameDir").expect("缺少 --gameDir");
        assert_eq!(
            std::path::Path::new(&args[gi + 1]),
            inst_dir.as_path(),
            "--gameDir 未指向实例目录"
        );
        assert!(!args.iter().any(|a| a.starts_with("${")), "存在未替换占位符");
    }
}

/// 端到端启动测试：组装命令并真实拉起 1.21.4，采集日志后结束进程
#[cfg(test)]
mod live_launch_tests {
    use super::*;
    use crate::core::java;
    use std::sync::Mutex;

    /// 26.3 真实启动回归：修复前崩于 Only one quick play option can be specified
    #[test]
    fn live_launch_26_3_no_quick_play_crash() {
        let paths = AppPaths::new().expect("初始化数据目录失败");
        let _ = paths.ensure_all();
        let detail = match crate::core::version::read_local_version_detail(&paths, "26.3") {
            Some(d) => d,
            None => {
                println!("跳过：本地缺少 26.3 版本 json");
                return;
            }
        };
        // 在 runtime/ 下查找已解压的 temurin 25（目录层级 jdk/jdk-xx/Contents/Home/bin/java）
        let mut java_path = std::path::PathBuf::new();
        if let Ok(entries) = std::fs::read_dir(paths.runtime_dir()) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if !name.starts_with("temurin-25") {
                    continue;
                }
                if let Ok(jdks) = std::fs::read_dir(e.path().join("jdk")) {
                    for j in jdks.flatten() {
                        let cand = j.path().join("Contents/Home/bin/java");
                        if cand.exists() {
                            java_path = cand;
                        }
                    }
                }
            }
        }
        if !java_path.exists() {
            println!("跳过：本地缺少 temurin 25");
            return;
        }
        let meta: InstanceMeta = serde_json::from_str(
            r#"{"name":"26.3回归","version":"26.3","loader":"vanilla","minMemoryMb":1024,"maxMemoryMb":2048}"#,
        )
        .expect("解析实例元数据失败");
        let uuid = crate::core::auth::offline::offline_uuid("Steve");
        let account: Account = serde_json::from_str(&format!(
            r#"{{"id":"test-offline","username":"Steve","uuid":"{}","accountType":"offline","accessToken":"0"}}"#,
            uuid
        ))
        .expect("解析账号失败");
        let inst_id = "selftest-26.3";
        let _ = paths.ensure_instance_dirs(inst_id);
        let inst_dir = paths.instance_dir(inst_id);

        let inputs = LaunchInputs {
            paths: &paths,
            instance_id: inst_id,
            instance_dir: &inst_dir,
            meta: &meta,
            account: &account,
            java: &java_path,
            detail: &detail,
            version_type: "release",
        };
        let (args, _cp) = build_command(&inputs).expect("组装启动命令失败");
        assert!(
            !args.iter().any(|a| a.starts_with("--quickPlay")),
            "启动参数中不应包含 quick play: {args:?}"
        );

        let mut child = Command::new(&java_path)
            .args(&args)
            .current_dir(&inst_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("拉起 Java 进程失败");
        let logs: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let mut handles = Vec::new();
        if let Some(out) = child.stdout.take() {
            let buf = logs.clone();
            handles.push(std::thread::spawn(move || {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    buf.lock().unwrap().push(line);
                }
            }));
        }
        if let Some(err) = child.stderr.take() {
            let buf = logs.clone();
            handles.push(std::thread::spawn(move || {
                for line in BufReader::new(err).lines().map_while(Result::ok) {
                    buf.lock().unwrap().push(line);
                }
            }));
        }
        let mut reached = false;
        for _ in 0..60 {
            std::thread::sleep(std::time::Duration::from_secs(2));
            let snapshot = logs.lock().unwrap().join("\n");
            if snapshot.contains("Sound engine started") || snapshot.contains("OpenAL initialized") {
                reached = true;
                break;
            }
            if let Ok(Some(_)) = child.try_wait() {
                break;
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
        let _ = child.kill();
        let _ = child.wait();
        for h in handles {
            let _ = h.join();
        }
        let all = logs.lock().unwrap().clone();
        for line in all.iter().rev().take(20).rev() {
            println!("{line}");
        }
        let joined = all.join("\n");
        assert!(
            !joined.contains("Only one quick play option"),
            "仍出现 quick play 崩溃:\n{joined}"
        );
        assert!(reached, "120 秒内未观测到主菜单音频初始化日志");
    }

    #[test]
    fn live_build_command_and_run_1_21_4() {
        let paths = AppPaths::new().expect("初始化数据目录失败");
        let _ = paths.ensure_all();
        let config = crate::config::load_config(&paths);
        let req = java::requirement_for("1.21.4", "vanilla", None, None);
        let sel = tauri::async_runtime::block_on(java::ensure_java(None, &paths, &config, &req, None))
            .expect("未找到或下载到 JDK 21");
        println!("Java: {} major={} source={}", sel.path, sel.major, sel.source);

        let detail = crate::core::version::read_local_version_detail(&paths, "1.21.4")
            .expect("缺少本地 1.21.4 版本 json");
        let meta: InstanceMeta = serde_json::from_str(
            r#"{"name":"自测实例","version":"1.21.4","loader":"vanilla","minMemoryMb":1024,"maxMemoryMb":2048}"#,
        )
        .expect("解析实例元数据失败");
        let uuid = crate::core::auth::offline::offline_uuid("Steve");
        let account: Account = serde_json::from_str(&format!(
            r#"{{"id":"test-offline","username":"Steve","uuid":"{}","accountType":"offline","accessToken":"0"}}"#,
            uuid
        ))
        .expect("解析账号失败");

        let inst_id = "selftest-1.21.4";
        let _ = paths.ensure_instance_dirs(inst_id);
        let inst_dir = paths.instance_dir(inst_id);

        let inputs = LaunchInputs {
            paths: &paths,
            instance_id: inst_id,
            instance_dir: &inst_dir,
            meta: &meta,
            account: &account,
            java: std::path::Path::new(&sel.path),
            detail: &detail,
            version_type: "release",
        };
        let (args, _classpath) = build_command(&inputs).expect("组装启动命令失败");
        println!("启动参数共 {} 项；mainClass={}", args.len(), detail.main_class);

        let mut child = Command::new(&sel.path)
            .args(&args)
            .current_dir(&inst_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("拉起 Java 进程失败");
        println!("游戏进程 PID = {}", child.id());

        let logs: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let mut handles = Vec::new();
        if let Some(out) = child.stdout.take() {
            let buf = logs.clone();
            handles.push(std::thread::spawn(move || {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    buf.lock().unwrap().push(format!("[out] {line}"));
                }
            }));
        }
        if let Some(err) = child.stderr.take() {
            let buf = logs.clone();
            handles.push(std::thread::spawn(move || {
                for line in BufReader::new(err).lines().map_while(Result::ok) {
                    buf.lock().unwrap().push(format!("[err] {line}"));
                }
            }));
        }

        // 等待主菜单关键日志，最多 150 秒
        let mut reached = false;
        for _ in 0..75 {
            std::thread::sleep(std::time::Duration::from_secs(2));
            let snapshot = logs.lock().unwrap().join("\n");
            if snapshot.contains("Sound engine started") || snapshot.contains("OpenAL initialized") {
                reached = true;
                break;
            }
            if let Ok(Some(_)) = child.try_wait() {
                break;
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
        let _ = child.kill();
        let _ = child.wait();
        for h in handles {
            let _ = h.join();
        }

        let all = logs.lock().unwrap().clone();
        let tail: Vec<String> = all.iter().rev().take(25).cloned().collect();
        for line in tail.iter().rev() {
            println!("{line}");
        }
        println!("日志总行数 = {}，到达主菜单(音频初始化) = {}", all.len(), reached);

        let joined = all.join("\n");
        assert!(!all.is_empty(), "没有任何游戏日志输出");
        assert!(joined.contains("Setting user") || joined.contains("Steve"), "日志中未出现玩家名，账号参数可能未生效");
        assert!(reached, "150 秒内未观测到主菜单音频初始化日志");
    }
}
