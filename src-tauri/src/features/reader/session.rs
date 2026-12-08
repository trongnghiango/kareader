//! Phiên đọc đang mở, để chuyển chương/trang không phải mở lại file nén.
//!
//! Trước đây mỗi `get_book_chapter` gọi `EpubDoc::new()` hoặc mở lại zip CBZ:
//! với EPUB là parse container + OPF + TOC + central directory của zip, lặp lại
//! ở **mỗi lần lật chương**. Cache một phiên (một sách) là đủ, vì UI chỉ đọc
//! một sách tại một thời điểm.
//!
//! Vì sao là static chứ không nằm trong `AppState`: các command chạy trong
//! `spawn_blocking` không mang được `tauri::State` vào closure, và cache này
//! thuần kỹ thuật (giống `metadata_cache`/`pdf_info_cache`), không phải cấu
//! hình. Khoá theo đường dẫn file: mở sách khác thì thay phiên.

use crate::ReaderChapter;
use epub::doc::EpubDoc;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

type EpubSession = EpubDoc<BufReader<File>>;

pub enum Session {
    Epub {
        path: PathBuf,
        total: usize,
        doc: Box<EpubSession>,
    },
    Cbz {
        path: PathBuf,
        names: Vec<String>,
        archive: Box<zip::ZipArchive<File>>,
    },
    /// Tài liệu văn bản (md/txt): giữ bảng ảnh tương đối để `book://` phục vụ.
    ///
    /// Không giữ `path`: chỉ số ảnh đã đủ để phục vụ, và mọi đường dẫn đều đã
    /// được canonicalize lúc dựng bảng.
    Md { files: Vec<PathBuf> },
    /// PDF không giữ file handle: mỗi trang vẫn render qua `pdftoppm` (có cache
    /// đĩa), nhưng cần nhớ đang mở file nào để phục vụ `book://localhost/pdf/N`.
    Pdf {
        path: PathBuf,
        /// DPI của trang đã render cho phiên này. `book://localhost/pdf/N` chỉ
        /// mang số trang (không mang đường dẫn, không mang DPI), nên cửa phục
        /// vụ ảnh phải đọc DPI từ đây để trả đúng ảnh đã render.
        dpi: u32,
    },
}

fn slot() -> &'static Mutex<Option<Session>> {
    static SESSION: OnceLock<Mutex<Option<Session>>> = OnceLock::new();
    SESSION.get_or_init(|| Mutex::new(None))
}

fn same_file(session_path: &Path, path: &Path) -> bool {
    session_path == path
}

/// Lưu phiên EPUB (sau khi đã mở ở `epub::open` hoặc `epub::chapter`).
pub fn store_epub(path: &Path, total: usize, doc: EpubSession) {
    if let Ok(mut guard) = slot().lock() {
        *guard = Some(Session::Epub {
            path: path.to_path_buf(),
            total,
            doc: Box::new(doc),
        });
    }
}

/// Lưu phiên CBZ.
pub fn store_cbz(path: &Path, names: Vec<String>, archive: zip::ZipArchive<File>) {
    if let Ok(mut guard) = slot().lock() {
        *guard = Some(Session::Cbz {
            path: path.to_path_buf(),
            names,
            archive: Box::new(archive),
        });
    }
}

/// Đọc một chương EPUB từ phiên đang mở. `None` = cache miss (gọi nơi khác mở).
pub fn epub_chapter(
    path: &Path,
    index: usize,
    read_chapter: impl FnOnce(&mut EpubSession, usize, usize) -> ReaderChapter,
) -> Option<ReaderChapter> {
    let mut guard = slot().lock().ok()?;
    match guard.as_mut() {
        Some(Session::Epub {
            path: session_path,
            total,
            doc,
        }) if same_file(session_path, path) => Some(read_chapter(doc.as_mut(), index, *total)),
        _ => None,
    }
}

/// Đọc một trang CBZ từ phiên đang mở. `None` = cache miss.
pub fn cbz_page(
    path: &Path,
    index: usize,
    read_page: impl FnOnce(&mut zip::ZipArchive<File>, &[String], usize) -> Result<ReaderChapter, String>,
) -> Option<Result<ReaderChapter, String>> {
    let mut guard = slot().lock().ok()?;
    match guard.as_mut() {
        Some(Session::Cbz {
            path: session_path,
            names,
            archive,
        }) if same_file(session_path, path) => Some(read_page(archive.as_mut(), names, index)),
        _ => None,
    }
}

/// Lưu phiên PDF kèm DPI đã render.
pub fn store_pdf_at(path: &Path, dpi: u32) {
    if let Ok(mut guard) = slot().lock() {
        *guard = Some(Session::Pdf {
            path: path.to_path_buf(),
            dpi,
        });
    }
}

/// Lưu phiên văn bản kèm bảng ảnh tương đối (chỉ số → đường dẫn).
pub fn store_md(files: Vec<PathBuf>) {
    if let Ok(mut guard) = slot().lock() {
        *guard = Some(Session::Md { files });
    }
}

/// Bytes + MIME của ảnh tương đối thứ `index` trong phiên văn bản đang mở.
///
/// Đọc từ phiên chứ không từ bảng riêng: chỉ số chỉ có nghĩa với tài liệu đang
/// mở, và chỉ có **một** ô toàn cục thì không có chuyện hai bảng lệch nhau.
pub fn current_md_asset(index: usize) -> Option<Result<(Vec<u8>, &'static str), String>> {
    let guard = slot().lock().ok()?;
    match guard.as_ref() {
        Some(Session::Md { files }) => {
            Some(super::md_assets::bytes(files, index).ok_or_else(|| {
                "Không tìm thấy ảnh trong tài liệu này".to_string()
            }))
        }
        _ => None,
    }
}

/// Bytes của một trang CBZ trong phiên đang mở, kèm MIME.
pub fn current_cbz_page(index: usize) -> Option<Result<(Vec<u8>, &'static str), String>> {
    use std::io::Read;

    let mut guard = slot().lock().ok()?;
    match guard.as_mut() {
        Some(Session::Cbz { names, archive, .. }) => {
            let Some(name) = names.get(index) else {
                return Some(Err("Không tìm thấy trang ảnh yêu cầu".to_string()));
            };
            let mime = super::mime::image_mime(name);
            let mut read = || -> Result<Vec<u8>, String> {
                let mut zfile = archive.by_name(name).map_err(|e| e.to_string())?;
                let mut buf = Vec::new();
                zfile.read_to_end(&mut buf).map_err(|e| e.to_string())?;
                Ok(buf)
            };
            Some(read().map(|bytes| (bytes, mime)))
        }
        _ => None,
    }
}

/// Đường dẫn + DPI của PDF đang mở (nếu phiên hiện tại là PDF).
pub fn current_pdf() -> Option<(PathBuf, u32)> {
    let guard = slot().lock().ok()?;
    match guard.as_ref() {
        Some(Session::Pdf { path, dpi }) => Some((path.clone(), *dpi)),
        _ => None,
    }
}

/// Khoá tuần tự cho **test**: phiên đọc là một ô toàn cục duy nhất, nên hai
/// test cùng mở sách sẽ tranh nhau — chạy song song thì lúc xanh lúc đỏ.
///
/// Đây không phải khoá cho production (app chỉ đọc một sách tại một thời điểm);
/// nó tồn tại để test không phụ thuộc thứ tự chạy. Có sẵn từ trước nhưng chỉ
/// lộ ra khi suite lớn thêm test chạm Cbz/Pdf.
#[cfg(test)]
pub fn test_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// Đóng phiên (dùng cho test và khi cần giải phóng file handle).
#[allow(dead_code)]
pub fn clear() {
    if let Ok(mut guard) = slot().lock() {
        *guard = None;
    }
}