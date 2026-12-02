//! classpath / natives / JVM 参数拼接

use std::io::Read;
use std::path::{Path, PathBuf};

use crate::config::AppPaths;
use crate::core::version::{maven_path, rules_allow, VersionDetail};

pub fn path_separator() -> &'static str {
    if cfg!(target_os = "windows") {
        ";"
    } else {
        ":"
    }
}

pub fn natives_dir(paths: &AppPaths, version: &str) -> PathBuf {
    paths.libraries_dir().join("natives").join(version)
}

/// 库文件在本地 libraries 目录中的相对路径
pub fn lib_rel_path(lib: &crate::core::version::Library) -> String {
    if let Some(a) = lib.artifact() {
        if let Some(p) = a.path {
            return p;
        }
    }
    if let Some((_, a)) = lib.native_classifier() {
        if let Some(p) = a.path {
            return p;
        }
    }
    maven_path(&lib.name)
}

/// 拼接完整的 classpath（全部适用库 + 客户端 jar）
pub fn build_classpath(detail: &VersionDetail, paths: &AppPaths, version: &str) -> String {
    let sep = path_separator();
    let mut parts: Vec<String> = Vec::new();
    for lib in &detail.libraries {
        if !rules_allow(&lib.rules) {
            continue;
        }
        let p = paths.libraries_dir().join(lib_rel_path(lib));
        if p.exists() {
            let s = p.to_string_lossy().to_string();
            if !parts.contains(&s) {
                parts.push(s);
            }
        }
    }
    let client = paths.version_jar(version);
    if client.exists() {
        parts.push(client.to_string_lossy().to_string());
    }
    parts.join(sep)
}

/// 解压 natives 到 libraries/natives/<version>/，返回目录
pub fn extract_natives(
    detail: &VersionDetail,
    paths: &AppPaths,
    version: &str,
) -> Result<PathBuf, String> {
    let dest = natives_dir(paths, version);
    std::fs::create_dir_all(&dest).map_err(|e| format!("创建 natives 目录失败: {e}"))?;

    for lib in &detail.libraries {
        if !rules_allow(&lib.rules) || !lib.is_native_library() {
            continue;
        }
        let jar = paths.libraries_dir().join(lib_rel_path(lib));
        if !jar.exists() {
            continue;
        }
        extract_native_jar(&jar, &dest)?;
    }
    Ok(dest)
}

fn extract_native_jar(jar: &Path, dest: &Path) -> Result<(), String> {
    let file = std::fs::File::open(jar).map_err(|e| format!("打开 natives jar 失败: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("解析 natives jar 失败: {e}"))?;
    for i in 0..archive.len() {
        let mut entry = match archive.by_index(i) {
            Ok(e) => e,
            Err(_) => continue,
        };
        let name = entry.name().to_string();
        let lower = name.to_lowercase();
        if lower.starts_with("meta-inf/") || lower.ends_with(".class") || entry.is_dir() {
            continue;
        }
        if !(lower.ends_with(".dylib") || lower.ends_with(".so") || lower.ends_with(".dll")) {
            continue;
        }
        let file_name = match Path::new(&name).file_name() {
            Some(f) => f.to_string_lossy().to_string(),
            None => continue,
        };
        let target = dest.join(file_name);
        if target.exists() {
            continue;
        }
        let mut buf = Vec::new();
        if entry.read_to_end(&mut buf).is_ok() {
            let _ = std::fs::write(&target, &buf);
        }
    }
    Ok(())
}

/// 展开 arguments 中的一项（可能是字符串或带 rules 的对象）
pub fn expand_argument(value: &serde_json::Value) -> Vec<String> {
    if let Some(s) = value.as_str() {
        return vec![s.to_string()];
    }
    if let Some(obj) = value.as_object() {
        // rules 判断
        if let Some(rules) = obj.get("rules").and_then(|r| r.as_array()) {
            if !args_rules_allow(rules) {
                return Vec::new();
            }
        }
        match obj.get("value") {
            Some(serde_json::Value::String(s)) => return vec![s.clone()],
            Some(serde_json::Value::Array(arr)) => {
                return arr
                    .iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            }
            _ => {}
        }
    }
    Vec::new()
}

/// 启动器启用的可选特性：一个都不启用
/// （无 demo、无自定义分辨率、无 quick play），因此任何声明特性为 true 的规则都不匹配
fn feature_enabled(_name: &str) -> bool {
    false
}

/// 判断规则里的 features 是否与启动器实际启用的特性一致
fn features_match(features: &serde_json::Value) -> bool {
    let map = match features.as_object() {
        Some(m) => m,
        None => return false,
    };
    for (key, want) in map {
        let enabled = feature_enabled(key);
        let want = want.as_bool().unwrap_or(true);
        if enabled != want {
            return false;
        }
    }
    true
}

fn args_rules_allow(rules: &[serde_json::Value]) -> bool {
    let mut allow = false;
    for rule in rules {
        let action = rule.get("action").and_then(|a| a.as_str()).unwrap_or("allow");
        let mut matched = true;
        // 特性判定与 os 判定解耦：仅带 features 的规则同样要过滤，
        // 否则 quickPlay 等占位符参数会被整体放行（Only one quick play option 崩溃根因）
        if let Some(features) = rule.get("features") {
            if !features_match(features) {
                matched = false;
            }
        }
        if let Some(os) = rule.get("os") {
            if let Some(name) = os.get("name").and_then(|n| n.as_str()) {
                if name != crate::core::version::current_os_name() {
                    matched = false;
                }
            }
            if let Some(arch) = os.get("arch").and_then(|n| n.as_str()) {
                let cur = if cfg!(target_arch = "aarch64") { "arm64" } else { "x86_64" };
                if arch != cur {
                    matched = false;
                }
            }
        }
        if matched {
            allow = action != "disallow";
        }
    }
    allow
}

/// 占位符替换表
pub struct Placeholders {
    pub auth_player_name: String,
    pub auth_uuid: String,
    pub auth_access_token: String,
    pub version_name: String,
    pub game_directory: String,
    pub assets_root: String,
    pub assets_index_name: String,
    pub user_type: String,
    pub version_type: String,
    pub natives_directory: String,
    pub classpath: String,
    pub launcher_name: String,
    pub launcher_version: String,
    pub user_properties: String,
    pub game_assets: String,
}

impl Placeholders {
    pub fn apply(&self, input: &str) -> String {
        input
            .replace("${auth_player_name}", &self.auth_player_name)
            .replace("${auth_uuid}", &self.auth_uuid)
            .replace("${auth_access_token}", &self.auth_access_token)
            .replace("${auth_session}", &self.auth_access_token)
            .replace("${version_name}", &self.version_name)
            .replace("${game_directory}", &self.game_directory)
            .replace("${assets_root}", &self.assets_root)
            .replace("${game_assets}", &self.game_assets)
            .replace("${assets_index_name}", &self.assets_index_name)
            .replace("${user_type}", &self.user_type)
            .replace("${version_type}", &self.version_type)
            .replace("${natives_directory}", &self.natives_directory)
            .replace("${classpath}", &self.classpath)
            .replace("${launcher_name}", &self.launcher_name)
            .replace("${launcher_version}", &self.launcher_version)
            .replace("${user_properties}", &self.user_properties)
            .replace("${clientid}", "")
            .replace("${auth_xuid}", "")
    }
}
