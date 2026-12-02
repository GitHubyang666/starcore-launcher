//! HTTP 下载器：并发、重试、断点续传、sha1 校验、进度事件

use std::fs;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use futures_util::StreamExt;
use serde::{de::DeserializeOwned, Serialize};
use sha1::{Digest, Sha1};
use tauri::{AppHandle, Emitter};
use tokio::io::AsyncWriteExt;

pub const MAX_RETRY: usize = 3;
pub const DEFAULT_CONCURRENCY: usize = 8;
pub const EVENT_PROGRESS: &str = "download-progress";

#[derive(Debug, Clone)]
pub struct DownloadTask {
    pub url: String,
    pub dest: PathBuf,
    pub sha1: Option<String>,
    pub size: Option<u64>,
    /// 展示用名称
    pub label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressPayload {
    pub category: String,
    pub done: usize,
    pub total: usize,
    pub percent: f64,
    pub current_file: String,
    pub failed: usize,
    pub finished: bool,
}

/// 计算文件 sha1（流式）
pub fn file_sha1(path: &Path) -> Result<String, String> {
    let f = fs::File::open(path).map_err(|e| format!("打开文件失败: {e}"))?;
    let mut reader = BufReader::new(f);
    let mut hasher = Sha1::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("读取失败: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// 带重试的 JSON 拉取
pub async fn fetch_json<T: DeserializeOwned>(client: &reqwest::Client, url: &str) -> Result<T, String> {
    let mut last = String::new();
    for attempt in 0..MAX_RETRY {
        match client.get(url).send().await {
            Ok(resp) => {
                if !resp.status().is_success() {
                    last = format!("HTTP {}", resp.status());
                } else {
                    match resp.json::<T>().await {
                        Ok(v) => return Ok(v),
                        Err(e) => last = format!("解析 JSON 失败: {e}"),
                    }
                }
            }
            Err(e) => last = format!("网络错误: {e}"),
        }
        if attempt + 1 < MAX_RETRY {
            tokio::time::sleep(std::time::Duration::from_millis(600 * (attempt as u64 + 1))).await;
        }
    }
    Err(format!("请求失败（{url}）：{last}"))
}

/// 带重试的纯文本拉取
pub async fn fetch_text(client: &reqwest::Client, url: &str) -> Result<String, String> {
    let mut last = String::new();
    for attempt in 0..MAX_RETRY {
        match client.get(url).send().await {
            Ok(resp) => {
                if resp.status().is_success() {
                    match resp.text().await {
                        Ok(t) => return Ok(t),
                        Err(e) => last = format!("读取响应失败: {e}"),
                    }
                } else {
                    last = format!("HTTP {}", resp.status());
                }
            }
            Err(e) => last = format!("网络错误: {e}"),
        }
        if attempt + 1 < MAX_RETRY {
            tokio::time::sleep(std::time::Duration::from_millis(600 * (attempt as u64 + 1))).await;
        }
    }
    Err(format!("请求失败（{url}）：{last}"))
}

/// 单文件下载：已存在且校验通过则跳过；支持 Range 续传
pub async fn download_once(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    sha1: Option<&str>,
    size: Option<u64>,
) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建目录失败: {e}"))?;
    }

    if dest.exists() {
        let existing_len = dest.metadata().map(|m| m.len()).unwrap_or(0);
        if let Some(expected) = sha1 {
            if file_sha1(dest).ok().as_deref() == Some(expected) {
                return Ok(());
            }
        } else if let Some(s) = size {
            if existing_len == s {
                return Ok(());
            }
        }
    }

    let existing_len = if dest.exists() {
        dest.metadata().map(|m| m.len()).unwrap_or(0)
    } else {
        0
    };

    let mut req = client.get(url);
    let can_resume = existing_len > 0 && size.map(|s| existing_len < s).unwrap_or(true);
    if can_resume {
        req = req.header(reqwest::header::RANGE, format!("bytes={existing_len}-"));
    }

    let resp = req.send().await.map_err(|e| format!("请求失败: {e}"))?;
    let status = resp.status();

    // 416：本地残留文件已达到或超过服务端文件长度（典型场景是 Fabric 库这类
    // 既无 sha1 也无 size 的文件，无法在续传前判定已完成）。删除残留后立即
    // 完整重下一次，不消耗外层重试次数。
    if status == reqwest::StatusCode::RANGE_NOT_SATISFIABLE {
        let _ = fs::remove_file(dest);
        let fresh = client
            .get(url)
            .send()
            .await
            .map_err(|e| format!("请求失败: {e}"))?;
        if !fresh.status().is_success() {
            return Err(format!("HTTP {}", fresh.status()));
        }
        return write_response(fresh, dest, sha1, false).await;
    }

    let append = status == reqwest::StatusCode::PARTIAL_CONTENT && can_resume;
    if !status.is_success() {
        return Err(format!("HTTP {}", status));
    }

    write_response(resp, dest, sha1, append).await
}

/// 把响应流写入目标文件，并在提供 sha1 时做完整性校验
async fn write_response(
    resp: reqwest::Response,
    dest: &Path,
    sha1: Option<&str>,
    append: bool,
) -> Result<(), String> {
    let mut file = if append {
        tokio::fs::OpenOptions::new()
            .append(true)
            .open(dest)
            .await
            .map_err(|e| format!("打开文件失败: {e}"))?
    } else {
        tokio::fs::File::create(dest)
            .await
            .map_err(|e| format!("创建文件失败: {e}"))?
    };

    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| format!("下载中断: {e}"))?;
        file.write_all(&chunk)
            .await
            .map_err(|e| format!("写入失败: {e}"))?;
    }
    file.flush().await.ok();
    drop(file);

    if let Some(expected) = sha1 {
        let actual = file_sha1(dest)?;
        if actual != expected {
            let _ = fs::remove_file(dest);
            return Err(format!("sha1 校验失败（期望 {expected}，实际 {actual}）"));
        }
    }
    Ok(())
}

/// 带重试的单任务下载
pub async fn download_with_retry(client: &reqwest::Client, task: &DownloadTask) -> Result<(), String> {
    let mut last = String::new();
    for attempt in 0..MAX_RETRY {
        match download_once(
            client,
            &task.url,
            &task.dest,
            task.sha1.as_deref(),
            task.size,
        )
        .await
        {
            Ok(()) => return Ok(()),
            Err(e) => {
                last = e;
                if attempt + 1 < MAX_RETRY {
                    tokio::time::sleep(std::time::Duration::from_millis(500 * (attempt as u64 + 1)))
                        .await;
                }
            }
        }
    }
    Err(format!("{} 下载失败：{}", task.label, last))
}

/// 批量下载（默认 8 并发），完成后返回（成功数, 失败信息列表）
pub async fn download_all(
    app: Option<AppHandle>,
    tasks: Vec<DownloadTask>,
    category: &str,
    concurrency: usize,
) -> (usize, Vec<String>) {
    let total = tasks.len();
    if total == 0 {
        if let Some(app) = &app {
            let _ = app.emit(
                EVENT_PROGRESS,
                ProgressPayload {
                    category: category.to_string(),
                    done: 0,
                    total: 0,
                    percent: 100.0,
                    current_file: String::new(),
                    failed: 0,
                    finished: true,
                },
            );
        }
        return (0, Vec::new());
    }

    let client = match crate::config::http_client() {
        Ok(c) => c,
        Err(e) => return (0, vec![e]),
    };

    let done = Arc::new(AtomicUsize::new(0));
    let failed = Arc::new(AtomicUsize::new(0));
    let category_owned = category.to_string();

    let results: Vec<Result<(), String>> = futures_util::stream::iter(tasks.into_iter())
        .map(|task| {
            let client = client.clone();
            let done = done.clone();
            let failed = failed.clone();
            let app = app.clone();
            let category = category_owned.clone();
            async move {
                let label = task.label.clone();
                let res = download_with_retry(&client, &task).await;
                let d = done.fetch_add(1, Ordering::SeqCst) + 1;
                if res.is_err() {
                    failed.fetch_add(1, Ordering::SeqCst);
                }
                if let Some(app) = &app {
                    let _ = app.emit(
                        EVENT_PROGRESS,
                        ProgressPayload {
                            category: category.clone(),
                            done: d,
                            total,
                            percent: (d as f64 / total as f64) * 100.0,
                            current_file: label,
                            failed: failed.load(Ordering::SeqCst),
                            finished: d == total,
                        },
                    );
                }
                res
            }
        })
        .buffer_unordered(concurrency.max(1))
        .collect()
        .await;

    let mut errors = Vec::new();
    let mut ok = 0usize;
    for r in results {
        match r {
            Ok(()) => ok += 1,
            Err(e) => errors.push(e),
        }
    }
    (ok, errors)
}

/// 便捷函数：下载单个文件（无进度事件）
pub async fn download_simple(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    sha1: Option<&str>,
    size: Option<u64>,
    label: &str,
) -> Result<(), String> {
    let task = DownloadTask {
        url: url.to_string(),
        dest: dest.to_path_buf(),
        sha1: sha1.map(|s| s.to_string()),
        size,
        label: label.to_string(),
    };
    download_with_retry(client, &task).await
}
