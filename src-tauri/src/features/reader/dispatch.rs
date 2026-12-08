//! Cửa duy nhất để mở sách và lấy một chương/trang.
//!
//! Trước đây chuỗi `if ext == "epub" … else if cbz … else txt` nằm **hai lần**
//! trong `lib.rs` và nhánh cuối là `else` nên mọi đuôi lạ đều bị đọc như txt.
//! Giờ chỉ còn một bảng (`formats.rs`) và một hàm áp bảng — thêm định dạng là
//! thêm một dòng dữ liệu.

use super::{cbz, epub, formats, markdown, pdf, txt};
use crate::features::reader::formats::Viewer;
use crate::{ReaderChapter, ReaderSession};
use std::path::Path;

/// Mở tài liệu và trả phiên đọc đầu tiên.
///
/// Trả lỗi có chủ đích cho đuôi không đọc được thay vì rơi về txt.
pub fn open(path: &str) -> Result<ReaderSession, String> {
    let p = Path::new(path);
    if !p.exists() {
        return Err(format!("Tệp không tồn tại: {}", path));
    }
    let spec = formats::spec_for_path(p).ok_or_else(|| {
        format!(
            "Định dạng không được hỗ trợ: {}",
            p.extension().and_then(|s| s.to_str()).unwrap_or("(không có đuôi)")
        )
    })?;
    if spec.viewer == Viewer::Unsupported {
        return Err(format!(
            "Chưa đọc được .{} — hãy chuyển sang EPUB hoặc PDF",
            spec.ext
        ));
    }

    let filename = p
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    match spec.ext {
        "epub" => {
            let book = epub::open(p, &filename)?;
            Ok(ReaderSession {
                path: path.to_string(),
                filename,
                title: book.title,
                author: book.author,
                format: spec.ext.to_string(),
                total_chapters: book.total_chapters,
                current_chapter: 0,
                toc: book.toc,
                chapter_html: book.first_chapter_html,
                page_src: None,
                raw_text: None,
            })
        }
        "cbz" => {
            let book = cbz::open(p)?;
            Ok(ReaderSession {
                path: path.to_string(),
                filename: filename.clone(),
                title: filename,
                author: "Manga / Truyện tranh".to_string(),
                format: spec.ext.to_string(),
                total_chapters: book.total_pages,
                current_chapter: 0,
                toc: book.toc,
                chapter_html: String::new(),
                page_src: Some(book.first_page_src),
                raw_text: None,
            })
        }
        "pdf" => {
            let book = pdf::open(p)?;
            Ok(ReaderSession {
                path: path.to_string(),
                filename,
                title: book.title,
                author: book.author,
                format: spec.ext.to_string(),
                total_chapters: book.total_pages,
                current_chapter: 0,
                toc: book.toc,
                chapter_html: String::new(),
                page_src: Some(book.first_page_src),
                raw_text: None,
            })
        }
        "md" | "markdown" => {
            let content = std::fs::read_to_string(p).map_err(|e| e.to_string())?;
            let doc = markdown::parse(&filename, &content);
            // Ảnh tương đối (`![](./a.png)`) resolve theo thư mục của chính tệp .md.
            // Bảng chỉ số nằm trong phiên đọc, nên mở tài liệu khác là bảng cũ
            // biến mất cùng phiên — không có chỉ số nào sống lâu hơn tài liệu.
            let doc_dir = p.parent().unwrap_or_else(|| std::path::Path::new("."));
            let rewritten = super::md_assets::rewrite(&doc.html, doc_dir);
            super::session::store_md(rewritten.files);
            Ok(ReaderSession {
                path: path.to_string(),
                filename,
                title: doc.title,
                author: "Tài liệu Markdown".to_string(),
                format: spec.ext.to_string(),
                total_chapters: 1,
                current_chapter: 0,
                toc: doc.toc,
                chapter_html: rewritten.html,
                page_src: None,
                raw_text: Some(content),
            })
        }
        _ => {
            let doc = txt::open(p)?;
            Ok(ReaderSession {
                path: path.to_string(),
                filename: filename.clone(),
                title: filename,
                author: "Tài liệu văn bản".to_string(),
                format: spec.ext.to_string(),
                total_chapters: 1,
                current_chapter: 0,
                toc: doc.toc,
                chapter_html: doc.html,
                page_src: None,
                raw_text: Some(doc.raw),
            })
        }
    }
}

/// Lấy chương/trang thứ `index` của tài liệu đang mở.
pub fn chapter(path: &str, index: usize) -> Result<ReaderChapter, String> {
    let p = Path::new(path);
    if !p.exists() {
        return Err(format!("Tệp không tồn tại: {}", path));
    }
    let spec = formats::spec_for_path(p).ok_or_else(|| {
        format!(
            "Định dạng không được hỗ trợ: {}",
            p.extension().and_then(|s| s.to_str()).unwrap_or("(không có đuôi)")
        )
    })?;

    match spec.ext {
        "epub" => epub::chapter(p, index),
        "cbz" => cbz::chapter(p, index).map(|mut c| {
            c.page_src = Some(cbz::page_src(c.chapter_index));
            c
        }),
        // PDF đánh số trang từ 1 trong URL.
        "pdf" => pdf::chapter(p, index).map(|mut c| {
            c.page_src = Some(pdf::page_src(c.chapter_index + 1));
            c
        }),
        // md/txt: toàn bộ tài liệu là một "chương" duy nhất.
        "md" | "markdown" | "txt" => open(path).map(|s| ReaderChapter {
            chapter_index: 0,
            title: s.title,
            html: s.chapter_html,
            page_src: None,
        }),
        other => Err(format!("Chưa đọc được .{}", other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp_file(name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("kareader_fmt_{}_{}", std::process::id(), name));
        let mut f = std::fs::File::create(&p).unwrap();
        f.write_all(bytes).unwrap();
        p
    }

    #[test]
    fn unknown_extension_is_an_error_not_a_txt_fallback() {
        let p = temp_file("x.docx", b"hello");
        let err = open(p.to_string_lossy().as_ref()).unwrap_err();
        assert!(err.contains("không được hỗ trợ"), "lỗi phải nói rõ: {err}");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn mobi_is_refused_with_a_direction() {
        let p = temp_file("x.mobi", b"book");
        let err = open(p.to_string_lossy().as_ref()).unwrap_err();
        assert!(err.contains("Chưa đọc được .mobi"), "lỗi phải có hướng dẫn: {err}");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn missing_file_is_reported_before_format() {
        let err = open("/tmp/kareader_khong_ton_tai_xyz.md").unwrap_err();
        assert!(err.contains("không tồn tại"));
    }

    #[test]
    fn markdown_alias_opens_as_flow() {
        let p = temp_file("note.markdown", "# Tiêu đề\n\nnội dung\n".as_bytes());
        let s = open(p.to_string_lossy().as_ref()).unwrap();
        assert_eq!(s.format, "markdown");
        assert!(s.chapter_html.contains("Tiêu đề"));
        let _ = std::fs::remove_file(&p);
    }
}