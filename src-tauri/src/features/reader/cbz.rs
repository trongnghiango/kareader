//! CBZ: truyện tranh đóng gói zip, mỗi trang là một ảnh.
//!
//! Mỗi trang được base64 thành `data:` URL — đây là điểm còn tốn payload nhất
//! của reader; nhát sau sẽ chuyển sang custom protocol (xem
//! `docs/audit/2026-11-26-codebase-audit.md`, mục 3.4).

use super::page_order;
use super::session;
use crate::{ReaderChapter, ReaderTocItem};
use std::fs::File;
use std::io::{Read, Seek};
use std::path::Path;

pub struct CbzOpen {
    pub total_pages: usize,
    pub toc: Vec<ReaderTocItem>,
    /// URL trang đầu qua `book://` — không còn HTML: trang do ComicCanvas dựng
    /// thành `<img>` thật để zoom/fit được.
    pub first_page_src: String,
}

pub fn open(path: &Path) -> Result<CbzOpen, String> {
    let archive = open_archive(path)?;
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
            anchor: None,
        });
    }

    // Không đọc ảnh ở đây: ảnh do protocol phục vụ khi webview gặp <img>.
    let first_page_src = page_src(0);

    // Giữ phiên: lần sang trang sau không phải mở lại zip + quét tên ảnh.
    session::store_cbz(path, names, archive);

    Ok(CbzOpen {
        total_pages,
        toc,
        first_page_src,
    })
}

pub fn chapter(path: &Path, chapter_index: usize) -> Result<ReaderChapter, String> {
    if let Some(hit) = session::cbz_page(path, chapter_index, |_archive, names, index| {
        let target = clamp_page(index, names.len());
        Ok(ReaderChapter {
            chapter_index: target,
            title: format!("Trang {}/{}", target + 1, names.len()),
            // Paged: nội dung nằm ở `page_src`, không nhét HTML vào đây.
            html: String::new(),
            page_src: Some(page_src(target)),
        })
    }) {
        return hit;
    }

    let archive = open_archive(path)?;
    let names = image_names(&archive);
    // CHAR-BUG B7: index vượt biên âm thầm rơi về trang 0.
    let target_idx = clamp_page(chapter_index, names.len());

    if names.get(target_idx).is_none() {
        return Err("Không tìm thấy trang ảnh yêu cầu".to_string());
    }
    let chapter = ReaderChapter {
        chapter_index: target_idx,
        title: format!("Trang {}/{}", target_idx + 1, names.len()),
        html: String::new(),
        page_src: Some(page_src(target_idx)),
    };
    session::store_cbz(path, names, archive);
    Ok(chapter)
}

/// Kẹp chỉ số trang vào [0, total-1] — xem `page_order::clamp_index`.
///
/// Bản cũ trả **trang 0** khi vượt biên, nên bấm "Trang kế" ở trang cuối sẽ
/// nhảy về bìa — đúng lúc người dùng muốn dừng. Code cũ tự ghi chú lỗi này là
/// "CHAR-BUG B7" nhưng vẫn giữ hành vi; nay sửa: kẹp về trang cuối.
fn clamp_page(index: usize, total: usize) -> usize {
    super::page_order::clamp_index(index, total)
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
    // Thứ tự tự nhiên: page2 trước page10 (xem `page_order.rs`).
    names = page_order::sort_pages(&names);
    names
}

/// URL ảnh của một trang, phục vụ qua custom protocol `book://`.
///
/// Không dựng HTML nữa: frontend render `<img>` thật để điều khiển được
/// zoom/fit, và URL không chứa đường dẫn tệp (chỉ số trang) nên không thể bị
/// dùng để đọc file ngoài sách đang mở.
pub fn page_src(index: usize) -> String {
    format!("book://localhost/cbz/{}", index)
}