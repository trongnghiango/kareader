//! Chuẩn bị nội dung đang soạn để gửi đi: hoặc là file `.md`, hoặc EPUB đóng gói.
//!
//! Hàm này tồn tại để command `send_markdown_to_kindle` không phải nhúng logic
//! export, và để `features/sync` không phải import `features/documents`
//! (luật L2): sync chỉ nhận đường dẫn file đã sẵn sàng.

use std::fs;
use std::path::{Path, PathBuf};

/// Ghi nội dung ra `.md` hoặc đóng gói thành `.epub`, trả về đường dẫn file.
pub fn prepare_for_send(
    title: &str,
    author: &str,
    content: &str,
    as_epub: bool,
    library_dir: &Path,
) -> Result<PathBuf, String> {
    let _ = fs::create_dir_all(library_dir);

    let clean_title = if title.trim().is_empty() {
        "Untitled"
    } else {
        title.trim()
    };
    let safe_title =
        clean_title.replace(|c: char| !c.is_alphanumeric() && c != ' ' && c != '-', "_");

    if as_epub {
        let written = super::epub_export::export(
            clean_title.to_string(),
            author.to_string(),
            content.to_string(),
            None,
            library_dir.to_path_buf(),
        )?;
        Ok(PathBuf::from(written))
    } else {
        let md_path = library_dir.join(format!("{}.md", safe_title));
        super::io::write(md_path.to_string_lossy().to_string(), content.to_string())?;
        Ok(md_path)
    }
}
