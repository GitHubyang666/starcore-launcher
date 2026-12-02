//! 模组元数据解析：fabric.mod.json / mods.toml / neoforge.mods.toml

use std::fs::File;
use std::io::Read;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ModMeta {
    pub file_name: String,
    pub path: String,
    pub enabled: bool,
    /// fabric / forge / neoforge / unknown
    pub loader: String,
    pub mod_id: Option<String>,
    pub name: Option<String>,
    pub version: Option<String>,
    pub description: Option<String>,
    pub authors: Vec<String>,
    /// 兼容 MC 版本约束（原始字符串）
    pub mc_version_constraint: Option<String>,
    /// 前置依赖 mod id
    pub depends: Vec<String>,
    pub environment: Option<String>,
    pub file_size: u64,
    pub parse_error: Option<String>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl ModMeta {
    pub fn display_name(&self) -> String {
        self.name
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| self.file_name.clone())
    }
}

fn read_zip_entry(path: &Path, name: &str) -> Option<String> {
    let file = File::open(path).ok()?;
    let mut archive = zip::ZipArchive::new(file).ok()?;
    let mut entry = archive.by_name(name).ok()?;
    let mut buf = String::new();
    entry.read_to_string(&mut buf).ok()?;
    Some(buf)
}

fn json_str(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(|x| x.as_str()).map(|s| s.to_string())
}

/// 解析 fabric.mod.json
fn parse_fabric(path: &Path) -> Option<(String, Option<String>, Option<String>, Option<String>, Vec<String>, Option<String>, Vec<String>, Option<String>)> {
    let text = read_zip_entry(path, "fabric.mod.json")?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let mod_id = json_str(&v, "id");
    let name = json_str(&v, "name");
    let version = json_str(&v, "version");
    let description = json_str(&v, "description").map(|s| strip_markdown(&s));
    let mut authors: Vec<String> = Vec::new();
    match v.get("authors") {
        Some(Value::Array(arr)) => {
            for a in arr {
                match a {
                    Value::String(s) => authors.push(s.clone()),
                    Value::Object(o) => {
                        if let Some(n) = o.get("name").and_then(|x| x.as_str()) {
                            authors.push(n.to_string());
                        }
                    }
                    _ => {}
                }
            }
        }
        Some(Value::String(s)) => authors.push(s.clone()),
        _ => {}
    }
    let mut depends: Vec<String> = Vec::new();
    let mut mc_constraint: Option<String> = None;
    if let Some(deps) = v.get("depends") {
        if let Some(obj) = deps.as_object() {
            for (k, val) in obj {
                if k == "minecraft" {
                    mc_constraint = match val {
                        Value::String(s) => Some(s.clone()),
                        Value::Array(a) => Some(
                            a.iter()
                                .filter_map(|x| x.as_str())
                                .collect::<Vec<_>>()
                                .join(" "),
                        ),
                        _ => None,
                    };
                } else if k == "fabricloader" || k == "java" {
                    continue;
                } else {
                    depends.push(k.clone());
                }
            }
        }
    }
    let environment = json_str(&v, "environment");
    Some((mod_id?, name, version, description, authors, mc_constraint, depends, environment))
}

fn strip_markdown(s: &str) -> String {
    s.replace("**", "").replace('\n', " ").trim().to_string()
}

/// 解析 mods.toml / neoforge.mods.toml
fn parse_toml_mod(path: &Path, file: &str) -> Option<(String, Option<String>, Option<String>, Option<String>, Vec<String>, Option<String>, Vec<String>, Option<String>)> {
    let text = read_zip_entry(path, file)?;
    let v: toml::Value = text.parse().ok()?;
    let mods = v.get("mods")?.as_array()?;
    let first = mods.first()?;
    let table = first.as_table()?;
    let mod_id = table.get("modId").and_then(|x| x.as_str()).map(|s| s.to_string());
    let name = table
        .get("displayName")
        .and_then(|x| x.as_str())
        .map(|s| s.to_string());
    let version = table
        .get("version")
        .and_then(|x| x.as_str())
        .map(|s| s.to_string());
    let description = table
        .get("description")
        .and_then(|x| x.as_str())
        .map(|s| s.to_string());
    let mut authors: Vec<String> = Vec::new();
    if let Some(a) = table.get("authors").and_then(|x| x.as_str()) {
        for part in a.split(',') {
            let p = part.trim();
            if !p.is_empty() {
                authors.push(p.to_string());
            }
        }
    }
    // 依赖
    let mut depends: Vec<String> = Vec::new();
    let mut mc_constraint: Option<String> = None;
    if let Some(deps) = v.get("dependencies").and_then(|x| x.as_table()) {
        for (_owner, list) in deps {
            if let Some(arr) = list.as_array() {
                for d in arr {
                    if let Some(t) = d.as_table() {
                        let dep_id = t.get("modId").and_then(|x| x.as_str()).unwrap_or_default();
                        if dep_id == "minecraft" {
                            mc_constraint = t
                                .get("versionRange")
                                .and_then(|x| x.as_str())
                                .map(|s| s.to_string());
                        } else if dep_id != "forge" && dep_id != "neoforge" && dep_id != "java" {
                            if !dep_id.is_empty() {
                                depends.push(dep_id.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    Some((mod_id?, name, version, description, authors, mc_constraint, depends, None))
}

/// 解析单个模组 jar（不管启用状态）
pub fn parse_mod(path: &Path) -> ModMeta {
    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let lower = file_name.to_lowercase();
    let mut meta = ModMeta {
        file_name: file_name.clone(),
        path: path.to_string_lossy().to_string(),
        enabled: !lower.ends_with(".disabled"),
        loader: "unknown".to_string(),
        file_size: std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
        ..Default::default()
    };

    // 禁用状态的文件后缀不是 .jar，zip 仍可解析
    let parsed = parse_fabric(path)
        .map(|r| (r, "fabric"))
        .or_else(|| parse_toml_mod(path, "META-INF/neoforge.mods.toml").map(|r| (r, "neoforge")))
        .or_else(|| parse_toml_mod(path, "META-INF/mods.toml").map(|r| (r, "forge")));

    match parsed {
        Some(((mod_id, name, version, description, authors, mc, depends, env), loader)) => {
            meta.loader = loader.to_string();
            meta.mod_id = Some(mod_id);
            meta.name = name;
            meta.version = version;
            meta.description = description;
            meta.authors = authors;
            meta.mc_version_constraint = mc;
            meta.depends = depends;
            meta.environment = env;
        }
        None => {
            meta.parse_error = Some("无法读取信息".to_string());
        }
    }
    meta
}

/// 判断游戏版本是否满足约束（支持 >= <= > < = ~ ^ 与 x 通配，空格为 AND）
pub fn mc_version_matches(game_version: &str, constraint: &str) -> bool {
    let c = constraint.trim();
    if c.is_empty() || c == "*" {
        return true;
    }
    let gv = parse_version(game_version);
    if gv.is_none() {
        return true;
    }
    let gv = gv.unwrap();
    // OR：||
    for alt in c.split("||") {
        let alt = alt.trim();
        if alt.is_empty() {
            continue;
        }
        let mut all_ok = true;
        for token in alt.split_whitespace() {
            if !match_single(&gv, token) {
                all_ok = false;
                break;
            }
        }
        if all_ok {
            return true;
        }
    }
    false
}

fn parse_version(s: &str) -> Option<Vec<u32>> {
    let cleaned: String = s
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    if cleaned.is_empty() {
        return None;
    }
    Some(
        cleaned
            .split('.')
            .filter(|x| !x.is_empty())
            .map(|x| x.parse::<u32>().unwrap_or(0))
            .collect(),
    )
}

fn cmp_versions(a: &[u32], b: &[u32]) -> i32 {
    let len = a.len().max(b.len());
    for i in 0..len {
        let av = *a.get(i).unwrap_or(&0);
        let bv = *b.get(i).unwrap_or(&0);
        if av > bv {
            return 1;
        }
        if av < bv {
            return -1;
        }
    }
    0
}

fn match_single(gv: &[u32], token: &str) -> bool {
    let token = token.trim();
    if token.is_empty() || token == "*" {
        return true;
    }
    let (op, rest) = if let Some(r) = token.strip_prefix(">=") {
        (">=", r)
    } else if let Some(r) = token.strip_prefix("<=") {
        ("<=", r)
    } else if let Some(r) = token.strip_prefix(">") {
        (">", r)
    } else if let Some(r) = token.strip_prefix("<") {
        ("<", r)
    } else if let Some(r) = token.strip_prefix('=') {
        ("=", r)
    } else if let Some(r) = token.strip_prefix('~') {
        ("~", r)
    } else if let Some(r) = token.strip_prefix('^') {
        ("^", r)
    } else {
        ("=", token)
    };
    let rest = rest.trim();
    // 通配 1.20.x
    if rest.contains('x') || rest.contains('X') {
        let parts: Vec<&str> = rest.split('.').collect();
        for (i, p) in parts.iter().enumerate() {
            if p.eq_ignore_ascii_case("x") {
                return true;
            }
            let pv: u32 = p.parse().unwrap_or(0);
            if *gv.get(i).unwrap_or(&0) != pv {
                return false;
            }
        }
        return true;
    }
    let rv = match parse_version(rest) {
        Some(v) => v,
        None => return true,
    };
    let c = cmp_versions(gv, &rv);
    match op {
        ">=" => c >= 0,
        "<=" => c <= 0,
        ">" => c > 0,
        "<" => c < 0,
        "~" => c >= 0 && gv.first() == rv.first(),
        "^" => c >= 0 && cmp_versions(gv, &[rv.first().copied().unwrap_or(0), 0, 0]) >= 0,
        _ => c == 0,
    }
}
