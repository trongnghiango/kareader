//! Chặn đường dẫn ngoài thư viện.
//!
//! `send_book_to_kindle` từng nhận path bất kỳ từ JS: một script trong webview
//! có thể đẩy `~/.ssh/id_ed25519` lên host lạ (audit S3).

use std::path::Path;

/// Chỉ cho phép gửi file nằm trong thư viện: chặn việc lợi dụng command này để
/// đẩy file bất kỳ (vd `~/.ssh/id_ed25519`) lên một host do JS chỉ định.
pub fn ensure_inside(library_dir: &Path, path: &str) -> Result<(), String> {
    let base = library_dir
        .canonicalize()
        .map_err(|e| format!("Thư mục thư viện không dùng được: {}", e))?;
    let target = Path::new(path)
        .canonicalize()
        .map_err(|_| format!("File không tồn tại: {}", path))?;
    if target.starts_with(&base) {
        Ok(())
    } else {
        Err("Chỉ được gửi file nằm trong thư viện sách".to_string())
    }
}

