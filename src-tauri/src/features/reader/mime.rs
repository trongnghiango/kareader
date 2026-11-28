//! Nhận diện MIME của ảnh trong CBZ theo phần mở rộng.
//!
//! Dùng bởi cả `cbz.rs` (sinh HTML) và `session.rs` (phục vụ bytes qua custom
//! protocol), nên tách riêng thay vì để private trong một file.

pub fn image_mime(name: &str) -> &'static str {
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
