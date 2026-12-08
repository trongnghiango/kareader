//! Test của crate, chia theo nhóm để không file nào quá dài.
//!
//! Module con là con của crate root nên vẫn truy cập được item private
//! (`use crate::*`) — điều mà thư mục `tests/` tích hợp không làm được.
//!
//! Test nào ghi nhận hành vi còn SAI được đánh dấu `CHAR-BUG <mã>` và trỏ
//! tới `docs/audit/2026-11-26-codebase-audit.md`.

mod platform;
mod reader;

use crate::*;
use std::fs;

pub(crate) fn resolve_test_file(filename: &str) -> Option<String> {
    let xdg_path = crate::settings::default_data_dir().join(filename);
    if xdg_path.exists() {
        return Some(xdg_path.to_string_lossy().to_string());
    }
    let legacy_path = PathBuf::from("/home/ka/Books").join(filename);
    if legacy_path.exists() {
        return Some(legacy_path.to_string_lossy().to_string());
    }
    None
}

pub(crate) fn write_temp(name: &str, content: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("kareader_char_{}_{}", std::process::id(), name));
    fs::write(&p, content).expect("ghi fixture tạm");
    p
}
