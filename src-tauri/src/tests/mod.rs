//! Test của crate, chia theo nhóm để không file nào quá dài.
//!
//! Module con là con của crate root nên vẫn truy cập được item private
//! (`use crate::*`) — điều mà thư mục `tests/` tích hợp không làm được.
//!
//! Test nào ghi nhận hành vi còn SAI được đánh dấu `CHAR-BUG <mã>` và trỏ
//! tới `docs/audit/2026-11-26-codebase-audit.md`.

mod pdf_text_layer;
mod platform;
mod reader_documents;
mod reader_md;
mod reader_paged;

use crate::*;
use std::fs;

/// Chạy một test chạm phiên đọc dưới khoá chung.
///
/// Phiên đọc là một ô `static` toàn cục (xem `reader/session.rs`), nên hai test
/// mở sách song song sẽ đè nhau. Khoá này làm suite tất định mà không phải
/// `--test-threads=1` cho toàn bộ 79 test.
pub(crate) fn with_reader_session_slot<T>(f: impl FnOnce() -> T) -> T {
    let _guard = crate::features::reader::session::test_lock();
    f()
}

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
