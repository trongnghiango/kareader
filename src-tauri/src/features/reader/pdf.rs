//! PDF: render từng trang thành ảnh và cache theo (path, mtime, size, page, dpi).
//!
//! `pdfinfo`/`pdftoppm` là subprocess, chỉ được gọi từ đây và từ
//! `lib.rs::get_pdf_info` (dùng cho scan thư viện). Nhát sau sẽ bọc sau trait
//! `PdfRenderer` để thay được bằng backend cross-platform (pdfium/mupdf).

use crate::{ReaderChapter, ReaderTocItem};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Bề rộng cột đọc mặc định (khớp `READER_WIDTH_CLASS.normal` ở frontend).
///
/// Bản cũ cố định 110 dpi: trang letter ra 935 px, hiển thị trong cột 624 px
/// ⇒ 73 dpi hiệu dụng, mờ hơn cả màn hình 96 dpi. Nay DPI suy ra từ bề rộng
/// này (và hệ số màn hình khi biết), qua `shared/pdf::dpi_for_width`.
const DEFAULT_DISPLAY_WIDTH_PX: f32 = 720.0;

pub struct PdfOpen {
    pub title: String,
    pub author: String,
    pub total_pages: usize,
    pub toc: Vec<ReaderTocItem>,
    pub first_page_html: String,
}

pub fn open(path: &Path) -> Result<PdfOpen, String> {
    let (title, author, total_pages) = crate::shared::pdf::info(path);

    let mut toc = Vec::new();
    for i in 0..total_pages {
        toc.push(ReaderTocItem {
            title: format!("Trang {}", i + 1),
            chapter_index: i,
        });
    }

    let first_page_html = render_page_html_at(path, 1, total_pages, DEFAULT_DISPLAY_WIDTH_PX, 1.0)?;

    Ok(PdfOpen {
        title,
        author,
        total_pages,
        toc,
        first_page_html,
    })
}

pub fn chapter(path: &Path, chapter_index: usize) -> Result<ReaderChapter, String> {
    let (_, _, total_pages) = crate::shared::pdf::info(path);
    let target_page = (chapter_index + 1).min(total_pages).max(1);
    let html = render_page_html_at(path, target_page, total_pages, DEFAULT_DISPLAY_WIDTH_PX, 1.0)?;

    Ok(ReaderChapter {
        // Giữ nguyên hành vi cũ: `chapter_index` trả về là index được yêu cầu,
        // còn tiêu đề dùng số trang 1-based.
        chapter_index,
        title: format!("Trang {}/{}", target_page, total_pages),
        html,
    })
}

fn page_cache_path(path: &Path, page_1_based: usize, dpi: u32) -> PathBuf {
    crate::shared::cache::dir().join(format!(
        "page-{}-{}-{}.jpg",
        crate::shared::cache::file_key(path),
        page_1_based,
        dpi
    ))
}

/// DPI phù hợp cho `path` khi hiển thị ở `display_width_px` CSS px.
pub fn dpi_for(path: &Path, display_width_px: f32, device_scale: f32) -> u32 {
    let (page_w, _) = crate::shared::pdf::page_size_pt(path);
    crate::shared::pdf::dpi_for_width(page_w, display_width_px, device_scale)
}

/// HTML một trang, render ở DPI suy ra từ bề rộng hiển thị.
pub fn render_page_html_at(
    path: &Path,
    page_1_based: usize,
    total_pages: usize,
    display_width_px: f32,
    device_scale: f32,
) -> Result<String, String> {
    let dpi = dpi_for(path, display_width_px, device_scale);
    // Đảm bảo trang đã có trong cache ở đúng DPI; HTML chỉ tham chiếu tới nó.
    page_jpeg_at(path, page_1_based, dpi)?;
    super::session::store_pdf_at(path, dpi);

    Ok(format!(
        r#"<div style="text-align: center; margin: 0 auto; max-width: 100%;">
            <img src="book://localhost/pdf/{}" style="max-height: 85vh; max-width: 100%; object-fit: contain; border-radius: 6px; box-shadow: 0 4px 20px rgba(0,0,0,0.4); margin: 0 auto;" />
            <div style="font-family: monospace; font-size: 11px; opacity: 0.6; margin-top: 12px;">Trang {} / {}</div>
        </div>"#,
        page_1_based, page_1_based, total_pages
    ))
}

/// Bytes JPEG của một trang, đọc từ cache hoặc render rồi cache lại.
pub fn page_jpeg_at(path: &Path, page_1_based: usize, dpi: u32) -> Result<Vec<u8>, String> {
    let cached = page_cache_path(path, page_1_based, dpi);

    let bytes = if cached.exists() {
        fs::read(&cached).map_err(|e| e.to_string())?
    } else {
        // Prefix tạm nằm cùng thư mục cache (không dùng /tmp: tránh race giữa 2
        // invoke đồng thời và tránh symlink attack qua tên file đoán được).
        let stem = cached.with_extension("");
        let temp_prefix = format!("{}.{}.part", stem.display(), std::process::id());
        let produced = PathBuf::from(format!("{}.jpg", temp_prefix));
        let page = page_1_based.to_string();
        let dpi = dpi.to_string();

        let status = Command::new("pdftoppm")
            .args(["-jpeg", "-r", &dpi, "-f", &page, "-l", &page, "-singlefile"])
            .arg(path)
            .arg(&temp_prefix)
            .status()
            .map_err(|e| format!("Không thể chạy pdftoppm: {}", e))?;

        if !status.success() || !produced.exists() {
            let _ = fs::remove_file(&produced);
            return Err("Lỗi kết xuất trang PDF sang hình ảnh".to_string());
        }
        fs::rename(&produced, &cached).map_err(|e| e.to_string())?;
        fs::read(&cached).map_err(|e| e.to_string())?
    };

    Ok(bytes)
}