//! PDF: render từng trang thành ảnh và cache theo (path, mtime, size, page, dpi).
//!
//! `pdfinfo`/`pdftoppm` là subprocess, chỉ được gọi từ đây và từ
//! `lib.rs::get_pdf_info` (dùng cho scan thư viện). Nhát sau sẽ bọc sau trait
//! `PdfRenderer` để thay được bằng backend cross-platform (pdfium/mupdf).

use super::pdf_text;
use crate::{ReaderChapter, ReaderTocItem};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::collections::HashMap;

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
    /// URL trang đầu qua `book://` (xem `page_src`).
    pub first_page_src: String,
}

pub fn open(path: &Path) -> Result<PdfOpen, String> {
    let (title, author, total_pages) = crate::shared::pdf::info(path);

    let outlines = super::pdf_outline::get(path, total_pages);
    let toc = toc_from(&outlines, total_pages);

    // Render sẵn trang đầu ở DPI hiển thị để lần vẽ đầu tiên không phải chờ.
    ensure_rendered(path, 1, total_pages)?;
    let first_page_src = page_src(1);

    Ok(PdfOpen {
        title,
        author,
        total_pages,
        toc,
        first_page_src,
    })
}

/// Dựng mục lục từ outline của tệp, rơi về `Trang 1..N` khi không có.
///
/// `outlines` dùng số trang **1-based** (đúng như `qpdf` trả); `chapter_index`
/// của reader là **0-based**. PDF không có mục lục là chuyện bình thường — khi đó
/// mỗi trang là một mục, giữ nguyên hành vi cũ.
pub fn toc_from(outlines: &[(String, usize)], total_pages: usize) -> Vec<ReaderTocItem> {
    if !outlines.is_empty() {
        return outlines
            .iter()
            .filter(|(_, page)| (1..=total_pages).contains(page))
            .map(|(title, page)| ReaderTocItem {
                title: title.clone(),
                chapter_index: page - 1,
                anchor: None,
            })
            .collect();
    }
    (0..total_pages)
        .map(|i| ReaderTocItem {
            title: format!("Trang {}", i + 1),
            chapter_index: i,
            anchor: None,
        })
        .collect()
}

pub fn chapter(path: &Path, chapter_index: usize) -> Result<ReaderChapter, String> {
    let (_, _, total_pages) = crate::shared::pdf::info(path);
    let target_page = (chapter_index + 1).min(total_pages).max(1);
    ensure_rendered(path, target_page, total_pages)?;

    // Trang kế/trước được render sẵn ở nền: lật trang là gần như tức thì thay vì
    // chờ `pdftoppm` (đo được ~70 ms/trang). Không chặn đường trả về.
    prefetch_neighbors(path, target_page, total_pages);

    Ok(ReaderChapter {
        // Giữ nguyên hành vi cũ: `chapter_index` trả về là index được yêu cầu,
        // còn tiêu đề dùng số trang 1-based.
        chapter_index,
        title: format!("Trang {}/{}", target_page, total_pages),
        // Paged: nội dung nằm ở `page_src`, không nhét HTML vào đây.
        html: String::new(),
        page_src: Some(page_src(target_page)),
    })
}

/// Render trước trang kế và trang trước trên một luồng nền.
///
/// Chỉ render những trang **chưa có trong cache**; đường trả về của `chapter`
/// không chờ việc này.
fn prefetch_neighbors(path: &Path, current_1_based: usize, total_pages: usize) {
    let mut targets: Vec<usize> = Vec::with_capacity(2);
    if current_1_based < total_pages {
        targets.push(current_1_based + 1);
    }
    if current_1_based > 1 {
        targets.push(current_1_based - 1);
    }
    if targets.is_empty() {
        return;
    }
    let path = path.to_path_buf();
    std::thread::spawn(move || {
        for page in targets {
            let _ = ensure_rendered(&path, page, total_pages);
        }
    });
}

/// Lớp chữ của một trang, dạng từ kèm toạ độ tỉ lệ 0..1.
///
/// Trả `vec![]` cho PDF scan (không có chữ) — UI hiểu là "trang này chỉ có ảnh",
/// không phải lỗi.
pub fn text_layer(path: &Path, page_1_based: usize) -> Result<Vec<pdf_text::TextWord>, String> {
    let key = (crate::shared::cache::file_key(path), page_1_based);
    if let Ok(cache) = text_cache().lock() {
        if let Some(hit) = cache.get(&key) {
            return Ok(hit.clone());
        }
    }

    let page = page_1_based.max(1).to_string();
    let output = Command::new("pdftotext")
        .args(["-f", &page, "-l", &page, "-bbox-layout"])
        .arg(path)
        .arg("-")
        .output()
        .map_err(|e| format!("Không thể chạy pdftotext: {}", e))?;

    if !output.status.success() {
        return Err("Không bóc được chữ của trang PDF".to_string());
    }

    let xml = String::from_utf8_lossy(&output.stdout);
    let words = pdf_text::parse_bbox(&xml).map(|g| g.words).unwrap_or_default();

    if let Ok(mut cache) = text_cache().lock() {
        cache.insert(key, words.clone());
    }
    Ok(words)
}

/// Khoá cache lớp chữ: (file key của đường dẫn, số trang).
type TextCacheKey = (String, usize);
type TextCache = Mutex<HashMap<TextCacheKey, Vec<pdf_text::TextWord>>>;

fn text_cache() -> &'static TextCache {
    static CACHE: std::sync::OnceLock<TextCache> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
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

/// URL ảnh của một trang (1-based), phục vụ qua custom protocol.
pub fn page_src(page_1_based: usize) -> String {
    format!("book://localhost/pdf/{}", page_1_based)
}

/// Bảo đảm trang đã render vào cache ở DPI phù hợp và ghi nhớ phiên.
fn ensure_rendered(path: &Path, page_1_based: usize, _total_pages: usize) -> Result<(), String> {
    let dpi = dpi_for(path, DEFAULT_DISPLAY_WIDTH_PX, 1.0);
    page_jpeg_at(path, page_1_based, dpi)?;
    super::session::store_pdf_at(path, dpi);
    Ok(())
}

/// Bộ đếm cho tên tệp tạm khi render: mỗi lần render một tên riêng.
static TEMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Bytes JPEG của một trang, đọc từ cache hoặc render rồi cache lại.
pub fn page_jpeg_at(path: &Path, page_1_based: usize, dpi: u32) -> Result<Vec<u8>, String> {
    let cached = page_cache_path(path, page_1_based, dpi);

    let bytes = if cached.exists() {
        fs::read(&cached).map_err(|e| e.to_string())?
    } else {
        // Prefix tạm nằm cùng thư mục cache và **duy nhất cho mỗi lần render**.
        //
        // Bản cũ chỉ dùng PID, nên hai lần render cùng một trang (ví dụ prefetch
        // nền và lệnh chính, hoặc hai invoke song song) ghi chồng lên cùng một
        // tệp tạm: một bên rename mất tệp của bên kia và trả lỗi
        // "Lỗi kết xuất trang PDF sang hình ảnh". Bộ đếm nguyên tử làm mỗi lần
        // render có tên riêng, nên đường nào thắng cũng đúng.
        let stem = cached.with_extension("");
        let seq = TEMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let temp_prefix = format!("{}.{}.{}.part", stem.display(), std::process::id(), seq);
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