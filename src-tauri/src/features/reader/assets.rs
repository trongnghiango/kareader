//! Phục vụ ảnh trang sách qua custom protocol `book://`.
//!
//! Trước đây mỗi trang được base64 rồi nhét thẳng vào HTML: payload +33 %, và
//! webview phải decode một chuỗi base64 lớn cho mỗi lần lật trang.
//!
//! Nguyên tắc an toàn: **URL không chứa đường dẫn file**. Nó chỉ chứa loại và
//! chỉ số trang; đường dẫn thật lấy từ phiên đọc đang mở (`session.rs`). Nhờ vậy
//! một EPUB/CBZ độc hại chèn `<img src="book://localhost/...">` cũng không đọc
//! được file ngoài sách đang mở (bài học từ audit mục S1).

use super::{pdf, session};
use tauri::http::{header, Request, Response, StatusCode};

/// `book://localhost/cbz/<page>` và `book://localhost/pdf/<page>`.
pub fn handle(request: Request<Vec<u8>>) -> Response<Vec<u8>> {
    let path = request.uri().path().to_string();
    let mut parts = path.trim_start_matches('/').split('/');
    let kind = parts.next().unwrap_or_default();
    let index: usize = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);

    match kind {
        "cbz" => match session::current_cbz_page(index) {
            Some(Ok((bytes, mime))) => image(bytes, mime),
            _ => not_found(),
        },
        // Trang PDF đánh số từ 1.
        "pdf" => match session::current_pdf() {
            Some((p, dpi)) => match pdf::page_jpeg_at(&p, index.max(1), dpi) {
                Ok(bytes) => image(bytes, "image/jpeg"),
                Err(_) => not_found(),
            },
            None => not_found(),
        },
        // Ảnh tương đối trong một tệp .md đang mở: chỉ số, không phải đường dẫn.
        "rel" => match session::current_md_asset(index) {
            Some(Ok((bytes, mime))) => image(bytes, mime),
            _ => not_found(),
        },
        _ => not_found(),
    }
}

fn image(bytes: Vec<u8>, mime: &str) -> Response<Vec<u8>> {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, "no-store")
        .body(bytes)
        .unwrap_or_else(|_| not_found())
}

fn not_found() -> Response<Vec<u8>> {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .body(Vec::new())
        .expect("dựng response 404")
}
