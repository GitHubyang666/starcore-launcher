//! 下载源与全部对外 API 地址常量（业务 URL 统一在此维护）

use crate::config::{SOURCE_BMCLAPI, SOURCE_OFFICIAL};

// ---------- 对外服务地址 ----------
pub const OFFICIAL_PISTON_META: &str = "https://piston-meta.mojang.com";
pub const OFFICIAL_PISTON_DATA: &str = "https://piston-data.mojang.com";
pub const OFFICIAL_RESOURCES: &str = "https://resources.download.minecraft.net";
pub const OFFICIAL_LIBRARIES: &str = "https://libraries.minecraft.net";

pub const BMCLAPI_BASE: &str = "https://bmclapi2.bangbang93.com";
pub const BMCLAPI_ASSETS: &str = "https://bmclapi2.bangbang93.com/assets";
pub const BMCLAPI_MAVEN: &str = "https://bmclapi2.bangbang93.com/maven";

/// 版本总清单路径
pub const VERSION_MANIFEST_PATH: &str = "/mc/game/version_manifest_v2.json";

/// Adoptium Temurin
pub const ADOPTIUM_LATEST_API: &str = "https://api.adoptium.net/v3/assets/latest";

/// Fabric Meta
pub const FABRIC_META: &str = "https://meta.fabricmc.net/v2";

/// Modrinth
pub const MODRINTH_API: &str = "https://api.modrinth.com/v2";

/// CurseForge
pub const CURSEFORGE_API: &str = "https://api.curseforge.com/v1";
pub const CURSEFORGE_MINECRAFT_GAME_ID: u32 = 432;

/// 微软登录（二期）
pub const MS_DEVICECODE_URL: &str =
    "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
pub const MS_TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
pub const XBOX_AUTH_URL: &str = "https://user.auth.xboxlive.com/user/authenticate";
pub const XSTS_AUTH_URL: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
pub const MC_LOGIN_XBOX_URL: &str =
    "https://api.minecraftservices.com/authentication/login_with_xbox";
pub const MC_PROFILE_URL: &str = "https://api.minecraftservices.com/minecraft/profile";

/// 官方版本清单地址
pub fn manifest_url(source: &str) -> String {
    if source == SOURCE_BMCLAPI {
        format!("{BMCLAPI_BASE}{VERSION_MANIFEST_PATH}")
    } else {
        format!("{OFFICIAL_PISTON_META}{VERSION_MANIFEST_PATH}")
    }
}

/// 按下载源重写 URL（官方 → BMCLAPI 前缀替换）
pub fn rewrite(url: &str, source: &str) -> String {
    if source != SOURCE_BMCLAPI {
        return url.to_string();
    }
    let table: [(&str, &str); 4] = [
        (OFFICIAL_PISTON_META, BMCLAPI_BASE),
        (OFFICIAL_PISTON_DATA, BMCLAPI_BASE),
        (OFFICIAL_RESOURCES, BMCLAPI_ASSETS),
        (OFFICIAL_LIBRARIES, BMCLAPI_MAVEN),
    ];
    for (from, to) in table {
        if let Some(rest) = url.strip_prefix(from) {
            return format!("{to}{rest}");
        }
    }
    url.to_string()
}

/// 规范化下载源取值
pub fn normalize_source(source: &str) -> &str {
    if source == SOURCE_BMCLAPI {
        SOURCE_BMCLAPI
    } else {
        SOURCE_OFFICIAL
    }
}

/// 资源对象落盘路径（assets/objects/ab/<hash>）
pub fn asset_object_relative(hash: &str) -> String {
    let prefix = hash.get(0..2).unwrap_or("00");
    format!("objects/{prefix}/{hash}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrite_switches_mirror_prefix() {
        let meta = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
        assert!(rewrite(meta, "official").contains("piston-meta.mojang.com"));
        assert!(rewrite(meta, "bmclapi").contains("bmclapi2.bangbang93.com"));

        let asset = "https://resources.download.minecraft.net/ab/abcdef";
        assert!(rewrite(asset, "bmclapi").contains("bmclapi2.bangbang93.com/assets"));
    }
}
