//! 实例目录布局与增删改查

use std::path::{Path, PathBuf};

use crate::config::AppPaths;
use crate::core::manifest::{read_meta, write_meta, InstanceItem, InstanceMeta};

pub const INSTANCE_SUBDIRS: [&str; 5] = ["mods", "saves", "resourcepacks", "shaderpacks", "screenshots"];

/// 清洗实例名，得到合法目录名
pub fn sanitize_dir_name(name: &str) -> String {
    let mut s: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0' => '_',
            _ => c,
        })
        .collect();
    s = s.trim().trim_matches('.').to_string();
    if s.is_empty() {
        s = "instance".to_string();
    }
    s
}

/// 生成不重复的实例目录
fn unique_dir(root: &Path, name: &str) -> PathBuf {
    let base = sanitize_dir_name(name);
    let mut candidate = root.join(&base);
    let mut i = 2;
    while candidate.exists() {
        candidate = root.join(format!("{base}-{i}"));
        i += 1;
    }
    candidate
}

/// 首次创建实例所需的全部子目录
pub fn ensure_instance_dirs(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("创建实例目录失败: {e}"))?;
    for sub in INSTANCE_SUBDIRS {
        std::fs::create_dir_all(dir.join(sub))
            .map_err(|e| format!("创建 {sub} 目录失败: {e}"))?;
    }
    Ok(())
}

fn count_mods(dir: &Path) -> usize {
    let mods = dir.join("mods");
    match std::fs::read_dir(mods) {
        Ok(entries) => entries
            .flatten()
            .filter(|e| {
                let n = e.file_name().to_string_lossy().to_lowercase();
                n.ends_with(".jar") || n.ends_with(".jar.disabled")
            })
            .count(),
        Err(_) => 0,
    }
}

/// 读取本机版本 json 里的 type 字段（release / snapshot / old_beta / old_alpha），
/// 只读本地文件，不访问网络；读不到时返回空串。
pub fn local_version_type(paths: &AppPaths, version: &str) -> String {
    let path = paths.version_json(version);
    let Ok(text) = std::fs::read_to_string(path) else {
        return String::new();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return String::new();
    };
    value
        .get("type")
        .and_then(|t| t.as_str())
        .unwrap_or_default()
        .to_string()
}

fn to_item(paths: &AppPaths, dir: &Path) -> Option<InstanceItem> {
    let meta = read_meta(dir).ok()?;
    let id = dir.file_name()?.to_string_lossy().to_string();
    let version_type = local_version_type(paths, &meta.version);
    Some(InstanceItem {
        id,
        dir: dir.to_string_lossy().to_string(),
        mod_count: count_mods(dir),
        loader_label: meta.loader_label().to_string(),
        version_type,
        meta,
    })
}

pub fn list_instances(paths: &AppPaths) -> Vec<InstanceItem> {
    let root = paths.instances_dir();
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&root) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                if let Some(item) = to_item(paths, &p) {
                    out.push(item);
                }
            }
        }
    }
    out.sort_by(|a, b| b.meta.created_at.cmp(&a.meta.created_at));
    out
}

pub fn find_instance(paths: &AppPaths, id: &str) -> Option<InstanceItem> {
    let dir = paths.instances_dir().join(id);
    if !dir.is_dir() {
        return None;
    }
    to_item(paths, &dir)
}

pub fn create_instance(
    paths: &AppPaths,
    name: &str,
    version: &str,
    loader: &str,
    loader_version: Option<String>,
    min_mem: u32,
    max_mem: u32,
) -> Result<InstanceItem, String> {
    if name.trim().is_empty() {
        return Err("实例名不能为空".to_string());
    }
    let root = paths.instances_dir();
    std::fs::create_dir_all(&root).map_err(|e| format!("创建实例根目录失败: {e}"))?;
    let dir = unique_dir(&root, name);
    ensure_instance_dirs(&dir)?;

    let mut meta = InstanceMeta::new(name.trim(), version, loader, loader_version);
    meta.min_memory_mb = min_mem.max(512);
    meta.max_memory_mb = max_mem.max(min_mem).max(1024);
    write_meta(&dir, &meta)?;

    to_item(paths, &dir).ok_or_else(|| "读取新建实例失败".to_string())
}

pub fn update_instance(paths: &AppPaths, id: &str, meta: InstanceMeta) -> Result<InstanceItem, String> {
    let dir = paths.instances_dir().join(id);
    if !dir.is_dir() {
        return Err(format!("实例 {id} 不存在"));
    }
    write_meta(&dir, &meta)?;
    to_item(paths, &dir).ok_or_else(|| "读取实例失败".to_string())
}

/// 删除实例目录（仅实例目录，共享的 versions/libraries/assets 保留）
pub fn delete_instance(paths: &AppPaths, id: &str) -> Result<(), String> {
    let dir = paths.instances_dir().join(id);
    if !dir.is_dir() {
        return Err(format!("实例 {id} 不存在"));
    }
    // 安全检查：必须是 instances 目录的直接子目录
    let canon = dir.canonicalize().map_err(|e| format!("解析路径失败: {e}"))?;
    let root = paths
        .instances_dir()
        .canonicalize()
        .map_err(|e| format!("解析实例根目录失败: {e}"))?;
    if canon.parent() != Some(root.as_path()) {
        return Err("非法的实例目录".to_string());
    }
    std::fs::remove_dir_all(&canon).map_err(|e| format!("删除实例失败: {e}"))
}

/// 端到端测试：实例元数据落盘 + 实例间文件隔离 + 删除实例
#[cfg(test)]
mod live_instance_tests {
    use super::*;

    #[test]
    fn instance_isolation_and_delete() {
        let paths = crate::config::AppPaths::new().expect("paths");
        let a = create_instance(&paths, "隔离测试A", "1.21.4", "vanilla", None, 2048, 4096)
            .expect("创建实例 A 失败");
        let b = create_instance(&paths, "隔离测试B", "1.21.4", "vanilla", None, 2048, 4096)
            .expect("创建实例 B 失败");
        assert_ne!(a.id, b.id, "两个实例目录不应相同");

        let dir_a = paths.instance_dir(&a.id);
        let dir_b = paths.instance_dir(&b.id);
        let meta_text = std::fs::read_to_string(dir_a.join("instance.json")).expect("instance.json 未落盘");
        let meta: serde_json::Value = serde_json::from_str(&meta_text).expect("instance.json 非法");
        println!("A 元数据 = {meta_text}");
        assert_eq!(meta["version"], "1.21.4");
        assert_eq!(meta["loader"], "vanilla");
        assert_eq!(meta["maxMemoryMb"], 4096);
        for sub in ["mods", "saves", "resourcepacks", "shaderpacks", "screenshots"] {
            assert!(dir_a.join(sub).is_dir(), "{sub} 目录未创建");
        }

        std::fs::write(dir_a.join("saves").join("world-a.dat"), b"a").expect("写存档失败");
        assert!(dir_a.join("saves").join("world-a.dat").exists());
        assert!(
            !dir_b.join("saves").join("world-a.dat").exists(),
            "实例 B 不应看到实例 A 的存档"
        );

        delete_instance(&paths, &a.id).expect("删除实例 A 失败");
        assert!(!dir_a.exists(), "实例 A 目录应已删除");
        assert!(find_instance(&paths, &b.id).is_some(), "实例 B 应仍然存在");

        delete_instance(&paths, &b.id).expect("删除实例 B 失败");
        println!("实例隔离与删除验证完成: a={} b={}", a.id, b.id);
    }
}
