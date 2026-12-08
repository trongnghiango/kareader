//! EPUB: metadata, mục lục và nội dung chương.
//!
//! Ảnh bên trong XHTML được inline thành `data:` URL để webview hiển thị được
//! (XHTML dùng đường dẫn tương đối, không truy cập được từ app).

use super::session;
use crate::shared::html::sanitize;
use crate::{ReaderChapter, ReaderTocItem};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use epub::doc::EpubDoc;
use regex::Regex;
use std::io::{Read, Seek};
use std::path::Path;

pub struct EpubOpen {
    pub title: String,
    pub author: String,
    pub total_chapters: usize,
    pub toc: Vec<ReaderTocItem>,
    pub first_chapter_html: String,
}

pub fn open(path: &Path, fallback_title: &str) -> Result<EpubOpen, String> {
    let mut doc = EpubDoc::new(path).map_err(|e| format!("Không thể mở sách EPUB: {:?}", e))?;

    let title = doc
        .get_title()
        .unwrap_or_else(|| fallback_title.to_string());
    let author = doc
        .mdata("creator")
        .map(|item| item.value.clone())
        .unwrap_or_else(|| "Chưa rõ tác giả".to_string());

    let total_chapters = doc.get_num_chapters();
    let mut toc = Vec::new();
    flatten_toc(&doc, &doc.toc.clone(), &mut toc);
    if toc.is_empty() {
        for i in 0..total_chapters {
            toc.push(ReaderTocItem {
                title: format!("Chương {}", i + 1),
                chapter_index: i,
                anchor: None,
            });
        }
    }

    doc.set_current_chapter(0);
    let (raw_html, _) = doc.get_current_str().unwrap_or_else(|| (
        "<p>Không có nội dung cho chương này.</p>".to_string(),
        String::new(),
    ));
    let first_chapter_html = sanitize(&inline_resources(&raw_html, &mut doc));

    // Giữ phiên đọc: lần chuyển chương tới không phải mở lại zip + OPF + TOC.
    session::store_epub(path, total_chapters, doc);

    Ok(EpubOpen {
        title,
        author,
        total_chapters,
        toc,
        first_chapter_html,
    })
}

pub fn chapter(path: &Path, chapter_index: usize) -> Result<ReaderChapter, String> {
    // Cache hit: dùng lại phiên đã mở, chỉ đổi chương trong bộ nhớ.
    if let Some(hit) = session::epub_chapter(path, chapter_index, |doc, index, total| {
        let target = clamp_chapter(index, total);
        doc.set_current_chapter(target);
        let (raw_html, _) = doc.get_current_str().unwrap_or_else(|| (
            "<p>Không có nội dung cho chương này.</p>".to_string(),
            String::new(),
        ));
        let html = sanitize(&inline_resources(&raw_html, doc));
        ReaderChapter {
            chapter_index: target,
            title: format!("Chương {}/{}", target + 1, total),
            html,
            page_src: None,
        }
    }) {
        return Ok(hit);
    }

    let mut doc = EpubDoc::new(path).map_err(|e| format!("Không thể mở sách EPUB: {:?}", e))?;
    let num_chapters = doc.get_num_chapters();
    // CHAR-BUG B7: index vượt biên âm thầm rơi về chương 0 thay vì báo lỗi.
    let target_idx = clamp_chapter(chapter_index, num_chapters);
    doc.set_current_chapter(target_idx);

    let (raw_html, _) = doc.get_current_str().unwrap_or_else(|| (
        "<p>Không có nội dung cho chương này.</p>".to_string(),
        String::new(),
    ));
    let html = sanitize(&inline_resources(&raw_html, &mut doc));

    let chapter = ReaderChapter {
        chapter_index: target_idx,
        title: format!("Chương {}/{}", target_idx + 1, num_chapters),
        html,
        page_src: None,
    };
    session::store_epub(path, num_chapters, doc);
    Ok(chapter)
}

/// Kẹp chương vào [0, total-1] — xem `page_order::clamp_index`.
fn clamp_chapter(index: usize, total: usize) -> usize {
    super::page_order::clamp_index(index, total)
}


fn flatten_toc<R: Read + Seek>(
    doc: &EpubDoc<R>,
    points: &[epub::doc::NavPoint],
    list: &mut Vec<ReaderTocItem>,
) {
    for p in points {
        let chapter_idx = doc.resource_uri_to_chapter(&p.content).unwrap_or(0);
        list.push(ReaderTocItem {
            title: if p.label.trim().is_empty() {
                format!("Chương {}", chapter_idx + 1)
            } else {
                p.label.clone()
            },
            chapter_index: chapter_idx,
            anchor: None,
        });
        if !p.children.is_empty() {
            flatten_toc(doc, &p.children, list);
        }
    }
}

/// Thay `src` tương đối của `<img>` bằng `data:` URL lấy từ chính file EPUB.
fn inline_resources<R: Read + Seek>(html: &str, doc: &mut EpubDoc<R>) -> String {
    // `<imgs+` (literal 's') là bug cũ: không bao giờ khớp `<img ...>`, nên ảnh
    // trong EPUB không được inline và hiện vỡ. Đúng phải là `<img` + word boundary.
    let re_img = Regex::new(r#"(?i)<img\b[^>]*\bsrc=["']([^"']+)["']"#).unwrap();
    let mut replacements: Vec<(String, String)> = Vec::new();

    for cap in re_img.captures_iter(html) {
        if let Some(m) = cap.get(1) {
            let src = m.as_str();
            if !src.starts_with("data:") && !src.starts_with("http:") && !src.starts_with("https:") {
                let filename = Path::new(src)
                    .file_name()
                    .and_then(|f| f.to_str())
                    .unwrap_or("");
                let found = doc.resources.iter().find(|(_k, v)| {
                    v.path.ends_with(src)
                        || v.path.file_name().and_then(|f| f.to_str()) == Some(filename)
                });

                if let Some((_id, res_item)) = found {
                    let path = res_item.path.clone();
                    let mime = res_item.mime.clone();
                    if let Some(bytes) = doc.get_resource_by_path(&path) {
                        let b64 = BASE64.encode(&bytes);
                        let data_url = format!("data:{};base64,{}", mime, b64);
                        replacements.push((src.to_string(), data_url));
                    }
                }
            }
        }
    }

    let mut result = html.to_string();
    for (old_src, new_data) in replacements {
        result = result.replace(&format!(r#"src="{}""#, old_src), &format!(r#"src="{}""#, new_data));
        result = result.replace(&format!(r#"src='{}'"#, old_src), &format!(r#"src='{}'"#, new_data));
    }

    result
}
