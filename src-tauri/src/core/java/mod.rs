//! Java 检测与一键安装
//!
//! 关键背景：Legacy Forge / LaunchWrapper（MC ≤ 1.13）依赖 Java 8 的 `URLClassLoader`
//! 体系，Java 9+ 把 `AppClassLoader` 从 `URLClassLoader` 解绑，直接抛
//! `ClassCastException: AppClassLoader cannot be cast to URLClassLoader`。
//! 因此这类实例必须用 JDK 8，且不能接受更高版本。

pub mod adoptium;
pub mod detect;

use serde::Serialize;

use crate::config::{AppConfig, AppPaths};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaSelection {
    pub path: String,
    pub major: u32,
    pub required: u32,
    /// config / system / runtime / downloaded
    pub source: String,
    pub detail: String,
    /// 实际使用的 Java 是否满足实例需求
    pub compatible: bool,
    /// 自动切换说明（如自动下载后切换），供日志面板输出
    pub note: Option<String>,
}

/// 实例的 Java 需求（纯数据，可序列化给前端展示）
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaRequirement {
    /// 必需 JDK 主版本
    pub major: u32,
    /// true 表示必须精确等于 major（JDK 8 这类老启动链），false 表示 ≥ major 即可
    pub strict: bool,
    /// 判定依据（中文说明，可直接展示）
    pub reason: String,
}

/// 「需要 JDK X / 当前 Java Y」检查结果，供版本设置弹窗与设置页展示
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaCheckInfo {
    pub required_major: u32,
    /// 展示文案，如「JDK 8」
    pub required_label: String,
    pub strict: bool,
    pub reason: String,
    /// 实际会被使用的 java 可执行文件
    pub current_path: Option<String>,
    pub current_major: Option<u32>,
    pub current_label: Option<String>,
    pub compatible: bool,
    pub auto_download: bool,
    /// 状态文案：需要 JDK 8 / 当前 Java 21（不兼容）
    pub message: String,
}

/// 解析形如 `1.12.2` / `1.21.4-pre1` / `26.3` 的版本号，返回 (major, minor, patch)
pub fn parse_release_triplet(v: &str) -> Option<(u32, u32, u32)> {
    adoptium::parse_release_number(v.trim())
}

fn version_le(mc: Option<(u32, u32, u32)>, major: u32, minor: u32, patch: u32) -> bool {
    match mc {
        Some((a, b, c)) => (a, b, c) <= (major, minor, patch),
        None => false,
    }
}

/// 加载器版本号首段（forge 形如 `14.23.5.2860`、`1.12.2-14.23.5.2860`、`36.2.34`）
fn loader_major_number(loader_version: Option<&str>) -> Option<u32> {
    let lv = loader_version?.trim();
    let lv = lv.rsplit('-').next().unwrap_or(lv);
    let head: String = lv.chars().take_while(|c| c.is_ascii_digit()).collect();
    head.parse::<u32>().ok()
}

/// 是否为 Legacy Forge / LaunchWrapper 启动链
fn is_legacy_launchwrapper(
    mc: Option<(u32, u32, u32)>,
    loader: &str,
    loader_version: Option<&str>,
) -> bool {
    let loader = loader.to_ascii_lowercase();
    let is_forge = loader.contains("forge") && !loader.contains("neoforge");

    // 1.13 及更早：无论原版还是 Forge，全部是 LaunchWrapper / 老启动链
    if version_le(mc, 1, 13, 2) {
        return true;
    }
    // Forge 版本号能反推：forge 14.x 对应 1.12.2，≤14 视为 1.13 及更早
    if is_forge {
        if let Some(major) = loader_major_number(loader_version) {
            if major > 0 && major <= 14 {
                return true;
            }
        }
    }
    false
}

/// 纯函数：按实例 MC 版本 + 加载器推导必需 JDK 主版本
///
/// 规则（规格 §6.1 映射表 + LaunchWrapper 约束）：
/// - Legacy Forge / LaunchWrapper 或 MC ≤ 1.13 → JDK 8（严格匹配）
/// - MC ≤ 1.16.5 → JDK 8
/// - MC 1.17 – 1.20.4 → JDK 17
/// - MC ≥ 1.20.5 → JDK 21
/// - 版本号无法解析 → 用版本文件 javaVersion，缺省 JDK 21（降级不崩溃）
pub fn requirement_for(
    game_version: &str,
    loader: &str,
    loader_version: Option<&str>,
    json_java: Option<u32>,
) -> JavaRequirement {
    let mc = parse_release_triplet(game_version);

    if is_legacy_launchwrapper(mc, loader, loader_version) {
        return JavaRequirement {
            major: 8,
            strict: true,
            reason: format!(
                "版本 {game_version} 使用 LaunchWrapper 启动链，仅支持 JDK 8（Java 9+ 的 AppClassLoader 不再是 URLClassLoader，会抛 ClassCastException）"
            ),
        };
    }

    if let Some((1, minor, patch)) = mc {
        if minor <= 16 {
            return JavaRequirement {
                major: 8,
                strict: true,
                reason: format!("版本 {game_version} 位于 JDK 8 区间（≤1.16.5）"),
            };
        }
        if minor <= 20 && patch <= 4 {
            return JavaRequirement {
                major: 17,
                strict: false,
                reason: format!("版本 {game_version} 位于 JDK 17 区间（1.17–1.20.4）"),
            };
        }
        return JavaRequirement {
            major: 21,
            strict: false,
            reason: format!("版本 {game_version} 位于 JDK 21 区间（≥1.20.5）"),
        };
    }

    if let Some(jv) = json_java.filter(|v| *v > 0) {
        return JavaRequirement {
            major: jv,
            strict: jv == 8,
            reason: format!("版本号无法解析，按版本文件 javaVersion 推断为 JDK {jv}"),
        };
    }

    JavaRequirement {
        major: 21,
        strict: false,
        reason: "版本号无法解析且版本文件缺少 javaVersion，降级按 JDK 21 处理".to_string(),
    }
}

/// 纯函数：实际 Java 主版本是否满足需求
pub fn is_compatible(req: &JavaRequirement, actual: u32) -> bool {
    if req.strict {
        actual == req.major
    } else {
        actual >= req.major
    }
}

/// 纯函数：不兼容时的中文提示（启动拒绝 + 日志面板共用）
pub fn describe_incompatible(req: &JavaRequirement, detected_major: Option<u32>) -> String {
    match detected_major {
        Some(actual) if actual == req.major => format!(
            "当前实例需 JDK {}，检测到 Java {}（不兼容的发行版？），请在设置或版本设置中改用 JDK {}，或开启「Java 自动下载」",
            req.major, actual, req.major
        ),
        Some(actual) => format!(
            "当前实例需 JDK {}，检测到 Java {}（不兼容），请在设置或版本设置中改用 JDK {}，或开启「Java 自动下载」",
            req.major, actual, req.major
        ),
        None => format!(
            "当前实例需 JDK {}，未检测到可用的 Java，请在设置或版本设置中指定 JDK {}，或开启「Java 自动下载」",
            req.major, req.major
        ),
    }
}

/// 判定某游戏版本所需的 JDK 主版本（兼容旧调用点）
pub fn required_jdk(paths: &AppPaths, game_version: &str) -> u32 {
    let json_java = crate::core::version::read_local_version_detail(paths, game_version)
        .and_then(|d| d.java_version)
        .map(|jv| jv.major_version)
        .filter(|v| *v > 0);
    requirement_for(game_version, "vanilla", None, json_java).major
}

/// runtime 目录下已下载的 JDK 候选（按主版本降序）
fn runtime_candidates(paths: &AppPaths) -> Vec<(String, u32, String)> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(paths.runtime_dir()) {
        for e in entries.flatten() {
            if let Some(java) = detect::find_java_in(&e.path(), 0) {
                if let Some((major, detail)) = detect::probe_java(&java) {
                    out.push((java.to_string_lossy().to_string(), major, detail));
                }
            }
        }
    }
    out.sort_by(|a, b| b.1.cmp(&a.1));
    out
}

/// 按 ensure_java 的同一优先级挑出「实际会被使用」的 Java（不下载、不报错）
pub fn inspect_current(
    paths: &AppPaths,
    config: &AppConfig,
    req: &JavaRequirement,
    instance_java: Option<&str>,
) -> (Option<(String, u32, String)>, Option<u32>) {
    // 实例级（版本设置弹窗）指定的 Java 优先于全局配置
    let chosen = instance_java
        .filter(|p| !p.trim().is_empty())
        .map(|p| p.to_string())
        .or_else(|| config.java_path.clone());
    let configured = chosen.as_ref().and_then(|p| {
        detect::verify_java(p).map(|(major, detail)| (p.clone(), major, detail))
    });
    if let Some((path, major, detail)) = &configured {
        if is_compatible(req, *major) {
            return (Some((path.clone(), *major, detail.clone())), Some(*major));
        }
    }

    let installed = detect::detect_all();
    if let Some(info) = installed.iter().find(|i| is_compatible(req, i.major)) {
        return (
            Some((info.path.clone(), info.major, info.detail.clone())),
            Some(info.major),
        );
    }

    if let Some((path, major, detail)) =
        runtime_candidates(paths).into_iter().find(|(_, m, _)| is_compatible(req, *m))
    {
        return (Some((path, major, detail)), Some(major));
    }

    // 没有兼容的：报告「检测到的第一个」供提示使用
    let detected = configured
        .map(|(_, m, _)| m)
        .or_else(|| installed.first().map(|i| i.major));
    (None, detected)
}

/// 生成「需要 JDK X / 当前 Java Y」状态信息（纯查询，供前端展示）
pub fn check_info(
    paths: &AppPaths,
    config: &AppConfig,
    req: &JavaRequirement,
    instance_java: Option<&str>,
) -> JavaCheckInfo {
    let (current, detected) = inspect_current(paths, config, req, instance_java);
    let compatible = current.is_some();
    let current_major = current.as_ref().map(|(_, m, _)| *m).or(detected);
    let current_label = current_major.map(|m| format!("Java {m}"));
    let message = if compatible {
        format!(
            "需要 JDK {} / 当前 Java {}",
            req.major,
            current_major.unwrap_or(req.major)
        )
    } else {
        format!(
            "需要 JDK {} / 当前 {}（不兼容）",
            req.major,
            current_label.clone().unwrap_or_else(|| "未检测到 Java".to_string())
        )
    };
    JavaCheckInfo {
        required_major: req.major,
        required_label: format!("JDK {}", req.major),
        strict: req.strict,
        reason: req.reason.clone(),
        current_path: current.as_ref().map(|(p, _, _)| p.clone()),
        current_major,
        current_label,
        compatible,
        auto_download: config.java_auto_download,
        message,
    }
}

/// 确保存在满足要求的 Java：配置 → 系统 → runtime → 自动下载
pub async fn ensure_java(
    app: Option<tauri::AppHandle>,
    paths: &AppPaths,
    config: &AppConfig,
    req: &JavaRequirement,
    instance_java: Option<&str>,
) -> Result<JavaSelection, String> {
    let required = req.major;

    // 1. 实例级 / 配置文件中的手动路径（不兼容时记录检测值，继续找其它候选）
    let chosen = instance_java
        .filter(|p| !p.trim().is_empty())
        .map(|p| p.to_string())
        .or_else(|| config.java_path.clone());
    let mut detected: Option<u32> = None;
    if let Some(p) = &chosen {
        if let Some((major, detail)) = detect::verify_java(p) {
            if is_compatible(req, major) {
                return Ok(JavaSelection {
                    path: p.clone(),
                    major,
                    required,
                    source: "config".to_string(),
                    detail,
                    compatible: true,
                    note: None,
                });
            }
            detected = Some(major);
        }
    }

    // 2. 系统已安装（按主版本降序，取第一个满足的）
    let installed = detect::detect_all();
    if let Some(info) = installed.iter().find(|i| is_compatible(req, i.major)) {
        let note = detected.map(|m| {
            format!(
                "设置中指定的 Java {} 不满足需求，已自动改用系统 Java {}",
                m, info.major
            )
        });
        return Ok(JavaSelection {
            path: info.path.clone(),
            major: info.major,
            required,
            source: "system".to_string(),
            detail: info.detail.clone(),
            compatible: true,
            note,
        });
    }
    if detected.is_none() {
        detected = installed.first().map(|i| i.major);
    }

    // 3. runtime 中已下载
    if let Some((path, major, detail)) =
        runtime_candidates(paths).into_iter().find(|(_, m, _)| is_compatible(req, *m))
    {
        return Ok(JavaSelection {
            path,
            major,
            required,
            source: "runtime".to_string(),
            detail,
            compatible: true,
            note: None,
        });
    }

    // 4. 自动下载（受设置页「Java 自动下载」开关控制）
    if !config.java_auto_download {
        return Err(describe_incompatible(req, detected));
    }
    let download = adoptium::download_jdk(app, paths, required).await;
    let (path, major, detail) = match download {
        Ok(v) => v,
        Err(e) => {
            // 自动下载失败时仍要给出「需要 JDK X / 当前 Java Y」的可执行建议，不得只抛下载错误
            return Err(format!(
                "{}；自动下载 JDK {} 失败：{}",
                describe_incompatible(req, detected),
                required,
                e
            ));
        }
    };
    if !is_compatible(req, major) {
        return Err(format!(
            "已自动下载 Java {major}，但仍不满足当前实例需 JDK {} 的要求，请在设置或版本设置中手动指定 JDK {}",
            required, required
        ));
    }
    Ok(JavaSelection {
        path,
        major,
        required,
        source: "downloaded".to_string(),
        detail,
        compatible: true,
        note: Some(format!(
            "已自动下载并切换 Java {major}（实例需要 JDK {required}）"
        )),
    })
}

/// 列出全部候选 Java（含 runtime 中的）
pub fn list_all(paths: &AppPaths) -> Vec<detect::JavaInfo> {
    let mut list = detect::detect_all();
    for (path, major, detail) in runtime_candidates(paths) {
        if !list.iter().any(|i| i.path == path) {
            list.push(detect::JavaInfo {
                path,
                major,
                vendor: "Temurin (StarCore)".to_string(),
                detail,
            });
        }
    }
    list.sort_by(|a, b| b.major.cmp(&a.major));
    list
}

/// 设置页「Java 管理」列表项：在检测结果上补充缓存归属（规格 §6.4 / §6.6）
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaManageItem {
    pub path: String,
    pub major: u32,
    pub vendor: String,
    pub detail: String,
    /// 是否位于本启动器缓存目录 runtime/java/（可删除）
    pub cached: bool,
    /// 缓存根目录（仅 cached = true 时有值）
    pub home: Option<String>,
}

/// 列出全部 Java 供设置页管理（含「自动下载缓存 / 系统安装」来源标记）
pub fn manage_list(paths: &AppPaths) -> Vec<JavaManageItem> {
    list_all(paths)
        .into_iter()
        .map(|info| {
            let home = cached_home_for(paths, &info.path);
            JavaManageItem {
                cached: home.is_some(),
                home: home.map(|p| p.to_string_lossy().to_string()),
                path: info.path,
                major: info.major,
                vendor: info.vendor,
                detail: info.detail,
            }
        })
        .collect()
}

/// 解析 java 可执行文件所属的缓存根目录
///
/// 严格限制在 `runtime/java/temurin-*` 之下，越界（软链跳出、系统 JDK、手动选择的 Java）
/// 一律返回 None，保证删除命令不可能碰到缓存目录之外的任何文件。
pub fn cached_home_for(paths: &AppPaths, exe: &str) -> Option<std::path::PathBuf> {
    if exe.trim().is_empty() {
        return None;
    }
    let root = paths.runtime_dir().join("java");
    let root_abs = root.canonicalize().unwrap_or(root);
    let exe_path = std::path::PathBuf::from(exe);
    let exe_abs = exe_path.canonicalize().unwrap_or(exe_path);
    let rel = exe_abs.strip_prefix(&root_abs).ok()?;
    let first = rel.components().next()?;
    let name = first.as_os_str().to_string_lossy().to_string();
    if !name.starts_with("temurin-") {
        return None;
    }
    Some(root_abs.join(name))
}

/// 删除本启动器自动下载的缓存 JDK（仅 runtime/java/temurin-* ）
pub fn remove_cached(paths: &AppPaths, exe: &str) -> Result<std::path::PathBuf, String> {
    let home = cached_home_for(paths, exe)
        .ok_or_else(|| "只能删除本启动器自动下载的 Java（runtime/java/temurin-* 目录）".to_string())?;
    if !home.exists() {
        return Err(format!("目录不存在：{}", home.display()));
    }
    std::fs::remove_dir_all(&home).map_err(|e| format!("删除 {} 失败：{e}", home.display()))?;
    Ok(home)
}

/// 测试指定 Java 是否可执行（实际运行一次 `java -version`）
pub fn test_java(exe: &str) -> Result<(u32, String), String> {
    let p = std::path::PathBuf::from(exe);
    if !p.exists() {
        return Err(format!("文件不存在：{exe}"));
    }
    match detect::probe_java(&p) {
        Some((major, _detail)) => Ok((major, format!("可用 · JDK {major}"))),
        None => Err("无法执行 java -version，可能不是有效的 Java 可执行文件".to_string()),
    }
}

#[cfg(test)]
mod java_requirement_tests {
    use super::*;

    fn req(version: &str) -> JavaRequirement {
        requirement_for(version, "vanilla", None, None)
    }

    /// 1.12.2 + Java 21 → 不兼容（LaunchWrapper 崩溃场景）
    #[test]
    fn legacy_1_12_2_rejects_java_21() {
        let r = req("1.12.2");
        assert_eq!(r.major, 8);
        assert!(r.strict, "1.12.2 必须严格使用 JDK 8");
        assert!(!is_compatible(&r, 21));
        assert!(is_compatible(&r, 8));
    }

    /// 1.12.2 + Java 8 → 通过
    #[test]
    fn legacy_1_12_2_accepts_java_8() {
        let r = req("1.12.2");
        assert!(is_compatible(&r, 8));
        assert!(!is_compatible(&r, 17));
    }

    /// 1.12.2 + Forge（loaderVersion 14.23.5.2860）同样强制 8
    #[test]
    fn legacy_forge_1_12_2_forces_java_8() {
        let r = requirement_for("1.12.2", "forge", Some("14.23.5.2860"), None);
        assert_eq!(r.major, 8);
        assert!(r.strict);
        assert!(!is_compatible(&r, 21));
    }

    /// 1.20.1 + Java 17 → 通过
    #[test]
    fn mc_1_20_1_accepts_java_17() {
        let r = req("1.20.1");
        assert_eq!(r.major, 17);
        assert!(is_compatible(&r, 17));
        // 非严格区间允许更高版本
        assert!(is_compatible(&r, 21));
        assert!(!is_compatible(&r, 8));
    }

    /// 1.21.4 + Java 21 → 通过
    #[test]
    fn mc_1_21_4_accepts_java_21() {
        let r = req("1.21.4");
        assert_eq!(r.major, 21);
        assert!(is_compatible(&r, 21));
        assert!(!is_compatible(&r, 17));
    }

    /// 1.16.5 → 8；1.20.5 → 21 的边界
    #[test]
    fn mapping_boundaries() {
        assert_eq!(req("1.16.5").major, 8);
        assert_eq!(req("1.17").major, 17);
        assert_eq!(req("1.20.4").major, 17);
        assert_eq!(req("1.20.5").major, 21);
        assert_eq!(req("1.13.2").major, 8);
    }

    /// 未知版本解析失败：降级为版本文件 javaVersion，再缺省 21，不崩溃
    #[test]
    fn unknown_version_degrades_without_panic() {
        let r = requirement_for("garbage-version", "vanilla", None, None);
        assert_eq!(r.major, 21);
        assert!(!r.strict);
        let r2 = requirement_for("", "vanilla", None, Some(8));
        assert_eq!(r2.major, 8);
        assert!(r2.strict);
        assert!(is_compatible(&r2, 8));
    }

    /// 不兼容提示文案包含「需 JDK」与「不兼容」关键词
    #[test]
    fn incompatible_message_is_chinese_and_explicit() {
        let r = req("1.12.2");
        let msg = describe_incompatible(&r, Some(21));
        assert!(msg.contains("需 JDK 8"));
        assert!(msg.contains("Java 21"));
        assert!(msg.contains("不兼容"));
        let msg_none = describe_incompatible(&r, None);
        assert!(msg_none.contains("未检测到"));
    }
}

/// 设置页 Java 管理：缓存归属识别与受控删除（规格 §6.4 / §6.6 第 5 条）
#[cfg(test)]
mod java_manage_tests {
    use super::*;
    use crate::config::AppPaths;

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "starcore-java-manage-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("runtime/java/temurin-8-x64")).unwrap();
        std::fs::create_dir_all(dir.join("runtime/java/other-dir")).unwrap();
        dir
    }

    fn stub(path: &std::path::Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"stub").unwrap();
    }

    /// runtime/java/temurin-* 下的 java 被识别为「自动下载缓存」
    #[test]
    fn cached_home_accepts_temurin_cache() {
        let root = temp_root("hit");
        let paths = AppPaths::with_root(root.clone());
        let exe = root.join("runtime/java/temurin-8-x64/Contents/Home/bin/java");
        stub(&exe);
        let home = cached_home_for(&paths, exe.to_str().unwrap()).expect("应识别为缓存");
        assert!(home.ends_with("temurin-8-x64"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// 缓存根之外、以及非 temurin- 前缀目录一律不算缓存（删除通道拿不到这些路径）
    #[test]
    fn cached_home_rejects_outside_path() {
        let root = temp_root("miss");
        let paths = AppPaths::with_root(root.clone());
        let outside = root.join("versions/1.21.4/bin/java");
        stub(&outside);
        assert!(cached_home_for(&paths, outside.to_str().unwrap()).is_none());
        assert!(cached_home_for(&paths, "/usr/bin/java").is_none());
        let other = root.join("runtime/java/other-dir/bin/java");
        stub(&other);
        assert!(cached_home_for(&paths, other.to_str().unwrap()).is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// 对非缓存路径调用删除必须以中文错误拒绝，且目录保持完好
    #[test]
    fn remove_cached_refuses_non_cache_path() {
        let root = temp_root("rm");
        let paths = AppPaths::with_root(root.clone());
        let err = remove_cached(&paths, "/usr/bin/java").unwrap_err();
        assert!(err.contains("只能删除"));
        assert!(root.join("runtime/java/other-dir").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// 只删除目标 temurin 目录，同级其他目录不受影响
    #[test]
    fn remove_cached_deletes_only_target() {
        let root = temp_root("del");
        let paths = AppPaths::with_root(root.clone());
        let exe = root.join("runtime/java/temurin-21-arm64/Contents/Home/bin/java");
        stub(&exe);
        let home = remove_cached(&paths, exe.to_str().unwrap()).unwrap();
        assert!(!home.exists());
        assert!(root.join("runtime/java/temurin-8-x64").exists());
        assert!(root.join("runtime/java/other-dir").exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
