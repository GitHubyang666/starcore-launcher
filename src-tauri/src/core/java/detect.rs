//! 系统 Java 检测与版本解析

use std::path::PathBuf;
use std::process::Command;

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaInfo {
    pub path: String,
    pub major: u32,
    pub vendor: String,
    pub detail: String,
}

/// 解析 `java -version` 输出中的主版本号
pub fn parse_java_major(output: &str) -> Option<u32> {
    // 匹配 version "21.0.3" / version "1.8.0_392"
    let idx = output.find("version \"")?;
    let rest = &output[idx + "version \"".len()..];
    let ver: String = rest.chars().take_while(|c| *c != '"').collect();
    let first: u32 = ver.split(['.', '_', '-']).next()?.parse().ok()?;
    if first == 1 {
        let second: u32 = ver.split(['.', '_']).nth(1)?.parse().ok()?;
        Some(second)
    } else {
        Some(first)
    }
}

/// 执行 java -version 并返回（主版本, 完整输出）
pub fn probe_java(path: &PathBuf) -> Option<(u32, String)> {
    if !path.exists() {
        return None;
    }
    let output = Command::new(path).arg("-version").output().ok()?;
    let mut text = String::from_utf8_lossy(&output.stderr).to_string();
    text.push_str(&String::from_utf8_lossy(&output.stdout));
    let major = parse_java_major(&text)?;
    Some((major, text.trim().to_string()))
}

fn push_candidate(list: &mut Vec<PathBuf>, p: PathBuf) {
    if !list.contains(&p) {
        list.push(p);
    }
}

/// 常见安装位置 + PATH 扫描
pub fn candidate_paths() -> Vec<PathBuf> {
    let mut list: Vec<PathBuf> = Vec::new();

    #[cfg(target_os = "macos")]
    {
        // 系统 JVM 目录
        if let Ok(entries) = std::fs::read_dir("/Library/Java/JavaVirtualMachines") {
            for e in entries.flatten() {
                let home = e.path().join("Contents/Home/bin/java");
                push_candidate(&mut list, home);
            }
        }
        if let Ok(entries) = std::fs::read_dir("/System/Volumes/Data/Library/Java/JavaVirtualMachines") {
            for e in entries.flatten() {
                push_candidate(&mut list, e.path().join("Contents/Home/bin/java"));
            }
        }
        let home = std::env::var("HOME").unwrap_or_default();
        if !home.is_empty() {
            let base = PathBuf::from(&home).join("Library/Java/JavaVirtualMachines");
            if let Ok(entries) = std::fs::read_dir(&base) {
                for e in entries.flatten() {
                    push_candidate(&mut list, e.path().join("Contents/Home/bin/java"));
                }
            }
        }
        // Homebrew
        for p in [
            "/opt/homebrew/opt/openjdk/bin/java",
            "/opt/homebrew/opt/openjdk@21/bin/java",
            "/opt/homebrew/opt/openjdk@17/bin/java",
            "/opt/homebrew/opt/openjdk@11/bin/java",
            "/opt/homebrew/opt/openjdk@8/bin/java",
            "/usr/local/opt/openjdk/bin/java",
        ] {
            push_candidate(&mut list, PathBuf::from(p));
        }
        // 常见 JDK 管理工具
        for p in [
            "/Library/Java/JavaVirtualMachines/temurin-21.jdk/Contents/Home/bin/java",
            "/Library/Java/JavaVirtualMachines/temurin-17.jdk/Contents/Home/bin/java",
            "/Library/Java/JavaVirtualMachines/temurin-8.jdk/Contents/Home/bin/java",
        ] {
            push_candidate(&mut list, PathBuf::from(p));
        }
    }

    #[cfg(target_os = "linux")]
    {
        for p in [
            "/usr/bin/java",
            "/usr/local/bin/java",
            "/usr/lib/jvm/default-java/bin/java",
        ] {
            push_candidate(&mut list, PathBuf::from(p));
        }
        if let Ok(entries) = std::fs::read_dir("/usr/lib/jvm") {
            for e in entries.flatten() {
                push_candidate(&mut list, e.path().join("bin/java"));
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        for p in [
            r"C:\Program Files\Java\jdk-21\bin\java.exe",
            r"C:\Program Files\Eclipse Adoptium\jdk-21\bin\java.exe",
        ] {
            push_candidate(&mut list, PathBuf::from(p));
        }
    }

    // PATH
    if let Ok(path_var) = std::env::var("PATH") {
        let sep = if cfg!(target_os = "windows") { ';' } else { ':' };
        for dir in path_var.split(sep) {
            if dir.trim().is_empty() {
                continue;
            }
            let exe = if cfg!(target_os = "windows") { "java.exe" } else { "java" };
            let p = PathBuf::from(dir).join(exe);
            if p.exists() {
                push_candidate(&mut list, p);
            }
        }
    }
    // JAVA_HOME
    if let Ok(jh) = std::env::var("JAVA_HOME") {
        if !jh.is_empty() {
            let exe = if cfg!(target_os = "windows") { "java.exe" } else { "java" };
            push_candidate(&mut list, PathBuf::from(jh).join("bin").join(exe));
        }
    }

    list
}

fn vendor_of(detail: &str) -> String {
    let lower = detail.to_lowercase();
    if lower.contains("temurin") || lower.contains("adoptium") {
        "Temurin".to_string()
    } else if lower.contains("zulu") || lower.contains("azul") {
        "Zulu".to_string()
    } else if lower.contains("graal") {
        "GraalVM".to_string()
    } else if lower.contains("corretto") {
        "Corretto".to_string()
    } else if lower.contains("openjdk") {
        "OpenJDK".to_string()
    } else if lower.contains("java(tm)") {
        "Oracle JDK".to_string()
    } else {
        "Java".to_string()
    }
}

/// 扫描系统全部可用 Java
pub fn detect_all() -> Vec<JavaInfo> {
    let mut out: Vec<JavaInfo> = Vec::new();
    for path in candidate_paths() {
        if let Some((major, detail)) = probe_java(&path) {
            let p = path.to_string_lossy().to_string();
            if out.iter().any(|i| i.path == p) {
                continue;
            }
            out.push(JavaInfo {
                path: p,
                major,
                vendor: vendor_of(&detail),
                detail,
            });
        }
    }
    out.sort_by(|a, b| b.major.cmp(&a.major));
    out
}

/// 检查指定路径的 java 是否可用，返回主版本
pub fn verify_java(path: &str) -> Option<(u32, String)> {
    probe_java(&PathBuf::from(path))
}

/// 在 runtime 目录中查找已下载的 JDK 可执行文件
pub fn find_runtime_java(runtime_dir: &PathBuf, feature: u32) -> Option<(String, u32, String)> {
    let entries = std::fs::read_dir(runtime_dir).ok()?;
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !name.starts_with(&format!("temurin-{feature}-")) {
            continue;
        }
        let dir = e.path();
        if let Some(java) = find_java_in(&dir, 0) {
            if let Some((major, detail)) = probe_java(&java) {
                if major >= feature {
                    return Some((java.to_string_lossy().to_string(), major, detail));
                }
            }
        }
    }
    None
}

/// 在解压目录中递归查找 bin/java（macOS 为 Contents/Home/bin/java）
pub fn find_java_in(dir: &PathBuf, depth: usize) -> Option<PathBuf> {
    if depth > 4 {
        return None;
    }
    let exe = if cfg!(target_os = "windows") { "java.exe" } else { "java" };
    let direct = dir.join("bin").join(exe);
    if direct.exists() {
        return Some(direct);
    }
    let mac = dir.join("Contents").join("Home").join("bin").join(exe);
    if mac.exists() {
        return Some(mac);
    }
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                if let Some(found) = find_java_in(&p, depth + 1) {
                    return Some(found);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_major_versions() {
        assert_eq!(parse_java_major("openjdk version \"21.0.3\" 2024-04-16"), Some(21));
        assert_eq!(parse_java_major("java version \"1.8.0_402\""), Some(8));
        assert_eq!(parse_java_major("openjdk version \"17.0.10\" 2024-01-16"), Some(17));
    }
}
