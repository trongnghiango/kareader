//! Policy của thư viện: quét thư mục sách và nhập file từ ngoài vào.
//!
//! Metadata được cache theo (path, size, mtime) nên lần quét thứ 2 trong cùng
//! process gần như miễn phí — trước đây mỗi lần lưu tài liệu là một lần mở lại
//! toàn bộ EPUB/CBZ/PDF (55,6 ms → 0,39 ms cho 11 sách).

use super::{index, meta};
use crate::{AppSettings, BookMetadata};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use epub::doc::EpubDoc;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

fn metadata_cache() -> &'static Mutex<HashMap<String, BookMetadata>> {
    static CACHE: OnceLock<Mutex<HashMap<String, BookMetadata>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn scan(
    settings: &AppSettings,
    custom_dir: Option<String>,
) -> Result<Vec<BookMetadata>, String> {
    let dir_str = custom_dir.unwrap_or_else(|| settings.local_library_dir.clone());
    let dir = Path::new(&dir_str);

    if !dir.exists() {
        let _ = fs::create_dir_all(dir);
        return Ok(Vec::new());
    }

    // Cold start: nạp index trên đĩa vào cache RAM để khỏi parse lại sách cũ.
    if let Ok(mut cache) = metadata_cache().lock() {
        if cache.is_empty() {
            for (key, meta) in index::load() {
                cache.insert(key, meta);
            }
        }
    }
    let mut parsed_anything = false;

    let mut books = Vec::new();
    let entries = fs::read_dir(dir).map_err(|e| e.to_string())?;

    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() {
            let ext = p.extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_lowercase();

            // Danh sách định dạng chỉ tồn tại trong `reader/formats.rs`.
            if crate::shared::formats::spec_for_ext(&ext).is_some() {
                // Key = (path, size, mtime): file không đổi ⇒ dùng lại metadata,
                // không mở lại EPUB/CBZ/PDF và không base64 lại cover.
                let cache_key = crate::shared::cache::file_key(&p);
                if let Ok(cache) = metadata_cache().lock() {
                    if let Some(hit) = cache.get(&cache_key) {
                        books.push(hit.clone());
                        continue;
                    }
                }

                let filename = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                let file_size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                let mut title = filename.clone();
                let mut author = "Unknown".to_string();
                let mut description = String::new();
                let mut cover_data_url = None;

                if ext == "epub" {
                    if let Ok(mut doc) = EpubDoc::new(&p) {
                        if let Some(t) = doc.get_title() {
                            title = t;
                        }
                        if let Some(item) = doc.mdata("creator") {
                            author = item.value.clone();
                        }
                        if let Some(item) = doc.mdata("description") {
                            description = item.value.clone();
                        }
                        if let Some((cover_bytes, mime)) = doc.get_cover() {
                            let b64 = BASE64.encode(&cover_bytes);
                            cover_data_url = Some(format!("data:{};base64,{}", mime, b64));
                        }
                    }
                } else if ext == "cbz" {
                    author = "Truyện tranh / Manga".to_string();
                    description = "Tệp truyện tranh CBZ".to_string();
                    cover_data_url = meta::cbz_cover(&p);
                } else if ext == "md" || ext == "markdown" || ext == "txt" {
                    if let Ok(content) = fs::read_to_string(&p) {
                        for line in content.lines().take(5) {
                            let trimmed = line.trim();
                            if trimmed.starts_with("# ") {
                                title = trimmed.trim_start_matches("# ").trim().to_string();
                                break;
                            }
                        }
                        description = content.chars().take(200).collect();
                    }
                } else if ext == "pdf" {
                    let (pdf_t, pdf_a, pages) = crate::shared::pdf::info(&p);
                    if !pdf_t.is_empty() {
                        title = pdf_t;
                    }
                    if !pdf_a.is_empty() {
                        author = pdf_a;
                    }
                    description = format!("Tài liệu PDF gồm {} trang", pages);
                    cover_data_url = meta::pdf_cover(&p);
                }

                let meta = BookMetadata {
                    id: format!("{}:{}", filename, file_size),
                    path: p.to_string_lossy().to_string(),
                    filename,
                    title,
                    author,
                    description,
                    format: ext,
                    size_bytes: file_size,
                    cover_data_url,
                };
                if let Ok(mut cache) = metadata_cache().lock() {
                    cache.insert(cache_key, meta.clone());
                }
                parsed_anything = true;
                books.push(meta);
            }
        }
    }

    books.sort_by_cached_key(|b| b.title.to_lowercase());

    // Chỉ ghi index khi vừa parse sách mới (hoặc lần đầu), tránh ghi đĩa mỗi lần quét.
    if parsed_anything {
        if let Ok(cache) = metadata_cache().lock() {
            index::save(&cache);
        }
    }

    Ok(books)
}

pub fn import(settings: &AppSettings, source_path: String) -> Result<String, String> {
    let library_dir = PathBuf::from(&settings.local_library_dir);
    let _ = fs::create_dir_all(&library_dir);

    let src = Path::new(&source_path);
    if !src.exists() {
        return Err("File nguồn không tồn tại".to_string());
    }

    let filename = src.file_name().ok_or_else(|| "Tên file không hợp lệ".to_string())?;
    let dest = library_dir.join(filename);
    fs::copy(src, &dest).map_err(|e| format!("Lỗi sao chép file: {}", e))?;

    Ok(dest.to_string_lossy().to_string())
}
