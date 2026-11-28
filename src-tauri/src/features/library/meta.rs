//! Trích metadata + cover cho từng định dạng sách.
//!
//! Cover được render/resize rồi cache thành file ảnh trong thư mục cache; hàm ở
//! đây chỉ trả `data:` URL cho UI.

use crate::shared::cache;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::process::Command;

pub fn cbz_cover(path: &Path) -> Option<String> {
    let cache_dir = cache::dir();
    let cache_key = cache::file_key(path);
    let cached_thumb = cache_dir.join(format!("{}.jpg", cache_key));

    if cached_thumb.exists() {
        if let Ok(bytes) = fs::read(&cached_thumb) {
            let b64 = BASE64.encode(&bytes);
            return Some(format!("data:image/jpeg;base64,{}", b64));
        }
    }

    let file = File::open(path).ok()?;
    let mut archive = zip::ZipArchive::new(file).ok()?;
    let mut image_names: Vec<String> = archive
        .file_names()
        .filter(|name| {
            let lower = name.to_lowercase();
            lower.ends_with(".jpg") || lower.ends_with(".jpeg") || lower.ends_with(".png") || lower.ends_with(".webp")
        })
        .map(|s| s.to_string())
        .collect();
    image_names.sort();
    if let Some(first_img) = image_names.first() {
        let mut zfile = archive.by_name(first_img).ok()?;
        let mut buf = Vec::new();
        if zfile.read_to_end(&mut buf).is_ok() {
            let _ = fs::write(&cached_thumb, &buf);
            let mime = if first_img.to_lowercase().ends_with(".png") {
                "image/png"
            } else if first_img.to_lowercase().ends_with(".webp") {
                "image/webp"
            } else {
                "image/jpeg"
            };
            return Some(format!("data:{};base64,{}", mime, BASE64.encode(&buf)));
        }
    }
    None
}

pub fn pdf_cover(path: &Path) -> Option<String> {
    let cache_dir = cache::dir();
    let cache_key = cache::file_key(path);
    let cached_thumb = cache_dir.join(format!("{}.jpg", cache_key));

    if cached_thumb.exists() {
        if let Ok(bytes) = fs::read(&cached_thumb) {
            let b64 = BASE64.encode(&bytes);
            return Some(format!("data:image/jpeg;base64,{}", b64));
        }
    }

    let temp_prefix = format!("/tmp/kareader_thumb_{}", cache_key);
    let status = Command::new("pdftoppm")
        .args([
            "-jpeg",
            "-scale-to",
            "240",
            "-f",
            "1",
            "-l",
            "1",
            "-singlefile",
        ])
        .arg(path)
        .arg(&temp_prefix)
        .status()
        .ok()?;

    let out_jpg = format!("{}.jpg", temp_prefix);
    if status.success() && Path::new(&out_jpg).exists() {
        if let Ok(bytes) = fs::read(&out_jpg) {
            let _ = fs::write(&cached_thumb, &bytes);
            let _ = fs::remove_file(&out_jpg);
            let b64 = BASE64.encode(&bytes);
            return Some(format!("data:image/jpeg;base64,{}", b64));
        }
        let _ = fs::remove_file(&out_jpg);
    }
    None
}
