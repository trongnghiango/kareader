//! Markdown → HTML + mục lục.
//!
//! Pure: không đọc/ghi file, không biết Tauri, không biết định dạng nào khác.
//! Đây là loại module có thể test bằng `cargo test` mà không cần fixture trên
//! đĩa — pattern để các format khác (epub/cbz/pdf) noi theo ở nhát 4.2.

use crate::shared::html::sanitize;
use crate::ReaderTocItem;
use pulldown_cmark::{html, CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::collections::HashSet;

pub struct MarkdownDoc {
    pub title: String,
    pub toc: Vec<ReaderTocItem>,
    pub html: String,
}

/// Một heading lấy từ cây cú pháp, không phải từ việc quét dòng.
#[derive(Debug, PartialEq)]
struct Heading {
    level: usize,
    text: String,
}

fn options() -> Options {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options
}

/// `fallback_title` dùng khi tài liệu không có heading `# ` (thường là tên file).
///
/// Mỗi mục mục lục mang `anchor` trùng `id` của heading trong HTML, nên bấm vào
/// mục nào là cuộn tới đúng mục đó. `chapter_index` giữ nguyên 0: .md là một
/// khối nội dung duy nhất, chuyển "chương" không có nghĩa ở đây.
pub fn parse(fallback_title: &str, content: &str) -> MarkdownDoc {
    let (headings, anchors) = headings_with_anchors(content);
    let mut title = fallback_title.to_string();
    let mut toc: Vec<ReaderTocItem> = Vec::new();

    for (heading, anchor) in headings.iter().zip(&anchors) {
        let entry = match heading.level {
            1 => {
                title = heading.text.clone();
                Some(heading.text.clone())
            }
            2 => Some(format!("• {}", heading.text)),
            3 => Some(format!("  – {}", heading.text)),
            _ => None,
        };
        if let Some(t) = entry {
            toc.push(ReaderTocItem {
                title: t,
                chapter_index: 0,
                anchor: Some(anchor.clone()),
            });
        }
    }

    if toc.is_empty() {
        toc.push(ReaderTocItem {
            title: title.clone(),
            chapter_index: 0,
            anchor: None,
        });
    }

    MarkdownDoc {
        title,
        toc,
        html: render_html_with_anchors(content, &anchors),
    }
}

/// Heading + anchor của từng heading, cùng thứ tự xuất hiện.
///
/// Slug được cấp cho MỌI heading (kể cả h4–h6): chúng vẫn có `id` trong HTML,
/// chỉ không lên mục lục.
fn headings_with_anchors(content: &str) -> (Vec<Heading>, Vec<String>) {
    let headings = collect_headings(content);
    let mut used: HashSet<String> = HashSet::new();
    let anchors = headings
        .iter()
        .map(|h| unique_slug(&slugify(&h.text), &mut used))
        .collect();
    (headings, anchors)
}

/// Gom heading từ cây cú pháp, theo đúng thứ tự xuất hiện.
///
/// Quét theo event (không quét dòng) để `#` trong khối code hay heading kiểu
/// setext không sinh ra mục lục giả — và để thứ tự khớp tuyệt đối với HTML.
fn collect_headings(content: &str) -> Vec<Heading> {
    let mut out = Vec::new();
    let mut current: Option<Heading> = None;
    for event in Parser::new_ext(content, options()) {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                current = Some(Heading {
                    level: heading_level(level),
                    text: String::new(),
                });
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(done) = current.take() {
                    out.push(done);
                }
            }
            Event::Text(t) | Event::Code(t) | Event::Html(t) => {
                if let Some(heading) = current.as_mut() {
                    heading.text.push_str(&t);
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                if let Some(heading) = current.as_mut() {
                    heading.text.push(' ');
                }
            }
            _ => {}
        }
    }
    out
}

fn heading_level(level: HeadingLevel) -> usize {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn render_html_with_anchors(content: &str, anchors: &[String]) -> String {
    let mut next = 0usize;
    let parser = Parser::new_ext(content, options()).map(|event| match event {
        Event::SoftBreak => Event::HardBreak,
        Event::Start(Tag::Heading { level, .. }) => {
            let id = anchors.get(next).cloned();
            next += 1;
            Event::Start(Tag::Heading {
                level,
                id: id.map(CowStr::from),
                classes: Vec::new(),
                attrs: Vec::new(),
            })
        }
        other => other,
    });

    let mut out = String::new();
    html::push_html(&mut out, parser);
    // Markdown cho phép HTML thô; lọc trước khi đưa vào webview.
    sanitize(&out)
}

/// Bỏ dấu tiếng Việt, lowercase, gom mọi thứ không phải chữ/số thành `-`.
///
/// Bảng dấu của chữ Quốc ngữ là hữu hạn nên tự viết bảng thay vì thêm crate
/// (`unicode-normalization` không có trong registry của sandbox, và NFD không
/// tách được `đ`).
fn slugify(text: &str) -> String {
    let mut out = String::new();
    let mut pending_dash = false;
    for c in text.to_lowercase().chars() {
        let folded = fold_char(c);
        if folded.is_alphanumeric() {
            if pending_dash && !out.is_empty() {
                out.push('-');
            }
            pending_dash = false;
            out.push(folded);
        } else {
            pending_dash = true;
        }
    }
    if out.is_empty() {
        // Heading chỉ có emoji/ký hiệu. Vẫn cần một id; hậu tố lo phần trùng.
        "heading".to_string()
    } else {
        out
    }
}

fn fold_char(c: char) -> char {
    match c {
        'a' | 'à' | 'á' | 'ạ' | 'ả' | 'ã' | 'â' | 'ầ' | 'ấ' | 'ậ' | 'ẩ' | 'ẫ' | 'ă' | 'ằ' | 'ắ'
        | 'ặ' | 'ẳ' | 'ẵ' => 'a',
        'e' | 'è' | 'é' | 'ẹ' | 'ẻ' | 'ẽ' | 'ê' | 'ề' | 'ế' | 'ệ' | 'ể' | 'ễ' => 'e',
        'i' | 'ì' | 'í' | 'ị' | 'ỉ' | 'ĩ' => 'i',
        'o' | 'ò' | 'ó' | 'ọ' | 'ỏ' | 'õ' | 'ô' | 'ồ' | 'ố' | 'ộ' | 'ổ' | 'ỗ' | 'ơ' | 'ờ' | 'ớ'
        | 'ợ' | 'ở' | 'ỡ' => 'o',
        'u' | 'ù' | 'ú' | 'ụ' | 'ủ' | 'ũ' | 'ư' | 'ừ' | 'ứ' | 'ự' | 'ử' | 'ữ' => 'u',
        'y' | 'ỳ' | 'ý' | 'ỵ' | 'ỷ' | 'ỹ' => 'y',
        'd' | 'đ' => 'd',
        other => other,
    }
}

/// Slug chưa dùng thì giữ nguyên, đã dùng thì thêm `-1`, `-2`, ...
fn unique_slug(base: &str, used: &mut HashSet<String>) -> String {
    if used.insert(base.to_string()) {
        return base.to_string();
    }
    let mut n = 1usize;
    loop {
        let candidate = format!("{base}-{n}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        n += 1;
    }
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
        assert_eq!(doc.toc[0].anchor, None);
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
    fn distinct_headings_get_distinct_slugs() {
        // Trước khi sửa: mọi mục trong mục lục đều là chapter_index: 0 nên bấm
        // vào đâu cũng nhảy về đầu tài liệu. Hai heading khác nhau phải ra hai
        // slug khác nhau.
        let doc = parse("x.md", "# Chương Một\n\n## Chương Hai\n");
        let anchors: Vec<&str> = doc
            .toc
            .iter()
            .map(|i| i.anchor.as_deref().expect("heading phải có anchor"))
            .collect();
        assert_eq!(anchors, vec!["chuong-mot", "chuong-hai"]);
    }

    #[test]
    fn duplicate_headings_get_numbered_suffixes() {
        // Hai heading trùng tên trong một tài liệu là chuyện thường ("Ghi chú"
        // xuất hiện ở nhiều mục); trùng id thì getElementById luôn nhảy về mục
        // đầu tiên.
        let doc = parse("x.md", "## Ghi chú\n\n## Ghi chú\n\n## Ghi chú\n");
        let anchors: Vec<&str> = doc
            .toc
            .iter()
            .map(|i| i.anchor.as_deref().unwrap_or(""))
            .collect();
        assert_eq!(anchors, vec!["ghi-chu", "ghi-chu-1", "ghi-chu-2"]);
    }

    #[test]
    fn vietnamese_diacritics_are_stripped_from_slugs() {
        // Slug có dấu thì id trong HTML và anchor trong mục lục vẫn khớp nhau,
        // nhưng URL/định danh dễ vỡ và không đọc được. Bỏ dấu là chỗ dễ sai
        // nhất (đ/Đ không tách được bằng NFD).
        let doc = parse("x.md", "# Đường về nhà\n\n## Ấn tượng đầu\n");
        let anchors: Vec<&str> = doc
            .toc
            .iter()
            .map(|i| i.anchor.as_deref().unwrap_or(""))
            .collect();
        assert_eq!(anchors, vec!["duong-ve-nha", "an-tuong-dau"]);
    }

    #[test]
    fn numerals_survive_and_punctuation_collapses() {
        let doc = parse("x.md", "## Chương 2: Bắt đầu!\n",);
        assert_eq!(doc.toc[0].anchor.as_deref(), Some("chuong-2-bat-dau"));
    }

    #[test]
    fn html_headings_carry_the_same_ids_as_the_toc() {
        // Hợp đồng giữa hai nửa của tính năng: mục lục cuộn tới
        // getElementById(anchor), nên id trong HTML phải trùng anchor.
        let doc = parse("x.md", "# Mở đầu\n\ntext\n\n## Mở đầu\n\nmore\n");
        assert!(
            doc.html.contains(r#"<h1 id="mo-dau">"#),
            "heading phải có id trùng anchor: {}",
            doc.html
        );
        assert!(
            doc.html.contains(r#"<h2 id="mo-dau-1">"#),
            "heading trùng tên phải có hậu tố: {}",
            doc.html
        );
    }

    #[test]
    fn hash_inside_a_code_block_is_not_a_heading() {
        // Quét theo dòng cũ bắt cả "# " trong khối code thành mục lục giả.
        let doc = parse("x.md", "```\n# không phải heading\n```\n");
        assert_eq!(doc.toc.len(), 1);
        assert_eq!(doc.toc[0].anchor, None);
    }

    #[test]
    fn render_html_keeps_soft_break_as_hard_break() {
        // ammonia chuẩn hoá <br /> thành <br>, nên chỉ cần kiểm có thẻ ngắt dòng.
        let html = parse("x.md", "dòng 1\ndòng 2\n").html;
        assert!(html.contains("<br"), "got: {html}");
    }
}
