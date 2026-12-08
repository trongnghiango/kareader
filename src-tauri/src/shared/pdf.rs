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

/// Kích thước trang đầu, tính bằng **point** (1/72 inch). Mặc định A4 nếu
/// `pdfinfo` không đọc được — dùng để chọn DPI render theo bề rộng hiển thị.
pub fn page_size_pt(path: &Path) -> (f32, f32) {
    const A4: (f32, f32) = (595.0, 842.0);
    let Ok(output) = Command::new("pdfinfo").arg(path).output() else {
        return A4;
    };
    if !output.status.success() {
        return A4;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines() {
        // "Page size:       612 x 792 pts (letter)"
        if let Some(rest) = line.strip_prefix("Page size:") {
            let rest = rest.trim().trim_end_matches("pts").trim();
            let mut parts = rest.split_whitespace();
            let w = parts.next().and_then(|s| s.trim_end_matches("pts").parse::<f32>().ok());
            let h = parts.next().and_then(|s| s.parse::<f32>().ok());
            if let (Some(w), Some(h)) = (w, h) {
                if w > 1.0 && h > 1.0 {
                    return (w, h);
                }
            }
        }
    }
    A4
}

/// DPI để trang PDF hiển thị sắc nét ở bề rộng `display_width_px` (CSS px).
///
/// Trước đây DPI cố định 110 trên cột đọc 720 px: trang letter (612 pt) ra
/// 935 px, hiển thị ở ~624 px ⇒ **73 dpi hiệu dụng**, dưới ngưỡng đọc của màn
/// hình. Nay render theo đúng bề rộng hiển thị × hệ số màn hình, kẹp trong
/// [96, 300] để không sinh ảnh khổng lồ khi màn hình rất rộng.
pub fn dpi_for_width(page_width_pt: f32, display_width_px: f32, device_scale: f32) -> u32 {
    let width = display_width_px.max(320.0) * device_scale.clamp(1.0, 3.0);
    let dpi = (width / page_width_pt.max(1.0) * 72.0).round();
    dpi.clamp(96.0, 300.0) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letter_page_twice_the_display_width_needs_169dpi() {
        // 1440 px cho trang 612 pt ⇒ 169 dpi. Ở 720 px (cột đọc 720) là 85 dpi,
        // bị kẹp lên mức đọc được tối thiểu 96 — đây chính là lỗi cũ: 110 dpi
        // render ra 935 px nhưng hiển thị ở 624 px = 73 dpi hiệu dụng.
        assert_eq!(dpi_for_width(612.0, 1440.0, 1.0), 169);
        assert_eq!(dpi_for_width(612.0, 720.0, 1.0), 96);
    }

    #[test]
    fn dpi_is_clamped_to_a_sane_range() {
        assert_eq!(dpi_for_width(612.0, 100.0, 1.0), 96);
        assert_eq!(dpi_for_width(612.0, 10_000.0, 2.0), 300);
    }

    #[test]
    fn narrower_page_needs_more_dpi_for_the_same_width() {
        assert!(dpi_for_width(300.0, 1200.0, 1.0) > dpi_for_width(600.0, 1200.0, 1.0));
    }

    #[test]
    fn page_size_falls_back_to_a4_for_a_missing_file() {
        let (w, h) = page_size_pt(Path::new("/tmp/kareader_khong_ton_tai.pdf"));
        assert!(w > 500.0 && h > 700.0);
    }
}
