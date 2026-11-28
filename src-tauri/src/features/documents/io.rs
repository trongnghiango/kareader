//! Đọc/ghi tài liệu văn bản trên đĩa.
//!
//! Chỉ là fs, nhưng tách riêng để `features/documents` có một cửa rõ ràng cho
//! IO và để sau này thay bằng ghi atomic (tempfile + rename) mà không đụng
//! command layer.

use std::fs;
use std::path::Path;

pub fn read(path: String) -> Result<String, String> {
    let p = Path::new(&path);
    if !p.exists() {
        return Err(format!("Tệp không tồn tại: {}", path));
    }
    fs::read_to_string(p).map_err(|e| format!("Lỗi đọc file {}: {}", path, e))
}

pub fn write(path: String, content: String) -> Result<String, String> {
    let p = Path::new(&path);
    if let Some(parent) = p.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(p, content).map_err(|e| format!("Lỗi lưu file: {}", e))?;
    Ok(path)
}
