//! Mục lục PDF lấy từ `qpdf --json`.
//!
//! `qpdf` là subprocess, giống `pdftoppm`/`pdftotext` trong `pdf.rs`/`pdf_text.rs`.
//! Chỉ adapter này biết `qpdf`; `pdf.rs` chỉ nhận danh sách (tiêu đề, trang).

use std::collections::HashMap;
use std::path::Path;
use std::process::Command;
use std::sync::{Mutex, OnceLock};

/// Một mục mục lục: (tiêu đề, số trang **1-based**).
pub type Outline = (String, usize);

fn cache() -> &'static Mutex<HashMap<String, Vec<Outline>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Vec<Outline>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Mục lục của tệp PDF, hoặc `vec![]` khi không có/không đọc được.
///
/// Không trả lỗi: PDF không có outline là chuyện bình thường, và người dùng vẫn
/// phải đọc được sách. Người gọi tự quyết định fallback.
pub fn get(path: &Path, total_pages: usize) -> Vec<Outline> {
    let key = crate::shared::cache::file_key(path);
    if let Ok(cache) = cache().lock() {
        if let Some(hit) = cache.get(&key) {
            return hit.clone();
        }
    }

    let items = Command::new("qpdf")
        .arg("--json")
        .arg(path)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| parse_outlines(&String::from_utf8_lossy(&o.stdout), total_pages))
        .unwrap_or_default();

    if let Ok(mut cache) = cache().lock() {
        cache.insert(key, items.clone());
    }
    items
}

/// Đọc `outlines[]` (có `kids` lồng nhau) từ JSON của `qpdf`.
///
/// Bỏ mục không có tiêu đề hoặc trỏ ra ngoài `1..=total_pages`: một outline hỏng
/// không được làm hỏng việc mở sách.
pub fn parse_outlines(json: &str, total_pages: usize) -> Vec<Outline> {
    let Ok(root) = serde_json::from_str::<serde_json::Value>(json) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let Some(list) = root.get("outlines").and_then(|v| v.as_array()) {
        walk(list, total_pages, &mut out);
    }
    out
}

fn walk(list: &[serde_json::Value], total_pages: usize, out: &mut Vec<Outline>) {
    for node in list {
        let title = node.get("title").and_then(|v| v.as_str()).unwrap_or("").trim();
        let page = node
            .get("destpageposfrom1")
            .and_then(|v| v.as_u64())
            .map(|p| p as usize)
            .filter(|p| (1..=total_pages).contains(p));
        if let Some(page) = page {
            if !title.is_empty() {
                out.push((title.to_string(), page));
            }
        }
        if let Some(kids) = node.get("kids").and_then(|v| v.as_array()) {
            walk(kids, total_pages, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = r#"{
      "outlines": [
        { "title": "Điều 1. Nội dung hợp đồng ", "destpageposfrom1": 1, "kids": [] },
        { "title": "Điều 2. Quyền và nghĩa vụ", "destpageposfrom1": 2, "kids": [
            { "title": "2.1. Bên A", "destpageposfrom1": 3, "kids": [] }
        ] },
        { "title": "   ", "destpageposfrom1": 3, "kids": [] },
        { "title": "Ngoài biên", "destpageposfrom1": 99, "kids": [] },
        { "title": "Thiếu trang", "kids": [] }
      ]
    }"#;

    #[test]
    fn outline_titles_and_pages_are_kept_in_order() {
        let items = parse_outlines(FIXTURE, 16);
        assert_eq!(
            items,
            vec![
                ("Điều 1. Nội dung hợp đồng".to_string(), 1),
                ("Điều 2. Quyền và nghĩa vụ".to_string(), 2),
                ("2.1. Bên A".to_string(), 3),
            ],
            "mục lồng nhau phải vào đúng thứ tự, mục hỏng phải bị bỏ"
        );
    }

    #[test]
    fn pdf_without_outlines_yields_nothing() {
        assert!(parse_outlines(r#"{"pages": []}"#, 16).is_empty());
        assert!(parse_outlines("không phải json", 16).is_empty());
    }
}
