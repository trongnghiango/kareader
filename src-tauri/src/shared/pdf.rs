//! `pdfinfo` + cache kết quả theo (path, size, mtime).
//!
//! Dùng bởi `features/library` (metadata + cover) và `features/reader` (tổng số
//! trang). Mỗi lần lật trang PDF trước đây đều gọi lại `pdfinfo` (~29 ms).

use super::cache;
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;
use std::sync::{Mutex, OnceLock};

/// Kết quả `pdfinfo`: (title, author, total_pages).
pub type PdfInfo = (String, String, usize);

fn pdf_info_cache() -> &'static Mutex<HashMap<String, PdfInfo>> {
    static CACHE: OnceLock<Mutex<HashMap<String, PdfInfo>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn info(path: &Path) -> PdfInfo {
    // `pdfinfo` tốn ~29 ms/lần; trước đây mỗi lần lật trang PDF đều gọi lại.
    let cache_key = cache::file_key(path);
    if let Ok(cache) = pdf_info_cache().lock() {
        if let Some(hit) = cache.get(&cache_key) {
            return hit.clone();
        }
    }

    let mut title = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    let mut author = "Tài liệu PDF".to_string();
    let mut total_pages = 1usize;

    if let Ok(output) = Command::new("pdfinfo").arg(path).output() {
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                if line.starts_with("Pages:") {
                    if let Some(cnt) = line.split_whitespace().nth(1) {
                        if let Ok(n) = cnt.parse::<usize>() {
                            total_pages = n.max(1);
                        }
                    }
                } else if line.starts_with("Title:") {
                    let t = line.trim_start_matches("Title:").trim();
                    if !t.is_empty() {
                        title = t.to_string();
                    }
                } else if line.starts_with("Author:") {
                    let a = line.trim_start_matches("Author:").trim();
                    if !a.is_empty() {
                        author = a.to_string();
                    }
                }
            }
        }
    }
    let info = (title, author, total_pages);
    if let Ok(mut cache) = pdf_info_cache().lock() {
        cache.insert(cache_key, info.clone());
    }
    info
}
