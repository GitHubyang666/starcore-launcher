//! 实例内模组 / 光影 / 资源包本地管理

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::core::manifest::InstanceMeta;
use crate::core::mods::metadata::{mc_version_matches, parse_mod, ModMeta};

fn join_err<E: std::fmt::Display>(what: &str) -> impl Fn(E) -> String + '_ {
    move |e| format!("{what}: {e}")
}

/// 扫描实例 mods 目录并做兼容性检查
pub fn list_mods(instance_dir: &Path, instance: &InstanceMeta) -> Vec<ModMeta> {
    let mods_dir = instance_dir.join("mods");
    let mut list: Vec<ModMeta> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&mods_dir) {
        for e in entries.flatten() {
            let p = e.path();
            if !p.is_file() {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_lowercase();
            if name.ends_with(".jar") || name.ends_with(".jar.disabled") {
                list.push(parse_mod(&p));
            }
        }
    }
    list.sort_by(|a, b| a.display_name().cmp(&b.display_name()));

    // 计算告警需要的信息
    let present_ids: Vec<String> = list
        .iter()
        .filter_map(|m| m.mod_id.clone())
        .collect();
    let mut id_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for id in &present_ids {
        *id_counts.entry(id.clone()).or_insert(0) += 1;
    }

    for m in list.iter_mut() {
        let mut warnings: Vec<String> = Vec::new();
        // 加载器兼容
        let inst_loader = instance.loader.as_str();
        match (inst_loader, m.loader.as_str()) {
            ("fabric", "forge") | ("fabric", "neoforge") => {
                warnings.push("加载器不兼容：该模组需要 Forge/NeoForge，当前实例为 Fabric".to_string())
            }
            ("forge", "fabric") | ("neoforge", "fabric") => {
                warnings.push("加载器不兼容：该模组需要 Fabric，当前实例为 Forge/NeoForge".to_string())
            }
            ("vanilla", "fabric") | ("vanilla", "forge") | ("vanilla", "neoforge") => {
                warnings.push("加载器不兼容：当前实例未安装模组加载器（原版），该模组不会生效".to_string())
            }
            _ => {}
        }
        // MC 版本
        if let Some(c) = &m.mc_version_constraint {
            if !mc_version_matches(&instance.version, c) {
                warnings.push(format!("可能不兼容此游戏版本（要求 {c}）"));
            }
        }
        // 前置缺失
        for dep in &m.depends {
            if !present_ids.iter().any(|id| id == dep) {
                warnings.push(format!("缺少前置：{dep}"));
            }
        }
        // 重复
        if let Some(id) = &m.mod_id {
            if id_counts.get(id).copied().unwrap_or(0) > 1 {
                warnings.push(format!("存在重复模组：{id}"));
            }
        }
        m.warnings = warnings;
    }
    list
}

/// 启用 / 禁用（后缀切换）
pub fn set_mod_enabled(instance_dir: &Path, file_name: &str, enabled: bool) -> Result<String, String> {
    let dir = instance_dir.join("mods");
    let from = dir.join(file_name);
    if !from.is_file() {
        return Err(format!("文件不存在: {file_name}"));
    }
    let (from_name, to_name) = if enabled {
        if !file_name.to_lowercase().ends_with(".jar.disabled") {
            return Err("该模组已处于启用状态".to_string());
        }
        (
            file_name.to_string(),
            file_name.trim_end_matches(".disabled").to_string(),
        )
    } else {
        if file_name.to_lowercase().ends_with(".jar.disabled") {
            return Err("该模组已处于禁用状态".to_string());
        }
        (file_name.to_string(), format!("{file_name}.disabled"))
    };
    let to = dir.join(&to_name);
    if to.exists() {
        return Err(format!("目标文件已存在: {to_name}"));
    }
    std::fs::rename(dir.join(&from_name), &to).map_err(join_err("重命名失败"))?;
    Ok(to_name)
}

pub fn delete_mod(instance_dir: &Path, file_name: &str) -> Result<(), String> {
    let p = instance_dir.join("mods").join(file_name);
    if !p.is_file() {
        return Err(format!("文件不存在: {file_name}"));
    }
    std::fs::remove_file(&p).map_err(join_err("删除失败"))
}

fn unique_dest(dir: &Path, file_name: &str) -> PathBuf {
    let p = Path::new(file_name);
    let stem = p
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "file".to_string());
    let ext = p
        .extension()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let mut candidate = dir.join(file_name);
    let mut i = 1;
    while candidate.exists() {
        let name = if ext.is_empty() {
            format!("{stem} ({i})")
        } else {
            format!("{stem} ({i}).{ext}")
        };
        candidate = dir.join(name);
        i += 1;
    }
    candidate
}

/// 从本地导入文件到实例子目录，返回导入的文件名
pub fn import_files(
    instance_dir: &Path,
    subdir: &str,
    sources: &[String],
    allowed_ext: &[&str],
) -> Result<Vec<String>, String> {
    let dest_dir = instance_dir.join(subdir);
    std::fs::create_dir_all(&dest_dir).map_err(join_err("创建目录失败"))?;
    let mut imported = Vec::new();
    for s in sources {
        let src = PathBuf::from(s);
        if !src.is_file() {
            return Err(format!("文件不存在: {s}"));
        }
        let name = src
            .file_name()
            .map(|x| x.to_string_lossy().to_string())
            .unwrap_or_default();
        let lower = name.to_lowercase();
        if !allowed_ext.iter().any(|e| lower.ends_with(e)) {
            return Err(format!("不支持的文件类型: {name}（仅支持 {}）", allowed_ext.join(" / ")));
        }
        let dest = unique_dest(&dest_dir, &name);
        std::fs::copy(&src, &dest).map_err(join_err("复制文件失败"))?;
        imported.push(
            dest.file_name()
                .map(|x| x.to_string_lossy().to_string())
                .unwrap_or_default(),
        );
    }
    Ok(imported)
}

// ---------- 光影 ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackItem {
    pub file_name: String,
    pub path: String,
    pub file_size: u64,
    pub name: Option<String>,
    pub description: Option<String>,
    #[serde(default)]
    pub format: Option<i64>,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub warnings: Vec<String>,
}

fn shaderpack_name(path: &Path, file_name: &str) -> Option<String> {
    let file = File::open(path).ok()?;
    let mut archive = zip::ZipArchive::new(file).ok()?;
    // 包内存在 shaders/ 目录即视为光影包
    let has_shaders = (0..archive.len()).any(|i| {
        archive
            .by_index(i)
            .map(|f| f.name().starts_with("shaders/"))
            .unwrap_or(false)
    });
    if has_shaders {
        Some(
            Path::new(file_name)
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| file_name.to_string()),
        )
    } else {
        Some(file_name.to_string())
    }
}

pub fn list_shaderpacks(instance_dir: &Path, instance: &InstanceMeta) -> Vec<PackItem> {
    let dir = instance_dir.join("shaderpacks");
    let mut out = Vec::new();
    let mut iris_installed = false;
    if let Ok(entries) = std::fs::read_dir(instance_dir.join("mods")) {
        for e in entries.flatten() {
            let n = e.file_name().to_string_lossy().to_lowercase();
            if n.contains("iris") || n.contains("optifine") || n.contains("oculus") {
                iris_installed = true;
            }
        }
    }
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for e in entries.flatten() {
            let p = e.path();
            if !p.is_file() {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_string();
            let lower = name.to_lowercase();
            if !(lower.ends_with(".zip") || lower.ends_with(".jar")) {
                continue;
            }
            let mut warnings = Vec::new();
            if !iris_installed {
                warnings.push("当前实例未安装 Iris/OptiFine，光影可能无法生效".to_string());
            }
            out.push(PackItem {
                file_size: std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0),
                name: shaderpack_name(&p, &name),
                description: None,
                format: None,
                active: instance.active_shaderpack.as_deref() == Some(name.as_str()),
                enabled: true,
                warnings,
                path: p.to_string_lossy().to_string(),
                file_name: name,
            });
        }
    }
    out.sort_by(|a, b| a.file_name.cmp(&b.file_name));
    out
}

// ---------- 资源包 ----------

fn read_pack_mcmeta(path: &Path) -> Option<(Option<String>, Option<String>, Option<i64>)> {
    let file = File::open(path).ok()?;
    let mut archive = zip::ZipArchive::new(file).ok()?;
    let mut entry = archive.by_name("pack.mcmeta").ok()?;
    let mut buf = String::new();
    entry.read_to_string(&mut buf).ok()?;
    let v: Value = serde_json::from_str(&buf).ok()?;
    let pack = v.get("pack")?;
    let format = pack.get("pack_format").and_then(|x| x.as_i64());
    let desc_val = pack.get("description");
    let (name, description) = match desc_val {
        Some(Value::String(s)) => (Some(sanitize_mc_text(s)), Some(sanitize_mc_text(s))),
        Some(Value::Object(o)) => {
            let text = o
                .get("text")
                .and_then(|x| x.as_str())
                .map(sanitize_mc_text);
            (text.clone(), text)
        }
        _ => (None, None),
    };
    Some((name, description, format))
}

/// 去除 Minecraft 文本中的 §颜色代码
fn sanitize_mc_text(s: &str) -> String {
    let mut out = String::new();
    let mut skip = false;
    for c in s.chars() {
        if skip {
            skip = false;
            continue;
        }
        if c == '§' {
            skip = true;
            continue;
        }
        out.push(c);
    }
    out.trim().to_string()
}

pub fn list_resourcepacks(instance_dir: &Path, instance: &InstanceMeta) -> Vec<PackItem> {
    let dir = instance_dir.join("resourcepacks");
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for e in entries.flatten() {
            let p = e.path();
            if !p.is_file() {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_string();
            let lower = name.to_lowercase();
            if !(lower.ends_with(".zip") || lower.ends_with(".jar")) {
                continue;
            }
            let meta = read_pack_mcmeta(&p);
            let (pack_name, description, format) = match meta {
                Some((n, d, f)) => (n, d, f),
                None => (None, None, None),
            };
            let warnings = if meta_is_none(&pack_name, &format) {
                vec!["无法读取 pack.mcmeta，可能不是有效资源包".to_string()]
            } else {
                Vec::new()
            };
            out.push(PackItem {
                file_size: std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0),
                name: pack_name,
                description,
                format,
                active: instance.resource_packs.iter().any(|r| r == &name),
                enabled: instance.resource_packs.iter().any(|r| r == &name),
                warnings,
                path: p.to_string_lossy().to_string(),
                file_name: name,
            });
        }
    }
    out.sort_by(|a, b| a.file_name.cmp(&b.file_name));
    out
}

fn meta_is_none(name: &Option<String>, format: &Option<i64>) -> bool {
    name.is_none() && format.is_none()
}

/// 删除实例子目录中的指定文件
pub fn delete_in_subdir(instance_dir: &Path, subdir: &str, file_name: &str) -> Result<(), String> {
    let p = instance_dir.join(subdir).join(file_name);
    if !p.is_file() {
        return Err(format!("文件不存在: {file_name}"));
    }
    std::fs::remove_file(&p).map_err(join_err("删除失败"))
}

/// 端到端测试：Modrinth 在线下载 + 本地模组/光影/资源包管理
#[cfg(test)]
mod live_mods_tests {
    use super::*;
    use crate::core::mods::online::{install_from_url, modrinth_search, modrinth_versions};

    fn install_first(query: &str, project_type: &str, loader: &str, dir: &std::path::Path) -> String {
        let resp = tauri::async_runtime::block_on(modrinth_search(query, project_type, Some("1.21.4"), Some(loader)))
            .expect("Modrinth 搜索失败");
        println!("[{project_type}] 搜索 {query} 命中 {} 条", resp.total_hits);
        let hit = resp.hits.first().expect("搜索结果为空").clone();
        let versions =
            tauri::async_runtime::block_on(modrinth_versions(&hit.project_id, Some("1.21.4"), Some(loader)))
                .expect("获取版本列表失败");
        let ver = versions.first().expect("版本列表为空").clone();
        let file = ver
            .files
            .iter()
            .find(|f| f.primary)
            .or_else(|| ver.files.first())
            .expect("版本无文件")
            .clone();
        println!("选取 {} {} -> {}", hit.title, ver.version_number, file.filename);
        let target = dir.to_path_buf();
        let path = tauri::async_runtime::block_on(install_from_url(
            None,
            &target,
            &file.url,
            &file.filename,
            file.hashes.get("sha1").cloned(),
        ))
        .expect("下载安装失败");
        assert!(std::path::Path::new(&path).exists(), "文件未落盘: {path}");
        file.filename
    }

    #[test]
    fn live_mod_shader_resourcepack_flow() {
        let paths = crate::config::AppPaths::new().expect("paths");
        let inst_id = "selftest-1.21.4";
        let _ = paths.ensure_instance_dirs(inst_id);
        let dir = paths.instance_dir(inst_id);

        let meta: InstanceMeta = serde_json::from_str(
            r#"{"name":"自测实例","version":"1.21.4","loader":"fabric"}"#,
        )
        .expect("meta");

        // 1) 模组在线下载 + 元数据解析
        let mod_file = install_first("sodium", "mod", "fabric", &dir.join("mods"));
        let mods = list_mods(&dir, &meta);
        let parsed = mods.iter().find(|m| m.file_name == mod_file || m.file_name == format!("{mod_file}.disabled"));
        println!("模组列表 {} 项: {:?}", mods.len(), mods.iter().map(|m| (&m.name, &m.version, m.enabled)).collect::<Vec<_>>());
        assert!(parsed.is_some(), "扫描未包含刚下载的模组");
        let parsed = parsed.unwrap();
        assert!(parsed.name.as_deref().map(|s| !s.is_empty()).unwrap_or(false), "模组名称解析失败");

        // 2) 禁用 / 启用
        let disabled_to = set_mod_enabled(&dir, &mod_file, false).expect("禁用失败");
        assert!(disabled_to.ends_with(".disabled"), "禁用后应改后缀: {disabled_to}");
        assert!(dir.join("mods").join(&disabled_to).exists());
        let re_enabled = set_mod_enabled(&dir, &disabled_to, true).expect("启用失败");
        assert_eq!(re_enabled, mod_file, "启用后应恢复原名");

        // 3) 加载器不匹配告警（vanilla 实例装 Fabric 模组）
        let vanilla_meta: InstanceMeta = serde_json::from_str(
            r#"{"name":"vanilla","version":"1.21.4","loader":"vanilla"}"#,
        )
        .unwrap();
        let warn_mods = list_mods(&dir, &vanilla_meta);
        let has_loader_warn = warn_mods.iter().any(|m| m
            .warnings
            .iter()
            .any(|w| w.contains("加载器") || w.contains("不兼容")));
        println!("vanilla 实例告警命中 = {has_loader_warn}，告警示例: {:?}",
            warn_mods.iter().flat_map(|m| m.warnings.clone()).collect::<Vec<_>>());
        assert!(has_loader_warn, "未产生加载器不兼容告警");

        // 4) 光影
        let shader_file = install_first("complementary", "shaderpack", "fabric", &dir.join("shaderpacks"));
        let shaders = list_shaderpacks(&dir, &meta);
        println!("光影列表: {:?}", shaders.iter().map(|s| (&s.file_name, &s.name)).collect::<Vec<_>>());
        assert!(shaders.iter().any(|s| s.file_name == shader_file), "光影列表未包含已下载文件");

        // 5) 资源包
        let rp_file = install_first("faithful", "resourcepack", "fabric", &dir.join("resourcepacks"));
        let packs = list_resourcepacks(&dir, &meta);
        println!("资源包列表: {:?}", packs.iter().map(|p| (&p.file_name, &p.name)).collect::<Vec<_>>());
        assert!(packs.iter().any(|p| p.file_name == rp_file), "资源包列表未包含已下载文件");
    }
}
