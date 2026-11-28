//! CBZ: truyện tranh đóng gói zip, mỗi trang là một ảnh.
//!
//! Mỗi trang được base64 thành `data:` URL — đây là điểm còn tốn payload nhất
//! của reader; nhát sau sẽ chuyển sang custom protocol (xem
//! `docs/audit/2026-11-26-codebase-audit.md`, mục 3.4).

use super::session;
use crate::{ReaderChapter, ReaderTocItem};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use std::fs::File;
use std::io::{Read, Seek};
use std::path::Path;

pub struct CbzOpen {
    pub total_pages: usize,
    pub toc: Vec<ReaderTocItem>,
    pub first_page_html: String,
}

pub fn open(path: &Path) -> Result<CbzOpen, String> {
    let mut archive = open_archive(path)?;
    let names = image_names(&archive);
    let total_pages = names.len();
    if total_pages == 0 {
        return Err("File CBZ không chứa bất kỳ ảnh nào hợp lệ".to_string());
    }

    let mut toc = Vec::new();
    for i in 0..total_pages {
        toc.push(ReaderTocItem {
            title: format!("Trang {}", i + 1),
            chapter_index: i,
        });
    }

    let first_name = names[0].clone();
    let html = page_html(&mut archive, &first_name)?;

    // Giữ phiên: lần sang trang sau không phải mở lại zip + quét tên ảnh.
    session::store_cbz(path, names, archive);

    Ok(CbzOpen {
        total_pages,
        toc,
        first_page_html: html,
    })
}

pub fn chapter(path: &Path, chapter_index: usize) -> Result<ReaderChapter, String> {
    if let Some(hit) = session::cbz_page(path, chapter_index, |archive, names, index| {
        let target = clamp_page(index, names.len());
        let Some(name) = names.get(target) else {
            return Err("Không tìm thấy trang ảnh yêu cầu".to_string());
        };
        let html = page_html(archive, name)?;
        Ok(ReaderChapter {
            chapter_index: target,
            title: format!("Trang {}/{}", target + 1, names.len()),
            html,
        })
    }) {
        return hit;
    }

    let mut archive = open_archive(path)?;
    let names = image_names(&archive);
    // CHAR-BUG B7: index vượt biên âm thầm rơi về trang 0.
    let target_idx = clamp_page(chapter_index, names.len());

    let Some(target_name) = names.get(target_idx) else {
        return Err("Không tìm thấy trang ảnh yêu cầu".to_string());
    };
    let html = page_html(&mut archive, target_name)?;

    let chapter = ReaderChapter {
        chapter_index: target_idx,
        title: format!("Trang {}/{}", target_idx + 1, names.len()),
        html,
    };
    session::store_cbz(path, names, archive);
    Ok(chapter)
}

fn clamp_page(index: usize, total: usize) -> usize {
    if index < total {
        index
    } else {
        0
    }
}

fn open_archive(path: &Path) -> Result<zip::ZipArchive<File>, String> {
    let file = File::open(path).map_err(|e| format!("Không thể mở file CBZ: {}", e))?;
    zip::ZipArchive::new(file).map_err(|e| format!("Lỗi đọc file nén: {}", e))
}

fn image_names<R: Read + Seek>(archive: &zip::ZipArchive<R>) -> Vec<String> {
    let mut names: Vec<String> = archive
        .file_names()
        .filter(|name| {
            let lower = name.to_lowercase();
            lower.ends_with(".jpg")
                || lower.ends_with(".jpeg")
                || lower.ends_with(".png")
                || lower.ends_with(".webp")
                || lower.ends_with(".gif")
        })
        .map(|s| s.to_string())
        .collect();
    names.sort();
    names
}

fn mime_for(name: &str) -> &'static str {
    let lower = name.to_lowercase();
    if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else if lower.ends_with(".gif") {
        "image/gif"
    } else {
        "image/jpeg"
    }
}

fn page_html<R: Read + Seek>(archive: &mut zip::ZipArchive<R>, name: &str) -> Result<String, String> {
    let mut zfile = archive.by_name(name).map_err(|e| e.to_string())?;
    let mut buf = Vec::new();
    zfile.read_to_end(&mut buf).map_err(|e| e.to_string())?;
    let data_url = format!("data:{};base64,{}", mime_for(name), BASE64.encode(&buf));

    Ok(format!(
        r#"<div style="text-align: center; margin: 0 auto; max-width: 100%;"><img src="{}" style="max-height: 85vh; max-width: 100%; object-fit: contain; border-radius: 6px; box-shadow: 0 4px 20px rgba(0,0,0,0.4); margin: 0 auto;" /></div>"#,
        data_url
    ))
}
