//! TXT: văn bản thuần, mỗi khối cách nhau bởi dòng trống là một đoạn.

use crate::ReaderTocItem;
use std::fs;
use std::path::Path;

pub struct TxtOpen {
    pub toc: Vec<ReaderTocItem>,
    pub html: String,
    pub raw: String,
}

pub fn open(path: &Path) -> Result<TxtOpen, String> {
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;

    // CHAR-BUG B3: tách theo "\n\n" nên file CRLF (Windows) không tách được
    // đoạn. Khi sửa bug: `split("\n\n")` -> tách theo dòng trống bất kể CRLF,
    // và cập nhật `char_txt_crlf_is_one_paragraph` trong lib.rs.
    let paragraphs: Vec<String> = content
        .split("\n\n")
        .map(|para| {
            let escaped = para
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            format!(
                "<p style='margin-bottom: 1.2em;'>{}</p>",
                escaped.replace('\n', "<br/>")
            )
        })
        .collect();

    Ok(TxtOpen {
        toc: vec![ReaderTocItem {
            title: "Toàn bộ tài liệu".to_string(),
            chapter_index: 0,
            anchor: None,
        }],
        html: paragraphs.join(""),
        raw: content,
    })
}
