//! Đóng gói Markdown thành EPUB.
//!
//! Chuyển từ `lib.rs` (141 dòng, chiếm phần lớn hàm dài nhất của crate).
//! Template XHTML + CSS vẫn nằm inline trong `format!` — bước tiếp theo là đưa
//! ra `templates/` như đã làm với script cài KUAL.

use epub_builder::{EpubBuilder, EpubContent, ReferenceType, ZipLibrary};
use pulldown_cmark::{html, Event, Options, Parser};
use std::fs::{self, File};
use std::path::PathBuf;

pub fn export(
    title: String,
    author: String,
    markdown_content: String,
    save_path: Option<String>,
    library_dir: PathBuf,
) -> Result<String, String> {
    let _ = fs::create_dir_all(&library_dir);

    let clean_title = if title.trim().is_empty() { "Untitled" } else { title.trim() };
    let clean_author = if author.trim().is_empty() { "Ka" } else { author.trim() };

    let output_file = match save_path {
        Some(p) => PathBuf::from(p),
        None => {
            let safe_title = clean_title.replace(|c: char| !c.is_alphanumeric() && c != ' ' && c != '-', "_");
            library_dir.join(format!("{}.epub", safe_title))
        }
    };

    let zip = ZipLibrary::new().map_err(|e| format!("{:?}", e))?;
    let mut builder = EpubBuilder::new(zip)
        .map_err(|e| format!("Failed to create epub builder: {:?}", e))?;

    builder.metadata("author", clean_author).map_err(|e| e.to_string())?;
    builder.metadata("title", clean_title).map_err(|e| e.to_string())?;

    // Parse Markdown to standard XHTML with pulldown-cmark
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);

    // Convert soft line breaks into hard line breaks (<br/>) so single newlines are preserved
    let parser = Parser::new_ext(&markdown_content, options).map(|event| match event {
        Event::SoftBreak => Event::HardBreak,
        _ => event,
    });

    let mut body_html = String::new();
    html::push_html(&mut body_html, parser);

    let full_xhtml = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml">
<head>
    <title>{}</title>
    <style>
        body {{
            font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", sans-serif;
            line-height: 1.7;
            margin: 4% 5%;
            color: #111;
        }}
        h1, h2, h3, h4, h5, h6 {{
            line-height: 1.3;
            margin-top: 1.5em;
            margin-bottom: 0.5em;
            font-weight: bold;
        }}
        h1 {{ font-size: 1.8em; border-bottom: 1px solid #ddd; padding-bottom: 0.3em; }}
        h2 {{ font-size: 1.4em; border-bottom: 1px solid #eee; padding-bottom: 0.2em; }}
        h3 {{ font-size: 1.2em; }}
        p {{
            margin: 0.8em 0;
            text-align: justify;
        }}
        ul, ol {{
            margin: 0.8em 0;
            padding-left: 1.8em;
        }}
        li {{
            margin: 0.3em 0;
        }}
        blockquote {{
            margin: 1.2em 0;
            padding: 0.6em 1.2em;
            border-left: 4px solid #509475;
            background-color: #f7f9f8;
            color: #444;
            font-style: italic;
        }}
        pre {{
            background-color: #f4f4f4;
            padding: 0.8em;
            border-radius: 4px;
            overflow-x: auto;
            font-size: 0.9em;
        }}
        code {{
            font-family: monospace;
            background-color: #f0f0f0;
            padding: 0.2em 0.4em;
            border-radius: 3px;
            font-size: 0.9em;
        }}
        pre code {{
            background-color: transparent;
            padding: 0;
        }}
        table {{
            border-collapse: collapse;
            width: 100%;
            margin: 1em 0;
        }}
        th, td {{
            border: 1px solid #ddd;
            padding: 8px;
            text-align: left;
        }}
        th {{
            background-color: #f2f2f2;
        }}
        hr {{
            border: none;
            border-top: 1px solid #ddd;
            margin: 2em 0;
        }}
    </style>
</head>
<body>
    {}
</body>
</html>"#,
        clean_title, body_html
    );

    builder.add_content(
        EpubContent::new("chapter_1.xhtml", full_xhtml.as_bytes())
            .title(clean_title)
            .reftype(ReferenceType::Text),
    ).map_err(|e| e.to_string())?;

    let mut out_file = File::create(&output_file).map_err(|e| e.to_string())?;
    builder.generate(&mut out_file).map_err(|e| format!("Failed to generate EPUB: {:?}", e))?;

    Ok(output_file.to_string_lossy().to_string())
}
