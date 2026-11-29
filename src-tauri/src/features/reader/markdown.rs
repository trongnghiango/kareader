//! Markdown → HTML + mục lục.
//!
//! Pure: không đọc/ghi file, không biết Tauri, không biết định dạng nào khác.
//! Đây là loại module có thể test bằng `cargo test` mà không cần fixture trên
//! đĩa — pattern để các format khác (epub/cbz/pdf) noi theo ở nhát 4.2.

use crate::shared::html::sanitize;
use crate::ReaderTocItem;
use pulldown_cmark::{html, Event, Options, Parser};

pub struct MarkdownDoc {
    pub title: String,
    pub toc: Vec<ReaderTocItem>,
    pub html: String,
}

/// `fallback_title` dùng khi tài liệu không có heading `# ` (thường là tên file).
///
/// Hành vi TOC giữ nguyên như bản gốc trong `lib.rs` (kể cả việc mọi mục đều trỏ
/// `chapter_index: 0`) để nhát tách module không đổi hành vi; xem
/// `char_md_toc_from_headings` trong `lib.rs`.
pub fn parse(fallback_title: &str, content: &str) -> MarkdownDoc {
    let mut title = fallback_title.to_string();
    let mut toc: Vec<ReaderTocItem> = Vec::new();

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("# ") {
            title = trimmed.trim_start_matches("# ").trim().to_string();
            toc.push(ReaderTocItem {
                title: title.clone(),
                chapter_index: 0,
            });
        } else if trimmed.starts_with("## ") {
            toc.push(ReaderTocItem {
                title: format!("• {}", trimmed.trim_start_matches("## ").trim()),
                chapter_index: 0,
            });
        } else if trimmed.starts_with("### ") {
            toc.push(ReaderTocItem {
                title: format!("  – {}", trimmed.trim_start_matches("### ").trim()),
                chapter_index: 0,
            });
        }
    }

    if toc.is_empty() {
        toc.push(ReaderTocItem {
            title: title.clone(),
            chapter_index: 0,
        });
    }

    MarkdownDoc {
        title,
        toc,
        html: render_html(content),
    }
}

/// Markdown → HTML. Dùng chung cho reader và export EPUB nên `pub`.
pub fn render_html(content: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(content, options).map(|event| match event {
        Event::SoftBreak => Event::HardBreak,
        other => other,
    });

    let mut out = String::new();
    html::push_html(&mut out, parser);
    // Markdown cho phép HTML thô; lọc trước khi đưa vào webview.
    sanitize(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_falls_back_to_filename_without_h1() {
        let doc = parse("ghi-chep.md", "chỉ có chữ\n");
        assert_eq!(doc.title, "ghi-chep.md");
        assert_eq!(doc.toc.len(), 1);
        assert_eq!(doc.toc[0].title, "ghi-chep.md");
    }

    #[test]
    fn toc_keeps_heading_prefixes() {
        let doc = parse("x.md", "# A\n## B\n### C\n");
        assert_eq!(doc.title, "A");
        assert_eq!(
            doc.toc.iter().map(|i| i.title.as_str()).collect::<Vec<_>>(),
            vec!["A", "• B", "  – C"]
        );
    }

    #[test]
    fn render_html_keeps_soft_break_as_hard_break() {
        // ammonia chuẩn hoá <br /> thành <br>, nên chỉ cần kiểm có thẻ ngắt dòng.
        let html = render_html("dòng 1\ndòng 2\n");
        assert!(html.contains("<br"), "got: {html}");
    }
}
