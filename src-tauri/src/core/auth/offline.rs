//! 离线账号：用户名 → 离线 UUID（Java UUID.nameUUIDFromBytes 规则）

use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};

/// 校验玩家名：2-16 位，字母数字下划线
pub fn validate_username(name: &str) -> Result<(), String> {
    let len = name.chars().count();
    if len < 2 || len > 16 {
        return Err("用户名长度需为 2-16 个字符".to_string());
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err("用户名只能包含字母、数字和下划线".to_string());
    }
    Ok(())
}

/// 生成离线 UUID：MD5("OfflinePlayer:<name>")，设置 version=3、variant=2
pub fn offline_uuid(username: &str) -> String {
    let input = format!("OfflinePlayer:{username}");
    let digest = Md5::digest(input.as_bytes());
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&digest);

    // version 3
    bytes[6] = (bytes[6] & 0x0f) | 0x30;
    // variant 2 (IETF)
    bytes[8] = (bytes[8] & 0x3f) | 0x80;

    let h = hex::encode(bytes);
    format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    )
}

/// 去掉 UUID 中的连字符（游戏启动参数使用）
pub fn uuid_plain(uuid: &str) -> String {
    uuid.replace('-', "")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: String,
    pub username: String,
    pub uuid: String,
    /// offline / microsoft
    pub account_type: String,
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub expires_at: Option<i64>,
    #[serde(default)]
    pub avatar: Option<String>,
    #[serde(default)]
    pub created_at: String,
}

impl Account {
    pub fn new_offline(username: &str) -> Result<Self, String> {
        validate_username(username)?;
        let uuid = offline_uuid(username);
        Ok(Self {
            id: uuid::Uuid::new_v4().to_string(),
            username: username.to_string(),
            uuid,
            account_type: "offline".to_string(),
            access_token: "0".to_string(),
            refresh_token: None,
            expires_at: None,
            avatar: None,
            created_at: chrono::Utc::now().to_rfc3339(),
        })
    }

    /// 启动参数使用的 userType
    pub fn user_type(&self) -> &'static str {
        if self.account_type == "microsoft" {
            "msa"
        } else {
            "legacy"
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AccountStore {
    #[serde(default)]
    pub accounts: Vec<Account>,
    #[serde(default)]
    pub current_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_uuid_matches_name_uuid_from_bytes() {
        assert_eq!(offline_uuid("Steve"), "5627dd98-e6be-3c21-b8a8-e92344183641");
        assert_eq!(&offline_uuid("Steve")[14..15], "3");
        assert!("89ab".contains(&offline_uuid("Steve")[19..20]), "variant 位必须落在 8/9/a/b");
    }

    #[test]
    fn username_validation_rules() {
        assert!(validate_username("Steve").is_ok());
        assert!(validate_username("a").is_err());
        assert!(validate_username(&"x".repeat(17)).is_err());
    }
}
