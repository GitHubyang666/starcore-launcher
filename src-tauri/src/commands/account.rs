//! 账号相关命令

use serde::Serialize;
use tauri::State;

use crate::config::{self, AppPaths};
use crate::core::auth::{self, microsoft, microsoft::MicrosoftProfile, offline, AccountStore};
use crate::AppState;

#[tauri::command]
pub fn list_accounts(state: State<'_, AppState>) -> AccountStore {
    auth::load_store(&state.paths)
}

#[tauri::command]
pub fn add_offline_account(
    state: State<'_, AppState>,
    username: String,
) -> Result<AccountStore, String> {
    offline::validate_username(&username)?;
    let mut store = auth::load_store(&state.paths);
    if store.accounts.iter().any(|a| {
        a.username.eq_ignore_ascii_case(&username) && a.account_type == "offline"
    }) {
        return Err(format!("离线账号 {username} 已存在"));
    }
    let acc = offline::Account::new_offline(&username)?;
    let id = acc.id.clone();
    store.accounts.push(acc);
    if store.current_id.is_none() {
        store.current_id = Some(id);
    }
    auth::save_store(&state.paths, &store)?;
    Ok(store)
}

#[tauri::command]
pub fn delete_account(state: State<'_, AppState>, id: String) -> Result<AccountStore, String> {
    let mut store = auth::load_store(&state.paths);
    let before = store.accounts.len();
    store.accounts.retain(|a| a.id != id);
    if store.accounts.len() == before {
        return Err("账号不存在".to_string());
    }
    if store.current_id.as_deref() == Some(id.as_str()) {
        store.current_id = store.accounts.first().map(|a| a.id.clone());
    }
    auth::save_store(&state.paths, &store)?;
    Ok(store)
}

#[tauri::command]
pub fn set_current_account(
    state: State<'_, AppState>,
    id: String,
) -> Result<AccountStore, String> {
    let mut store = auth::load_store(&state.paths);
    if !store.accounts.iter().any(|a| a.id == id) {
        return Err("账号不存在".to_string());
    }
    store.current_id = Some(id);
    auth::save_store(&state.paths, &store)?;
    Ok(store)
}

#[tauri::command]
pub fn microsoft_login_status(state: State<'_, AppState>) -> bool {
    let cfg = config::load_config(&state.paths);
    auth::microsoft::is_configured(&cfg)
}

// ---------- 微软正版登录：设备码流程 ----------

/// 设备码信息，直接交给前端展示（含用户码与校验地址）
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceCodePayload {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
    pub message: String,
}

/// 轮询结果：pending 继续等待 / success 登录完成 / error 失败
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginPollResult {
    pub status: String,
    pub message: String,
    pub account: Option<offline::Account>,
    pub store: Option<AccountStore>,
}

/// 未配置微软 OAuth Client ID 时统一文案（与设置页置灰提示一致）
fn no_client_id() -> String {
    microsoft::MSG_NOT_CONFIGURED.to_string()
}

fn upsert_microsoft_account(
    paths: &AppPaths,
    profile: MicrosoftProfile,
) -> Result<(offline::Account, AccountStore), String> {
    let mut store = auth::load_store(paths);
    let expires_at = profile.expires_at;
    let existing = store
        .accounts
        .iter_mut()
        .find(|a| a.account_type == "microsoft" && a.uuid.eq_ignore_ascii_case(&profile.uuid));
    let account = match existing {
        Some(acc) => {
            acc.username = profile.username.clone();
            acc.access_token = profile.access_token.clone();
            acc.refresh_token = Some(profile.refresh_token.clone());
            acc.expires_at = Some(expires_at);
            acc.clone()
        }
        None => {
            let acc = offline::Account {
                id: uuid::Uuid::new_v4().to_string(),
                username: profile.username.clone(),
                uuid: profile.uuid.clone(),
                account_type: "microsoft".to_string(),
                access_token: profile.access_token.clone(),
                refresh_token: Some(profile.refresh_token.clone()),
                expires_at: Some(expires_at),
                avatar: None,
                created_at: chrono::Utc::now().to_rfc3339(),
            };
            store.accounts.push(acc.clone());
            acc
        }
    };
    store.current_id = Some(account.id.clone());
    auth::save_store(paths, &store)?;
    Ok((account, store))
}

/// 发起设备码登录：返回用户码与校验地址
#[tauri::command]
pub async fn microsoft_login_start(
    state: State<'_, AppState>,
) -> Result<DeviceCodePayload, String> {
    let paths = state.paths.clone();
    let cfg = config::load_config(&paths);
    if !auth::microsoft::is_configured(&cfg) {
        return Err(no_client_id());
    }
    let info = auth::microsoft::start_device_code(&cfg).await?;
    Ok(DeviceCodePayload {
        message: info.message,
        device_code: info.device_code,
        user_code: info.user_code,
        verification_uri: info.verification_uri,
        expires_in: info.expires_in,
        interval: info.interval,
    })
}

/// 轮询一次设备码状态；成功时把账号写入本地并设为当前账号
#[tauri::command]
pub async fn microsoft_login_poll(
    state: State<'_, AppState>,
    device_code: String,
) -> Result<LoginPollResult, String> {
    let paths = state.paths.clone();
    let cfg = config::load_config(&paths);
    if !auth::microsoft::is_configured(&cfg) {
        return Err(no_client_id());
    }
    let token = auth::microsoft::poll_token(&cfg, &device_code).await?;
    if let Some(err) = token.error.clone() {
        let detail = token.error_description.clone().unwrap_or_default();
        if err == "authorization_pending" {
            return pending("等待浏览器完成授权…");
        }
        if err == "slow_down" {
            return pending("授权请求过于频繁，正在放慢轮询…");
        }
        // 统一走 microsoft 模块的中文映射：invalid_client / AADSTS700016 → 规格文案
        let msg = microsoft::map_oauth_error(Some(&err), Some(&detail));
        return Ok(LoginPollResult {
            status: "error".to_string(),
            message: msg,
            account: None,
            store: None,
        });
    }
    if token.access_token.is_empty() {
        return Ok(LoginPollResult {
            status: "error".to_string(),
            message: "微软授权未返回令牌，请重新发起登录".to_string(),
            account: None,
            store: None,
        });
    }
    let profile = match auth::microsoft::complete_login(
        &cfg,
        &token.access_token,
        &token.refresh_token,
    )
    .await
    {
        Ok(p) => p,
        Err(e) => {
            return Ok(LoginPollResult {
                status: "error".to_string(),
                message: e,
                account: None,
                store: None,
            })
        }
    };
    match upsert_microsoft_account(&paths, profile) {
        Ok((account, store)) => Ok(LoginPollResult {
            status: "success".to_string(),
            message: format!("微软账号「{}」登录成功", account.username),
            account: Some(account),
            store: Some(store),
        }),
        Err(e) => Ok(LoginPollResult {
            status: "error".to_string(),
            message: format!("保存账号失败：{e}"),
            account: None,
            store: None,
        }),
    }
}

fn pending(msg: &str) -> Result<LoginPollResult, String> {
    Ok(LoginPollResult {
        status: "pending".to_string(),
        message: msg.to_string(),
        account: None,
        store: None,
    })
}

/// 微软账号令牌静默刷新；失败时提示重新登录
#[tauri::command]
pub async fn microsoft_refresh_account(
    state: State<'_, AppState>,
    id: String,
) -> Result<AccountStore, String> {
    let paths = state.paths.clone();
    let cfg = config::load_config(&paths);
    if !auth::microsoft::is_configured(&cfg) {
        return Err(no_client_id());
    }
    let store = auth::load_store(&paths);
    let account = store
        .accounts
        .iter()
        .find(|a| a.id == id)
        .ok_or_else(|| "账号不存在".to_string())?
        .clone();
    if account.account_type != "microsoft" {
        return Err("离线账号无需刷新令牌".to_string());
    }
    let refresh = account
        .refresh_token
        .clone()
        .filter(|t| !t.is_empty())
        .ok_or_else(|| "该账号缺少刷新令牌，请重新登录".to_string())?;
    let token = auth::microsoft::refresh(&cfg, &refresh).await?;
    if token.access_token.is_empty() {
        return Err("微软令牌刷新失败，请重新登录".to_string());
    }
    let refresh_token = if token.refresh_token.is_empty() {
        refresh
    } else {
        token.refresh_token.clone()
    };
    let profile = auth::microsoft::complete_login(&cfg, &token.access_token, &refresh_token)
        .await?;
    let (_acc, store) = upsert_microsoft_account(&paths, profile)?;
    Ok(store)
}
