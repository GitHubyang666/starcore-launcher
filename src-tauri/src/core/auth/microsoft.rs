//! 微软正版登录：设备码 OAuth → Xbox Live → XSTS → Minecraft 令牌 → profile
//!
//! 严格按规格的 8 步链路实现：
//! 1. `POST /consumers/oauth2/v2.0/devicecode`（client_id + scope `XboxLive.signin offline_access`）
//! 2. 返回 verification_uri / user_code / expires_in 交由前端展示
//! 3. 按 interval 轮询 `POST /consumers/oauth2/v2.0/token`
//! 4. 获得微软 access_token
//! 5. `POST https://user.auth.xboxlive.com/user/authenticate`
//! 6. `POST https://xsts.auth.xboxlive.com/xsts/authorize`（rp 固定 `rp://api.minecraftservices.com/`）
//! 7. `POST https://api.minecraftservices.com/authentication/login_with_xbox`
//! 8. `GET https://api.minecraftservices.com/minecraft/profile` 得到玩家名 / UUID
//!
//! Client ID 一律从 `config.toml` 的 `[auth.microsoft] ms_client_id` 读取，源码中不存在任何硬编码。

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::config::AppConfig;
use crate::core::downloader::mirror;

pub const SCOPE: &str = "XboxLive.signin offline_access";

/// 未配置微软 OAuth Client ID（设置页置灰提示同一文案）
pub const MSG_NOT_CONFIGURED: &str = "未配置微软登录客户端";
/// Client ID 未通过微软 Minecraft 服务审批 / 应用注册无效（AADSTS700016 等）
pub const MSG_INVALID_CLIENT: &str =
    "当前ClientID未通过微软Minecraft服务审批，无法使用微软登录，仅离线账号可用";
/// 账号没有 Minecraft Java 版所有权
pub const MSG_NO_MINECRAFT: &str = "该微软账号没有购买Minecraft Java版";
/// 网络超时 / 不可达
pub const MSG_NETWORK: &str = "网络无法访问微软Xbox接口，请检查网络";
/// 微软授权已过期，需要重新登录
pub const MSG_RELOGIN: &str = "微软登录已过期，请重新登录";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceCodeInfo {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
    pub message: String,
}

#[derive(Debug, Deserialize)]
struct RawDeviceCode {
    device_code: String,
    user_code: String,
    verification_uri: String,
    expires_in: u64,
    #[serde(default = "default_interval")]
    interval: u64,
    #[serde(default)]
    message: String,
}

fn default_interval() -> u64 {
    5
}

#[derive(Debug, Deserialize)]
pub struct MsTokenResponse {
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    #[serde(default)]
    pub expires_in: u64,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub error_description: Option<String>,
}

/// 微软账号资料
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MicrosoftProfile {
    pub username: String,
    pub uuid: String,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
}

/// 是否已在 config.toml 中填写 [auth.microsoft] ms_client_id
pub fn is_configured(config: &AppConfig) -> bool {
    config
        .ms_client_id
        .as_ref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false)
}

fn client_id(config: &AppConfig) -> Result<String, String> {
    config
        .ms_client_id
        .as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| MSG_NOT_CONFIGURED.to_string())
}

/// 网络层错误统一映射：超时 / 连接失败 / 请求不可达 → 网络中文提示
///
/// 对外文案严格等于规格要求的「网络无法访问微软Xbox接口，请检查网络」，
/// 具体失败阶段写入日志，避免污染用户可见提示。
fn net_error(stage: &str, e: &reqwest::Error) -> String {
    if e.is_timeout() || e.is_connect() || e.is_request() {
        crate::core::logging::log_line(&format!("[microsoft] {stage} 网络失败：{e}"));
        MSG_NETWORK.to_string()
    } else {
        format!("{stage}失败：{e}")
    }
}

/// 判断响应体是否为「应用注册 / 客户端 ID 非法」
fn looks_like_invalid_client(text: &str) -> bool {
    let lowered = text.to_ascii_lowercase();
    [
        "aadsts700016",
        "aadsts7000215",
        "aadsts7000218",
        "aadsts500011",
        "invalid_client",
        "unauthorized_client",
        "invalid app registration",
        "application not found",
        "was not found in the directory",
    ]
    .iter()
    .any(|k| lowered.contains(k))
}

/// OAuth 错误码 / 描述 → 中文提示
pub fn map_oauth_error(code: Option<&str>, desc: Option<&str>) -> String {
    let code_l = code.unwrap_or_default().to_ascii_lowercase();
    let desc_l = desc.unwrap_or_default().to_ascii_lowercase();
    if code_l == "invalid_client"
        || code_l == "unauthorized_client"
        || looks_like_invalid_client(&desc_l)
    {
        return MSG_INVALID_CLIENT.to_string();
    }
    if code_l == "invalid_grant" {
        return MSG_RELOGIN.to_string();
    }
    if code_l == "authorization_pending" {
        return "等待授权…".to_string();
    }
    if code_l == "slow_down" {
        return "等待授权…（已自动放慢轮询）".to_string();
    }
    if code_l == "expired_token" || code_l == "code_expired" {
        return "设备码已过期，请重新发起微软登录".to_string();
    }
    if code_l == "authorization_declined" {
        return "已取消微软账号授权".to_string();
    }
    if code_l == "bad_verification_code" {
        return "设备码无效，请重新发起微软登录".to_string();
    }
    if let Some(d) = desc {
        if !d.trim().is_empty() {
            return format!("微软登录失败：{}", d.trim());
        }
    }
    match code {
        Some(c) if !c.trim().is_empty() => format!("微软登录失败：{c}"),
        _ => "微软登录失败，请稍后重试".to_string(),
    }
}

/// 申请设备码（步骤 1-2）
pub async fn start_device_code(config: &AppConfig) -> Result<DeviceCodeInfo, String> {
    let client_id = client_id(config)?;
    let client = crate::config::http_client()?;
    let resp = client
        .post(mirror::MS_DEVICECODE_URL)
        .form(&[("client_id", client_id.as_str()), ("scope", SCOPE)])
        .send()
        .await
        .map_err(|e| net_error("请求设备码", &e))?;

    if !resp.status().is_success() {
        let body = resp.text().await.unwrap_or_default();
        if looks_like_invalid_client(&body) {
            return Err(MSG_INVALID_CLIENT.to_string());
        }
        // 微软设备码接口错误体通常为 JSON：{"error":"...","error_description":"..."}
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body) {
            let code = v["error"].as_str();
            let desc = v["error_description"].as_str();
            if code.is_some() || desc.is_some() {
                return Err(map_oauth_error(code, desc));
            }
        }
        return Err(format!("获取设备码失败：{}", body.trim()));
    }

    let raw: RawDeviceCode = resp
        .json()
        .await
        .map_err(|e| format!("解析设备码失败：{e}"))?;
    Ok(DeviceCodeInfo {
        device_code: raw.device_code,
        user_code: raw.user_code,
        verification_uri: raw.verification_uri,
        expires_in: raw.expires_in,
        interval: raw.interval.max(1),
        message: raw.message,
    })
}

/// 轮询一次 token（步骤 3-4，前端按 interval 反复调用直到拿到 access_token）
pub async fn poll_token(config: &AppConfig, device_code: &str) -> Result<MsTokenResponse, String> {
    let client_id = client_id(config)?;
    let client = crate::config::http_client()?;
    let resp = client
        .post(mirror::MS_TOKEN_URL)
        .form(&[
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("client_id", client_id.as_str()),
            ("device_code", device_code),
        ])
        .send()
        .await
        .map_err(|e| net_error("轮询令牌", &e))?;

    let status = resp.status();
    let text = resp.text().await.map_err(|e| net_error("读取令牌响应", &e))?;
    let parsed: Option<MsTokenResponse> = serde_json::from_str(&text).ok();

    match parsed {
        Some(body) => {
            // 微软在 client_id 非法时也会走 400/401 JSON 分支
            if let Some(err) = body.error.as_deref() {
                if err == "invalid_client" || err == "unauthorized_client" {
                    return Err(MSG_INVALID_CLIENT.to_string());
                }
            }
            if status.is_success() {
                return Ok(body);
            }
            Ok(body)
        }
        None => {
            if looks_like_invalid_client(&text) {
                return Err(MSG_INVALID_CLIENT.to_string());
            }
            Err(format!("令牌接口返回异常：HTTP {status}"))
        }
    }
}

async fn xbox_authenticate(client: &reqwest::Client, ms_access_token: &str) -> Result<(String, String), String> {
    let body = json!({
        "Properties": {"AuthMethod": "RPS", "SiteName": "user.auth.xboxlive.com", "RpsTicket": format!("d={ms_access_token}")},
        "RelyingParty": "http://auth.xboxlive.com",
        "TokenType": "JWT"
    });
    let resp = client
        .post(mirror::XBOX_AUTH_URL)
        .json(&body)
        .send()
        .await
        .map_err(|e| net_error("Xbox Live 认证", &e))?;
    let status = resp.status();
    let text = resp.text().await.map_err(|e| net_error("读取 Xbox 认证响应", &e))?;
    if !status.is_success() {
        return Err(format!("Xbox Live 认证失败：HTTP {status}"));
    }
    let v: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("解析 Xbox 认证结果失败：{e}"))?;
    let token = v["Token"].as_str().unwrap_or_default().to_string();
    let uhs = v["DisplayClaims"]["xui"][0]["uhs"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    if token.is_empty() {
        return Err("Xbox Live 认证未返回令牌".to_string());
    }
    Ok((token, uhs))
}

async fn xsts_authorize(client: &reqwest::Client, xbox_token: &str) -> Result<(String, String), String> {
    let body = json!({
        "Properties": {"SandboxId": "RETAIL", "UserTokens": [xbox_token]},
        "RelyingParty": "rp://api.minecraftservices.com/",
        "TokenType": "JWT"
    });
    let resp = client
        .post(mirror::XSTS_AUTH_URL)
        .json(&body)
        .send()
        .await
        .map_err(|e| net_error("XSTS 授权", &e))?;
    let status = resp.status();
    let text = resp.text().await.map_err(|e| net_error("读取 XSTS 响应", &e))?;
    if !status.is_success() {
        // XSTS 在账号无 Xbox 档案时返回 XErr=2148916233，此处统一按「未拥有」处理
        if text.contains("2148916233") {
            crate::core::logging::log_line("[microsoft] XSTS 返回 XErr=2148916233：该账号尚未创建 Xbox 档案");
            return Err(MSG_NO_MINECRAFT.to_string());
        }
        if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
            return Err(MSG_NO_MINECRAFT.to_string());
        }
        return Err(format!("XSTS 授权失败：HTTP {status}"));
    }
    let v: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("解析 XSTS 结果失败：{e}"))?;
    let token = v["Token"].as_str().unwrap_or_default().to_string();
    let uhs = v["DisplayClaims"]["xui"][0]["uhs"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    if token.is_empty() {
        return Err("XSTS 授权未返回令牌".to_string());
    }
    Ok((token, uhs))
}

async fn login_with_xbox(client: &reqwest::Client, uhs: &str, xsts_token: &str) -> Result<String, String> {
    let body = json!({"identityToken": format!("XBL3.0 x={uhs};{xsts_token}")});
    let resp = client
        .post(mirror::MC_LOGIN_XBOX_URL)
        .json(&body)
        .send()
        .await
        .map_err(|e| net_error("Minecraft 登录", &e))?;
    let status = resp.status();
    let text = resp.text().await.map_err(|e| net_error("读取 Minecraft 登录响应", &e))?;
    if !status.is_success() {
        // 没有 Java 版所有权时该接口返回 401/403
        if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
            return Err(MSG_NO_MINECRAFT.to_string());
        }
        return Err(format!("Minecraft 登录失败：HTTP {status}"));
    }
    let v: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("解析 Minecraft 令牌失败：{e}"))?;
    let token = v["access_token"].as_str().unwrap_or_default().to_string();
    if token.is_empty() {
        return Err(MSG_NO_MINECRAFT.to_string());
    }
    Ok(token)
}

async fn fetch_profile(client: &reqwest::Client, mc_token: &str) -> Result<(String, String), String> {
    let resp = client
        .get(mirror::MC_PROFILE_URL)
        .bearer_auth(mc_token)
        .send()
        .await
        .map_err(|e| net_error("获取玩家资料", &e))?;
    let status = resp.status();
    let text = resp.text().await.map_err(|e| net_error("读取玩家资料响应", &e))?;
    if !status.is_success() {
        if status == reqwest::StatusCode::NOT_FOUND
            || status == reqwest::StatusCode::UNAUTHORIZED
            || status == reqwest::StatusCode::FORBIDDEN
        {
            return Err(MSG_NO_MINECRAFT.to_string());
        }
        return Err(format!("获取玩家资料失败：HTTP {status}"));
    }
    let v: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("解析玩家资料失败：{e}"))?;
    let name = v["name"].as_str().unwrap_or_default().to_string();
    let id = v["id"].as_str().unwrap_or_default().to_string();
    if name.is_empty() || id.is_empty() {
        return Err("玩家资料不完整".to_string());
    }
    Ok((name, id))
}

/// 刷新令牌（access_token 过期后由 refresh_token 静默续期）
pub async fn refresh(config: &AppConfig, refresh_token: &str) -> Result<MsTokenResponse, String> {
    let client_id = client_id(config)?;
    let client = crate::config::http_client()?;
    let resp = client
        .post(mirror::MS_TOKEN_URL)
        .form(&[
            ("grant_type", "refresh_token"),
            ("client_id", client_id.as_str()),
            ("refresh_token", refresh_token),
            ("scope", SCOPE),
        ])
        .send()
        .await
        .map_err(|e| net_error("刷新令牌", &e))?;
    let status = resp.status();
    let text = resp.text().await.map_err(|e| net_error("读取刷新结果", &e))?;
    let parsed: MsTokenResponse = serde_json::from_str(&text).map_err(|e| format!("解析刷新结果失败：{e}"))?;
    if let Some(err) = parsed.error.as_deref() {
        if err == "invalid_client" || err == "unauthorized_client" {
            return Err(MSG_INVALID_CLIENT.to_string());
        }
        if err == "invalid_grant" {
            return Err(MSG_RELOGIN.to_string());
        }
        if !status.is_success() {
            return Err(map_oauth_error(Some(err), parsed.error_description.as_deref()));
        }
    }
    Ok(parsed)
}

/// 用微软 access_token 走完整条链，拿到 Minecraft 账号资料
pub async fn complete_login(
    _config: &AppConfig,
    ms_access_token: &str,
    ms_refresh_token: &str,
) -> Result<MicrosoftProfile, String> {
    let client = crate::config::http_client()?;
    let (xbox_token, _) = xbox_authenticate(&client, ms_access_token).await?;
    let (xsts_token, uhs) = xsts_authorize(&client, &xbox_token).await?;
    let mc_token = login_with_xbox(&client, &uhs, &xsts_token).await?;
    let (name, uuid) = fetch_profile(&client, &mc_token).await?;
    Ok(MicrosoftProfile {
        username: name,
        uuid,
        access_token: mc_token,
        refresh_token: ms_refresh_token.to_string(),
        expires_at: chrono::Utc::now().timestamp() + 24 * 3600,
    })
}

#[cfg(test)]
mod error_mapping_tests {
    use super::*;

    /// 三条规格要求的中文文案必须命中
    #[test]
    fn invalid_client_maps_to_spec_text() {
        let cases = [
            map_oauth_error(Some("invalid_client"), None),
            map_oauth_error(Some("unauthorized_client"), None),
            map_oauth_error(None, Some("AADSTS700016: Application with identifier was not found in the directory")),
            map_oauth_error(Some("invalid_request"), Some("AADSTS700016: invalid app registration")),
        ];
        for msg in cases {
            assert!(msg.contains("当前ClientID未通过微软Minecraft服务审批"), "实际：{msg}");
            assert!(msg.contains("仅离线账号可用"), "实际：{msg}");
        }
    }

    #[test]
    fn invalid_grant_requires_relogin() {
        assert_eq!(map_oauth_error(Some("invalid_grant"), None), MSG_RELOGIN);
    }

    #[test]
    fn pending_states_are_friendly() {
        assert!(map_oauth_error(Some("authorization_pending"), None).contains("等待授权"));
        assert!(map_oauth_error(Some("expired_token"), None).contains("过期"));
        assert!(map_oauth_error(Some("authorization_declined"), None).contains("取消"));
    }

    #[test]
    fn spec_texts_are_exact() {
        assert_eq!(MSG_NO_MINECRAFT, "该微软账号没有购买Minecraft Java版");
        assert_eq!(MSG_NETWORK, "网络无法访问微软Xbox接口，请检查网络");
        assert_eq!(MSG_INVALID_CLIENT, "当前ClientID未通过微软Minecraft服务审批，无法使用微软登录，仅离线账号可用");
    }

    #[test]
    fn scope_and_endpoints_match_spec() {
        assert_eq!(SCOPE, "XboxLive.signin offline_access");
        assert_eq!(mirror::MS_DEVICECODE_URL, "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode");
        assert_eq!(mirror::MS_TOKEN_URL, "https://login.microsoftonline.com/consumers/oauth2/v2.0/token");
        assert_eq!(mirror::XBOX_AUTH_URL, "https://user.auth.xboxlive.com/user/authenticate");
        assert_eq!(mirror::XSTS_AUTH_URL, "https://xsts.auth.xboxlive.com/xsts/authorize");
        assert_eq!(mirror::MC_LOGIN_XBOX_URL, "https://api.minecraftservices.com/authentication/login_with_xbox");
        assert_eq!(mirror::MC_PROFILE_URL, "https://api.minecraftservices.com/minecraft/profile");
    }

    /// 未配置 Client ID 时应返回统一提示，且不发起任何网络请求
    #[test]
    fn unconfigured_client_id_is_rejected() {
        let cfg = AppConfig::default();
        assert!(!is_configured(&cfg));
        let err = client_id(&cfg).unwrap_err();
        assert_eq!(err, MSG_NOT_CONFIGURED);
    }
}
