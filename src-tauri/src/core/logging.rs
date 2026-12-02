//! 启动器自身日志（写入 `<数据目录>/logs/launcher.log`）
//!
//! 仅记录启动器后端的关键事件，与游戏进程日志（推送到前端日志面板）分开存放。
//! 写入前统一做敏感信息脱敏，避免 accessToken / refreshToken 落盘。

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

static LOG_FILE: OnceLock<Option<PathBuf>> = OnceLock::new();

fn log_file() -> Option<&'static PathBuf> {
    LOG_FILE
        .get_or_init(|| {
            let paths = crate::config::AppPaths::new().ok()?;
            let dir = paths.logs_dir();
            std::fs::create_dir_all(&dir).ok()?;
            Some(dir.join("launcher.log"))
        })
        .as_ref()
}

/// 需要脱敏的键名
const SECRET_KEYS: [&str; 6] = [
    "accessToken",
    "access_token",
    "refreshToken",
    "refresh_token",
    "authorization",
    "x-api-key",
];

/// 对日志文本中的凭据做掩码（保留键名，值替换为 ***）
pub fn redact(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    loop {
        // 找到最靠前的敏感键
        let mut earliest: Option<(usize, usize)> = None;
        for key in SECRET_KEYS {
            if let Some(p) = rest.find(key) {
                if earliest.map_or(true, |(ep, _)| p < ep) {
                    earliest = Some((p, key.len()));
                }
            }
        }
        let Some((pos, key_len)) = earliest else {
            result.push_str(rest);
            break;
        };
        result.push_str(&rest[..pos + key_len]);
        let tail = &rest[pos + key_len..];
        // 保留键与值之间的分隔符（引号、冒号、等号、空格）
        let sep_len = tail
            .find(|c: char| !matches!(c, '"' | ':' | '=' | ' ' | '\''))
            .unwrap_or(tail.len());
        result.push_str(&tail[..sep_len]);
        let value_part = &tail[sep_len..];
        let value_len = value_part
            .find(|c: char| matches!(c, '"' | ',' | ' ' | ';' | '}' | '&' | '\n' | '\r'))
            .unwrap_or(value_part.len());
        if value_len > 6 {
            result.push_str("***");
        } else {
            result.push_str(&value_part[..value_len]);
        }
        rest = &value_part[value_len..];
        if rest.is_empty() {
            break;
        }
    }
    result
}

/// 设置页「日志输出」开关：关闭后不再向磁盘追加启动器日志
fn file_output_enabled() -> bool {
    match crate::config::AppPaths::new() {
        Ok(paths) => crate::config::load_config(&paths).log_output,
        Err(_) => true,
    }
}

/// 追加一行启动器日志（带时间戳、自动脱敏）
pub fn log_line(message: &str) {
    if !file_output_enabled() {
        return;
    }
    let stamped = format!(
        "[{}] {}",
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
        redact(message)
    );
    if let Some(path) = log_file() {
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(file, "{stamped}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::redact;

    #[test]
    fn redacts_tokens() {
        let masked = redact("accessToken=abcdef1234567890 user=Steve");
        assert!(masked.contains("accessToken=***"));
        assert!(masked.contains("user=Steve"));
        assert!(!masked.contains("abcdef1234567890"));
    }

    #[test]
    fn redacts_json_style() {
        let masked = redact(r#"{"accessToken":"deadbeefdeadbeef"}"#);
        assert!(!masked.contains("deadbeefdeadbeef"));
    }

    #[test]
    fn keeps_plain_text() {
        assert_eq!(redact("Fabric 加载器 0.16.9 已安装"), "Fabric 加载器 0.16.9 已安装");
    }
}
