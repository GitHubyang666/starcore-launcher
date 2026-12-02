//! 用户配置与本地数据目录管理
//!
//! 运行时配置使用 TOML（`config.toml`）：
//! - 模板见仓库根目录 `config.example.toml`，本地私有配置不入库；
//! - 源码中不硬编码任何 Client ID，微软 OAuth Client ID 只从
//!   `config.toml` 的 `[auth.microsoft] ms_client_id` 读取；
//! - 兼容旧版 `config.json`：首次启动自动迁移到 TOML，旧文件改名保留。

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const APP_DIR_NAME: &str = "StarCore";

/// 运行时配置文件名（本地私有，已加入 .gitignore）
pub const CONFIG_FILE_NAME: &str = "config.toml";
/// 旧版 JSON 配置文件名（仅用于一次性迁移）
pub const LEGACY_CONFIG_FILE_NAME: &str = "config.json";

/// 下载源
pub const SOURCE_OFFICIAL: &str = "official";
pub const SOURCE_BMCLAPI: &str = "bmclapi";
pub const PROXY_NONE: &str = "none";
pub const PROXY_SYSTEM: &str = "system";
pub const PROXY_CUSTOM: &str = "custom";

/// 外观主题（规格 §1.1）：跟随系统（默认）/ 白天 / 夜间
pub const THEME_SYSTEM: &str = "system";
pub const THEME_LIGHT: &str = "light";
pub const THEME_DARK: &str = "dark";

/// 写入新 config.toml 时的文件头注释
const CONFIG_HEADER: &str = "\
# StarCore 星核启动器 · 运行时本地配置（config.toml）
#
# 本文件是本地私有配置，已写入 .gitignore，请勿提交到公开仓库。
# 模板与字段说明见仓库根目录的 config.example.toml。
#
# 微软登录所需的 OAuth Client ID 填写在 [auth.microsoft] 段的 ms_client_id，
# 注册步骤见 README「微软登录（Entra 应用注册）」。留空时微软登录入口置灰。
";

/// 用户配置（对外契约，前端使用 camelCase）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    /// 外观主题：system 跟随系统（默认）/ light 白天 / dark 夜间
    pub theme: String,
    /// 手动指定的 Java 可执行文件路径
    pub java_path: Option<String>,
    /// 下载源：official / bmclapi
    pub download_source: String,
    /// 默认最小内存（MB）
    pub default_min_memory_mb: u32,
    /// 默认最大内存（MB）
    pub default_max_memory_mb: u32,
    /// 默认游戏窗口宽
    pub window_width: u32,
    /// 默认游戏窗口高
    pub window_height: u32,
    /// 微软 OAuth Client ID（来自 config.toml 的 [auth.microsoft] ms_client_id）
    pub ms_client_id: Option<String>,
    /// CurseForge API Key（来自 config.toml 的 [auth.curseforge] api_key）
    pub curseforge_api_key: Option<String>,
    /// 版本隔离开关（关闭时游戏目录退回共享目录）
    pub version_isolation: bool,
    /// 网络代理模式：none / system / custom
    pub network_proxy: String,
    /// 自定义代理地址（network_proxy = custom 时生效）
    pub network_proxy_url: Option<String>,
    /// 是否写入日志文件 logs/launcher.log
    pub log_output: bool,
    /// 缺少合格 Java 时是否自动下载 Temurin
    pub java_auto_download: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: THEME_SYSTEM.to_string(),
            java_path: None,
            download_source: SOURCE_OFFICIAL.to_string(),
            default_min_memory_mb: 2048,
            default_max_memory_mb: 4096,
            window_width: 854,
            window_height: 480,
            ms_client_id: None,
            curseforge_api_key: None,
            version_isolation: true,
            network_proxy: PROXY_NONE.to_string(),
            network_proxy_url: None,
            log_output: true,
            java_auto_download: true,
        }
    }
}

impl AppConfig {
    /// 规范化非法值，保证运行期安全
    pub fn normalize(&mut self) {
        if self.theme != THEME_LIGHT && self.theme != THEME_DARK && self.theme != THEME_SYSTEM {
            self.theme = THEME_SYSTEM.to_string();
        }
        if self.download_source != SOURCE_OFFICIAL && self.download_source != SOURCE_BMCLAPI {
            self.download_source = SOURCE_OFFICIAL.to_string();
        }
        self.default_min_memory_mb = self.default_min_memory_mb.clamp(512, 16384);
        self.default_max_memory_mb = self.default_max_memory_mb.clamp(1024, 16384);
        if self.default_max_memory_mb < self.default_min_memory_mb {
            self.default_max_memory_mb = self.default_min_memory_mb;
        }
        self.window_width = self.window_width.clamp(320, 7680);
        self.window_height = self.window_height.clamp(240, 4320);
        if let Some(p) = &self.java_path {
            if p.trim().is_empty() {
                self.java_path = None;
            }
        }
        if let Some(id) = &self.ms_client_id {
            let t = id.trim().to_string();
            self.ms_client_id = if t.is_empty() { None } else { Some(t) };
        }
        if let Some(k) = &self.curseforge_api_key {
            let t = k.trim().to_string();
            self.curseforge_api_key = if t.is_empty() { None } else { Some(t) };
        }
        if self.network_proxy != PROXY_SYSTEM && self.network_proxy != PROXY_CUSTOM {
            self.network_proxy = PROXY_NONE.to_string();
        }
        if let Some(proxy) = &self.network_proxy_url {
            let t = proxy.trim().to_string();
            let valid = t.starts_with("http://") || t.starts_with("https://") || t.starts_with("socks5://");
            self.network_proxy_url = if t.is_empty() || !valid { None } else { Some(t) };
        }
        if self.network_proxy == PROXY_CUSTOM && self.network_proxy_url.is_none() {
            self.network_proxy = PROXY_NONE.to_string();
        }
    }
}

/// config.toml 中的 [auth.microsoft] 段
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MicrosoftAuthSection {
    /// 微软 Entra 应用（客户端）ID；空字符串表示未配置
    pub ms_client_id: String,
}

/// config.toml 中的 [auth.curseforge] 段
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CurseforgeAuthSection {
    pub api_key: String,
}

/// config.toml 中的 [auth] 段
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AuthSection {
    pub microsoft: MicrosoftAuthSection,
    pub curseforge: CurseforgeAuthSection,
}

impl AuthSection {
    /// 是否已配置可用的微软 OAuth Client ID
    pub fn has_microsoft_client_id(&self) -> bool {
        !self.microsoft.ms_client_id.trim().is_empty()
    }
}

/// 磁盘上的 TOML 配置结构（与 config.example.toml 字段一一对应）
///
/// 说明：TOML 要求标量键位于表之前，故 `auth` 必须是最后一个字段。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TomlConfig {
    pub theme: String,
    pub download_source: String,
    pub default_min_memory_mb: u32,
    pub default_max_memory_mb: u32,
    pub window_width: u32,
    pub window_height: u32,
    pub version_isolation: bool,
    pub network_proxy: String,
    pub network_proxy_url: String,
    pub log_output: bool,
    pub java_auto_download: bool,
    pub java_path: String,
    pub auth: AuthSection,
}

impl Default for TomlConfig {
    fn default() -> Self {
        Self::from_app(&AppConfig::default())
    }
}

impl TomlConfig {
    pub fn from_app(cfg: &AppConfig) -> Self {
        Self {
            theme: cfg.theme.clone(),
            download_source: cfg.download_source.clone(),
            default_min_memory_mb: cfg.default_min_memory_mb,
            default_max_memory_mb: cfg.default_max_memory_mb,
            window_width: cfg.window_width,
            window_height: cfg.window_height,
            version_isolation: cfg.version_isolation,
            network_proxy: cfg.network_proxy.clone(),
            network_proxy_url: cfg.network_proxy_url.clone().unwrap_or_default(),
            log_output: cfg.log_output,
            java_auto_download: cfg.java_auto_download,
            java_path: cfg.java_path.clone().unwrap_or_default(),
            auth: AuthSection {
                microsoft: MicrosoftAuthSection {
                    ms_client_id: cfg.ms_client_id.clone().unwrap_or_default(),
                },
                curseforge: CurseforgeAuthSection {
                    api_key: cfg.curseforge_api_key.clone().unwrap_or_default(),
                },
            },
        }
    }

    pub fn to_app(&self) -> AppConfig {
        let non_empty = |s: &str| {
            let t = s.trim();
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        };
        AppConfig {
            theme: self.theme.clone(),
            java_path: non_empty(&self.java_path),
            download_source: self.download_source.clone(),
            default_min_memory_mb: self.default_min_memory_mb,
            default_max_memory_mb: self.default_max_memory_mb,
            window_width: self.window_width,
            window_height: self.window_height,
            ms_client_id: non_empty(&self.auth.microsoft.ms_client_id),
            curseforge_api_key: non_empty(&self.auth.curseforge.api_key),
            version_isolation: self.version_isolation,
            network_proxy: self.network_proxy.clone(),
            network_proxy_url: non_empty(&self.network_proxy_url),
            log_output: self.log_output,
            java_auto_download: self.java_auto_download,
        }
    }
}

/// 应用数据目录集合
#[derive(Debug, Clone)]
pub struct AppPaths {
    pub root: PathBuf,
}

impl AppPaths {
    pub fn new() -> Result<Self, String> {
        let base = if cfg!(target_os = "macos") {
            dirs::data_dir()
        } else {
            dirs::config_dir()
        }
        .ok_or_else(|| "无法定位用户数据目录".to_string())?;
        Ok(Self {
            root: base.join(APP_DIR_NAME),
        })
    }

    #[allow(dead_code)]
    pub fn with_root(root: PathBuf) -> Self {
        Self { root }
    }

    /// 运行时配置文件 config.toml
    pub fn config_file(&self) -> PathBuf {
        self.root.join(CONFIG_FILE_NAME)
    }

    /// 旧版 config.json（仅用于迁移）
    pub fn legacy_config_json_file(&self) -> PathBuf {
        self.root.join(LEGACY_CONFIG_FILE_NAME)
    }

    pub fn accounts_file(&self) -> PathBuf {
        self.root.join("accounts.json")
    }
    pub fn runtime_dir(&self) -> PathBuf {
        self.root.join("runtime")
    }
    pub fn versions_dir(&self) -> PathBuf {
        self.root.join("versions")
    }
    pub fn libraries_dir(&self) -> PathBuf {
        self.root.join("libraries")
    }
    pub fn assets_dir(&self) -> PathBuf {
        self.root.join("assets")
    }
    pub fn instances_dir(&self) -> PathBuf {
        self.root.join("instances")
    }
    pub fn logs_dir(&self) -> PathBuf {
        self.root.join("logs")
    }
    /// 原版版本 json 缓存清单
    pub fn manifest_cache(&self) -> PathBuf {
        self.versions_dir().join("manifest.json")
    }

    /// 单个版本的 json 文件
    pub fn version_json(&self, version: &str) -> PathBuf {
        self.versions_dir().join(version).join(format!("{version}.json"))
    }

    /// 单个版本的核心 jar
    pub fn version_jar(&self, version: &str) -> PathBuf {
        self.versions_dir().join(version).join(format!("{version}.jar"))
    }

    /// natives 解压目录
    pub fn natives_dir(&self, version: &str) -> PathBuf {
        self.versions_dir().join(version).join("natives")
    }

    /// 实例目录
    pub fn instance_dir(&self, id: &str) -> PathBuf {
        self.instances_dir().join(id)
    }

    pub fn ensure_all(&self) -> Result<(), String> {
        for d in [
            self.root.clone(),
            self.runtime_dir(),
            self.versions_dir(),
            self.libraries_dir(),
            self.assets_dir(),
            self.assets_dir().join("objects"),
            self.instances_dir(),
            self.logs_dir(),
        ] {
            fs::create_dir_all(&d).map_err(|e| format!("创建目录失败 {}: {e}", d.display()))?;
        }
        Ok(())
    }

    pub fn ensure_instance_dirs(&self, id: &str) -> Result<(), String> {
        for sub in ["mods", "saves", "resourcepacks", "shaderpacks", "screenshots", "logs"] {
            let d = self.instance_dir(id).join(sub);
            fs::create_dir_all(&d).map_err(|e| format!("创建实例目录失败 {}: {e}", d.display()))?;
        }
        Ok(())
    }
}

/// 原子写入文本：临时文件 + 重命名，避免写坏
pub fn write_text_atomic(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建目录失败: {e}"))?;
    }
    let tmp = path.with_extension("tmp");
    {
        let mut f = fs::File::create(&tmp).map_err(|e| format!("写入失败 {}: {e}", tmp.display()))?;
        f.write_all(text.as_bytes())
            .map_err(|e| format!("写入失败: {e}"))?;
        f.sync_all().ok();
    }
    fs::rename(&tmp, path).map_err(|e| format!("重命名失败 {}: {e}", path.display()))?;
    Ok(())
}

/// 写入 JSON（带缩进），使用临时文件 + 重命名，避免写坏
pub fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建目录失败: {e}"))?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|e| format!("序列化失败: {e}"))?;
    let tmp = path.with_extension("tmp");
    {
        let mut f = fs::File::create(&tmp).map_err(|e| format!("写入失败 {}: {e}", tmp.display()))?;
        f.write_all(text.as_bytes())
            .map_err(|e| format!("写入失败: {e}"))?;
        f.sync_all().ok();
    }
    fs::rename(&tmp, path).map_err(|e| format!("重命名失败 {}: {e}", path.display()))?;
    Ok(())
}

/// 读取配置：config.toml 优先；缺失时尝试迁移旧 config.json；都没有则生成默认配置
pub fn load_config(paths: &AppPaths) -> AppConfig {
    let toml_path = paths.config_file();
    if toml_path.exists() {
        match fs::read_to_string(&toml_path) {
            Ok(text) => match toml::from_str::<TomlConfig>(&text) {
                Ok(t) => {
                    let mut cfg = t.to_app();
                    cfg.normalize();
                    return cfg;
                }
                Err(_) => {
                    backup_corrupted(&toml_path, "corrupted");
                    let mut cfg = AppConfig::default();
                    cfg.normalize();
                    let _ = save_config(paths, &cfg);
                    return cfg;
                }
            },
            Err(_) => { /* 读取失败时继续走迁移/默认分支 */ }
        }
    }

    if let Some(mut cfg) = migrate_legacy_json(paths) {
        cfg.normalize();
        // 迁移结果立即落盘为 TOML；写失败时仍返回内存中的迁移结果，不丢用户数据
        let _ = save_config(paths, &cfg);
        return cfg;
    }

    // 新用户：若仓库根/可执行文件旁存在本地 config.toml（由 config.example.toml 复制而来），
    // 首次启动自动导入数据目录，避免开发者每次都去设置页手填
    if let Some(mut cfg) = import_seed_toml(paths) {
        cfg.normalize();
        let _ = save_config(paths, &cfg);
        return cfg;
    }

    let mut cfg = AppConfig::default();
    cfg.normalize();
    let _ = save_config(paths, &cfg);
    cfg
}

/// 旧版 config.json 之外，允许从「仓库根 / 可执行文件同目录」的 config.toml 首次导入。
/// 该文件由 `config.example.toml` 复制而来，通常已被 .gitignore 排除。
fn import_seed_toml(_paths: &AppPaths) -> Option<AppConfig> {
    for candidate in seed_toml_candidates() {
        if !candidate.exists() {
            continue;
        }
        let Ok(text) = fs::read_to_string(&candidate) else {
            continue;
        };
        if let Ok(t) = toml::from_str::<TomlConfig>(&text) {
            return Some(t.to_app());
        }
    }
    None
}

/// 候选 seed 配置路径（测试环境下禁用，保证单测隔离）
#[cfg(not(test))]
fn seed_toml_candidates() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let mut push = |p: PathBuf, out: &mut Vec<PathBuf>| {
        if !out.contains(&p) {
            out.push(p);
        }
    };
    if let Ok(cwd) = std::env::current_dir() {
        push(cwd.join(CONFIG_FILE_NAME), &mut out);
        // 开发时 cwd 可能是仓库根或 src-tauri，向上两级都尝试
        if let Some(parent) = cwd.parent() {
            push(parent.join(CONFIG_FILE_NAME), &mut out);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        // 打包后：<dir>/StarCore.app/Contents/MacOS/starcore → 同时检查 Contents 与 .app 同级
        let mut dir = exe.parent().map(|p| p.to_path_buf());
        for _ in 0..3 {
            match dir {
                Some(d) => {
                    push(d.join(CONFIG_FILE_NAME), &mut out);
                    dir = d.parent().map(|p| p.to_path_buf());
                }
                None => break,
            }
        }
    }
    out
}

#[cfg(test)]
fn seed_toml_candidates() -> Vec<PathBuf> {
    Vec::new()
}

/// 把旧版 config.json 迁移为 TOML 配置；成功后旧文件改名保留（可追溯、不丢数据）
fn migrate_legacy_json(paths: &AppPaths) -> Option<AppConfig> {
    let legacy = paths.legacy_config_json_file();
    if !legacy.exists() {
        return None;
    }
    let text = fs::read_to_string(&legacy).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let mut cfg = AppConfig::default();

    let get_str = |key: &str| -> Option<String> {
        value
            .get(key)
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
    };
    let get_u32 = |key: &str| -> Option<u32> {
        value
            .get(key)
            .and_then(|v| v.as_u64())
            .map(|n| n as u32)
    };
    let get_bool = |key: &str| -> Option<bool> { value.get(key).and_then(|v| v.as_bool()) };

    if let Some(v) = get_str("javaPath") {
        cfg.java_path = if v.is_empty() { None } else { Some(v) };
    }
    if let Some(v) = get_str("downloadSource") {
        cfg.download_source = v;
    }
    if let Some(v) = get_u32("defaultMinMemoryMb") {
        cfg.default_min_memory_mb = v;
    }
    if let Some(v) = get_u32("defaultMaxMemoryMb") {
        cfg.default_max_memory_mb = v;
    }
    if let Some(v) = get_u32("windowWidth") {
        cfg.window_width = v;
    }
    if let Some(v) = get_u32("windowHeight") {
        cfg.window_height = v;
    }
    // 旧字段 azureClientId → 新结构 [auth.microsoft] ms_client_id
    if let Some(v) = get_str("azureClientId").or_else(|| get_str("msClientId")) {
        cfg.ms_client_id = if v.is_empty() { None } else { Some(v) };
    }
    if let Some(v) = get_str("curseforgeApiKey") {
        cfg.curseforge_api_key = if v.is_empty() { None } else { Some(v) };
    }
    if let Some(v) = get_bool("versionIsolation") {
        cfg.version_isolation = v;
    }
    if let Some(v) = get_str("networkProxy") {
        cfg.network_proxy = v;
    }
    if let Some(v) = get_str("networkProxyUrl") {
        cfg.network_proxy_url = if v.is_empty() { None } else { Some(v) };
    }
    if let Some(v) = get_bool("logOutput") {
        cfg.log_output = v;
    }
    if let Some(v) = get_bool("javaAutoDownload") {
        cfg.java_auto_download = v;
    }

    // 迁移完成：旧文件改名保留，便于用户追溯，不删除任何数据
    let stamp = chrono::Local::now().format("%Y%m%d%H%M%S").to_string();
    let bak = paths.root.join(format!("config.json.migrated-{stamp}"));
    let _ = fs::rename(&legacy, bak);

    Some(cfg)
}

pub fn save_config(paths: &AppPaths, cfg: &AppConfig) -> Result<AppConfig, String> {
    let mut cfg = cfg.clone();
    cfg.normalize();
    let toml_cfg = TomlConfig::from_app(&cfg);
    let body = toml::to_string_pretty(&toml_cfg).map_err(|e| format!("序列化配置失败: {e}"))?;
    let text = format!("{CONFIG_HEADER}\n{body}");
    write_text_atomic(&paths.config_file(), &text)?;
    Ok(cfg)
}

fn backup_corrupted(path: &Path, tag: &str) {
    let stamp = chrono::Local::now().format("%Y%m%d%H%M%S").to_string();
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_string())
        .unwrap_or_default();
    let bak = path.with_file_name(format!(
        "{tag}-{stamp}.{}",
        if ext.is_empty() { "toml" } else { &ext }
    ));
    let _ = fs::rename(path, bak);
}

/// 当前生效的代理地址（设置页「网络代理」）
pub fn active_proxy_url() -> Option<String> {
    let paths = match AppPaths::new() {
        Ok(p) => p,
        Err(_) => return None,
    };
    let cfg = load_config(&paths);
    match cfg.network_proxy.as_str() {
        PROXY_CUSTOM => cfg.network_proxy_url.clone(),
        PROXY_SYSTEM => ["HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"]
            .iter()
            .find_map(|k| std::env::var(k).ok())
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty()),
        _ => None,
    }
}

/// 全局 HTTP 客户端（带超时 + 代理）
pub fn http_client() -> Result<reqwest::Client, String> {
    let builder = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        // 规格要求「连接 10s / 读取 30s」；reqwest 的 timeout 为整体请求上限，
        // 若设为 30s 会让 JDK（约 200MB）等大文件必然中断，故放宽为 10 分钟兜底，
        // 读取阶段卡顿由 fetcher 的重试与断点续传兜住。
        .timeout(std::time::Duration::from_secs(600))
        .user_agent("StarCore-Launcher/1.0.0");

    let builder = match active_proxy_url() {
        Some(url) => {
            let proxy = reqwest::Proxy::all(&url).map_err(|e| format!("代理地址无效（{url}）: {e}"))?;
            builder.proxy(proxy)
        }
        None => builder,
    };

    builder.build().map_err(|e| format!("初始化 HTTP 客户端失败: {e}"))
}

#[cfg(test)]
mod proxy_tests {
    /// 设置页「网络代理」支持 http/https/socks5：reqwest 必须启用 socks 特性，
    /// 否则 Proxy::all 对 socks5:// 直接返回错误，运行时表现为代理无法保存生效。
    #[test]
    fn supports_socks5_proxy() {
        let proxy = reqwest::Proxy::all("socks5://127.0.0.1:1080").expect("socks5 代理地址应被接受");
        reqwest::Client::builder()
            .proxy(proxy)
            .build()
            .expect("带 socks5 代理的 HTTP 客户端应可构建");
    }

    #[test]
    fn supports_http_proxy() {
        let proxy = reqwest::Proxy::all("http://127.0.0.1:7890").expect("http 代理地址应被接受");
        assert!(reqwest::Client::builder().proxy(proxy).build().is_ok());
    }
}

#[cfg(test)]
mod config_tests {
    use super::*;

    fn temp_paths(tag: &str) -> AppPaths {
        let dir = std::env::temp_dir().join(format!("starcore-cfg-{tag}-{}", uuid::Uuid::new_v4()));
        AppPaths::with_root(dir)
    }

    /// 首次启动应生成 config.toml，且模板结构与 [auth.microsoft] ms_client_id 一致
    #[test]
    fn creates_toml_with_microsoft_section() {
        let paths = temp_paths("default");
        let cfg = load_config(&paths);
        assert_eq!(cfg.download_source, SOURCE_OFFICIAL);
        let text = fs::read_to_string(paths.config_file()).expect("config.toml 应被创建");
        assert!(text.contains("[auth.microsoft]"), "缺少 [auth.microsoft] 段");
        assert!(text.contains("ms_client_id"), "缺少 ms_client_id 字段");
        assert!(!text.contains("azureClientId"), "不应再出现旧字段名");
        assert!(cfg.ms_client_id.is_none(), "默认配置不应带任何 Client ID");
        let _ = fs::remove_dir_all(&paths.root);
    }

    /// 旧 config.json 应被完整迁移到 config.toml，且旧文件改名保留
    #[test]
    fn migrates_legacy_json_without_data_loss() {
        let paths = temp_paths("migrate");
        fs::create_dir_all(&paths.root).unwrap();
        fs::write(
            paths.legacy_config_json_file(),
            r#"{"javaPath":"/opt/jdk/bin/java","downloadSource":"bmclapi","defaultMinMemoryMb":1024,
                "defaultMaxMemoryMb":8192,"windowWidth":1280,"windowHeight":720,
                "azureClientId":"legacy-client-id","curseforgeApiKey":"cf-key",
                "versionIsolation":false,"networkProxy":"none","logOutput":false,
                "javaAutoDownload":false}"#,
        )
        .unwrap();

        let cfg = load_config(&paths);
        assert_eq!(cfg.download_source, SOURCE_BMCLAPI);
        assert_eq!(cfg.default_min_memory_mb, 1024);
        assert_eq!(cfg.default_max_memory_mb, 8192);
        assert_eq!(cfg.window_width, 1280);
        assert_eq!(cfg.window_height, 720);
        assert_eq!(cfg.ms_client_id.as_deref(), Some("legacy-client-id"));
        assert_eq!(cfg.curseforge_api_key.as_deref(), Some("cf-key"));
        assert!(!cfg.version_isolation);
        assert!(!cfg.log_output);
        assert!(!cfg.java_auto_download);
        assert_eq!(cfg.java_path.as_deref(), Some("/opt/jdk/bin/java"));

        // config.toml 已生成，旧 JSON 改名保留而非删除
        let toml_text = fs::read_to_string(paths.config_file()).unwrap();
        assert!(toml_text.contains("legacy-client-id"));
        assert!(!paths.legacy_config_json_file().exists());
        let leftovers: Vec<String> = fs::read_dir(&paths.root)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().to_string()))
            .collect();
        assert!(
            leftovers.iter().any(|n| n.starts_with("config.json.migrated-")),
            "旧配置应改名保留：{leftovers:?}"
        );
        let _ = fs::remove_dir_all(&paths.root);
    }

    /// 保存后重新读取应保持一致（含微软 Client ID 与自定义代理）
    #[test]
    fn roundtrip_save_and_load() {
        let paths = temp_paths("roundtrip");
        let mut cfg = AppConfig::default();
        cfg.ms_client_id = Some("11111111-2222-3333-4444-555555555555".to_string());
        cfg.curseforge_api_key = Some("cf-abc".to_string());
        cfg.network_proxy = PROXY_CUSTOM.to_string();
        cfg.network_proxy_url = Some("socks5://127.0.0.1:1080".to_string());
        cfg.default_max_memory_mb = 6144;
        save_config(&paths, &cfg).unwrap();

        let loaded = load_config(&paths);
        assert_eq!(loaded.ms_client_id.as_deref(), Some("11111111-2222-3333-4444-555555555555"));
        assert_eq!(loaded.curseforge_api_key.as_deref(), Some("cf-abc"));
        assert_eq!(loaded.network_proxy, PROXY_CUSTOM);
        assert_eq!(loaded.network_proxy_url.as_deref(), Some("socks5://127.0.0.1:1080"));
        assert_eq!(loaded.default_max_memory_mb, 6144);
        let _ = fs::remove_dir_all(&paths.root);
    }

    /// 空字符串的 Client ID 归一化为「未配置」
    #[test]
    fn blank_client_id_means_not_configured() {
        let mut cfg = AppConfig::default();
        cfg.ms_client_id = Some("   ".to_string());
        cfg.normalize();
        assert!(cfg.ms_client_id.is_none());
        let toml_cfg = TomlConfig::from_app(&cfg);
        assert!(!toml_cfg.auth.has_microsoft_client_id());
    }

    /// 损坏的 config.toml 应被备份并回退默认配置，不阻塞启动
    #[test]
    fn corrupted_toml_falls_back_to_default() {
        let paths = temp_paths("corrupt");
        fs::create_dir_all(&paths.root).unwrap();
        fs::write(paths.config_file(), "this is not toml =\n").unwrap();
        let cfg = load_config(&paths);
        assert_eq!(cfg.download_source, SOURCE_OFFICIAL);
        let names: Vec<String> = fs::read_dir(&paths.root)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().to_string()))
            .collect();
        assert!(
            names.iter().any(|n| n.starts_with("corrupted-")),
            "损坏文件应被备份：{names:?}"
        );
        let _ = fs::remove_dir_all(&paths.root);
    }
}
