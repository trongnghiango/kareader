//! Index metadata thư viện trên đĩa, để cold start không phải parse lại mọi sách.
//!
//! Trước đây `scan_library` chỉ có cache trong RAM: mở app lần đầu vẫn mở lại
//! toàn bộ EPUB (đọc OPF/TOC) và CBZ (unzip ảnh bìa) cho từng sách.
//!
//! Khoá là `(path, size, mtime)` — giống cache trong RAM — nên file đổi là key
//! đổi và entry cũ tự nhiên không dùng nữa. Không cần invalidate tay.
//!
//! Đánh đổi đã biết: entry chứa `cover_data_url` (data URL base64) nên index
//! phình theo số sách. Vượt `MAX_INDEX_BYTES` thì **không ghi** index và log
//! cảnh báo — thà cold start chậm như trước còn hơn ghi hàng chục MB mỗi lần
//! quét. Muốn bỏ hẳn giới hạn thì cache cover ra file riêng (xem roadmap C3).

use crate::BookMetadata;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

const VERSION: u32 = 1;
const MAX_INDEX_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
struct IndexFile {
    version: u32,
    entries: HashMap<String, BookMetadata>,
}

fn default_path() -> PathBuf {
    crate::shared::cache::dir().join("index.json")
}

/// Đọc index; file thiếu/hỏng/khác version đều trả rỗng (không làm hỏng thư viện).
pub fn load() -> HashMap<String, BookMetadata> {
    load_from(&default_path())
}

/// Ghi index; lỗi ghi chỉ log, không làm hỏng lần quét.
pub fn save(entries: &HashMap<String, BookMetadata>) {
    save_to(&default_path(), entries)
}

fn load_from(path: &Path) -> HashMap<String, BookMetadata> {
    let Ok(raw) = fs::read_to_string(path) else {
        return HashMap::new();
    };
    match serde_json::from_str::<IndexFile>(&raw) {
        Ok(file) if file.version == VERSION => file.entries,
        Ok(_) => {
            eprintln!("[library] index phiên bản khác, bỏ qua");
            HashMap::new()
        }
        Err(e) => {
            eprintln!("[library] index hỏng ({e}), bỏ qua");
            HashMap::new()
        }
    }
}

fn save_to(path: &Path, entries: &HashMap<String, BookMetadata>) {
    let Ok(json) = serde_json::to_string(&IndexFile {
        version: VERSION,
        entries: entries.clone(),
    }) else {
        return;
    };

    let bytes = json.len() as u64;
    if bytes > MAX_INDEX_BYTES {
        eprintln!(
            "[library] index {} MB > {} MB, không ghi (cold start sẽ parse lại)",
            bytes / 1024 / 1024,
            MAX_INDEX_BYTES / 1024 / 1024
        );
        return;
    }

    // Ghi qua file tạm rồi rename: không bao giờ để lại index cụt.
    let tmp = path.with_extension("json.part");
    if fs::write(&tmp, json).is_err() {
        return;
    }
    if fs::rename(&tmp, path).is_err() {
        let _ = fs::remove_file(&tmp);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> BookMetadata {
        BookMetadata {
            id: "x.md:1".to_string(),
            path: "/tmp/x.md".to_string(),
            filename: "x.md".to_string(),
            title: "X".to_string(),
            author: "Ka".to_string(),
            description: String::new(),
            format: "md".to_string(),
            size_bytes: 1,
            cover_data_url: None,
        }
    }

    #[test]
    fn roundtrip_preserves_entries() {
        let path = std::env::temp_dir().join(format!("kareader_index_{}.json", std::process::id()));
        let _ = fs::remove_file(&path);

        let mut entries = HashMap::new();
        entries.insert("key1".to_string(), sample());
        save_to(&path, &entries);

        let loaded = load_from(&path);
        assert_eq!(loaded.get("key1").map(|b| b.title.as_str()), Some("X"));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn corrupt_index_is_ignored_instead_of_failing() {
        let path = std::env::temp_dir().join(format!("kareader_index_bad_{}.json", std::process::id()));
        fs::write(&path, "{ không phải json").expect("ghi fixture");

        assert!(load_from(&path).is_empty(), "index hỏng phải trả rỗng, không panic");
        let _ = fs::remove_file(&path);
    }
}
