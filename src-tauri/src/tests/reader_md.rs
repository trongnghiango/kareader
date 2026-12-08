//! Test hợp đồng của định dạng **cuộn dọc**: markdown và txt.

use crate::*;
use super::*;
use std::fs;


#[test]
fn char_markdown_relative_image_is_served_through_book_protocol() {
    // Ghi chép có ảnh chèn cạnh tệp là cách dùng phổ biến nhất; trước đây
    // sanitizer xoá sạch `<img src="./a.png">` nên ảnh không bao giờ hiện.
    with_reader_session_slot(|| {
        let dir = std::env::temp_dir().join(format!("kareader_md_img_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("anh.png"), [0x89u8, 0x50, 0x4e, 0x47]).unwrap();
        let md = dir.join("note.md");
        fs::write(&md, "# Có ảnh\n\n![ảnh](./anh.png)\n").unwrap();

        let s = open_book_reader_blocking(md.to_string_lossy().to_string()).unwrap();
        assert!(
            s.chapter_html.contains("book://localhost/rel/"),
            "ảnh tương đối phải được phục vụ qua book://: {}",
            s.chapter_html
        );

        let req = tauri::http::Request::builder()
            .uri("book://localhost/rel/0")
            .body(Vec::new())
            .unwrap();
        let res = crate::features::reader::assets::handle(req);
        assert_eq!(res.status(), 200, "protocol phải phục vụ được ảnh tương đối");
        assert_eq!(
            res.headers().get("content-type").and_then(|v| v.to_str().ok()),
            Some("image/png"),
            "phải trả đúng MIME của ảnh"
        );
        assert_eq!(
            res.body().as_slice(),
            &[0x89u8, 0x50, 0x4e, 0x47],
            "phải trả đúng bytes của ảnh, không phải file khác"
        );

        let _ = fs::remove_file(&md);
        let _ = fs::remove_file(dir.join("anh.png"));
        let _ = fs::remove_dir(&dir);
    });
}
#[test]
fn char_markdown_image_html_keeps_an_img_element() {
    // Sanitizer từng xoá cả thẻ <img> vì scheme lạ. Test này khoá lại đúng thứ
    // UI cần: một thẻ <img> còn src trỏ vào book:// để webview tải được ảnh.
    with_reader_session_slot(|| {
        let dir = std::env::temp_dir().join(format!("kareader_md_tag_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.png"), [0x89u8, 0x50, 0x4e, 0x47]).unwrap();
        let md = dir.join("n.md");
        fs::write(&md, "![x](a.png)
").unwrap();

        let s = open_book_reader_blocking(md.to_string_lossy().to_string()).unwrap();
        assert!(s.chapter_html.contains("<img"), "mất thẻ img: {}", s.chapter_html);
        assert!(s.chapter_html.contains("book://localhost/rel/0"));

        let _ = fs::remove_dir_all(&dir);
    });
}
#[test]
fn char_markdown_image_outside_document_dir_is_refused() {
    with_reader_session_slot(|| {
        let root = std::env::temp_dir().join(format!("kareader_md_esc_{}", std::process::id()));
        let sub = root.join("docs");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&sub).unwrap();
        fs::write(root.join("secret.png"), [0x89u8, 0x50]).unwrap();
        let md = sub.join("note.md");
        fs::write(&md, "![x](../secret.png)\n").unwrap();

        let s = open_book_reader_blocking(md.to_string_lossy().to_string()).unwrap();
        assert!(
            !s.chapter_html.contains("book://localhost/rel/"),
            "không được cấp URL cho ảnh ngoài thư mục tài liệu: {}",
            s.chapter_html
        );

        let _ = fs::remove_dir_all(&root);
    });
}
#[test]
fn char_md_open_reader_contract() {
    with_reader_session_slot(|| {
    let content = "# Tiêu đề\n\nMột đoạn **đậm** và `code`.\n";
    let p = write_temp("contract.md", content);

    let s = open_book_reader_blocking(p.to_string_lossy().to_string()).unwrap();
    assert_eq!(s.format, "md");
    assert_eq!(s.title, "Tiêu đề");
    assert_eq!(s.total_chapters, 1);
    assert_eq!(s.current_chapter, 0);
    assert_eq!(s.raw_text.as_deref(), Some(content));
    assert!(s.chapter_html.contains("<strong>đậm</strong>"));
    assert!(s.chapter_html.contains("<code>code</code>"));

    let _ = fs::remove_file(&p);
    });
}
#[test]
fn char_md_toc_from_headings() {
    with_reader_session_slot(|| {
    let p = write_temp("toc.md", "# Chương A\n\n## Mục B\n\n### Mục C\n\nnội dung\n");

    let s = open_book_reader_blocking(p.to_string_lossy().to_string()).unwrap();
    assert_eq!(s.title, "Chương A");
    assert_eq!(s.toc.len(), 3);
    assert_eq!(s.toc[0].title, "Chương A");
    assert_eq!(s.toc[1].title, "• Mục B");
    assert_eq!(s.toc[2].title, "  – Mục C");
    // CHAR: mọi heading của .md trỏ về chapter 0 (chưa có phân chương thật).
    assert!(s.toc.iter().all(|i| i.chapter_index == 0));

    let _ = fs::remove_file(&p);
    });
}
#[test]
fn char_md_chapter_index_out_of_range_is_zero() {
    with_reader_session_slot(|| {
    // CHAR-BUG B7: index vượt biên âm thầm trả chương 0 thay vì lỗi.
    let p = write_temp("oob.md", "# Chỉ một chương\n\nnội dung\n");

    let ch = get_book_chapter_blocking(p.to_string_lossy().to_string(), 99).unwrap();
    assert_eq!(ch.chapter_index, 0);
    assert!(ch.html.contains("Chỉ một chương"));

    let _ = fs::remove_file(&p);
    });
}
#[test]
fn char_txt_lf_paragraphs() {
    with_reader_session_slot(|| {
    let p = write_temp("lf.txt", "đoạn 1\n\nđoạn 2\n\nđoạn 3\n");

    let s = open_book_reader_blocking(p.to_string_lossy().to_string()).unwrap();
    assert_eq!(s.format, "txt");
    assert_eq!(s.total_chapters, 1);
    assert_eq!(s.chapter_html.matches("<p ").count(), 3);
    assert!(s.raw_text.is_some());

    let _ = fs::remove_file(&p);
    });
}
#[test]
fn char_txt_crlf_is_one_paragraph() {
    with_reader_session_slot(|| {
    // CHAR-BUG B3: file CRLF (Windows) không tách được đoạn và để lọt '\r'.
    // Khi sửa bug: đổi 1 -> 2 và bỏ assert '\r'.
    let p = write_temp("crlf.txt", "đoạn 1\r\n\r\nđoạn 2\r\n");

    let s = open_book_reader_blocking(p.to_string_lossy().to_string()).unwrap();
    assert_eq!(s.chapter_html.matches("<p ").count(), 1);
    assert!(s.chapter_html.contains("\r<br/>"));

    let _ = fs::remove_file(&p);
    });
}
#[test]
fn char_txt_escapes_html() {
    with_reader_session_slot(|| {
    let p = write_temp("escape.txt", "a < b & c > d\n");

    let s = open_book_reader_blocking(p.to_string_lossy().to_string()).unwrap();
    assert!(s.chapter_html.contains("a &lt; b &amp; c &gt; d"));
    assert!(!s.chapter_html.contains("< b"));

    let _ = fs::remove_file(&p);
    });
}

#[test]
fn char_md_toc_anchors_point_at_rendered_headings() {
    // Trước khi sửa: mục lục markdown không cuộn được vì mọi mục trỏ chapter 0.
    // Nay mỗi mục mang `anchor`, và `id` của heading trong HTML phải trùng nó —
    // frontend dùng `document.getElementById(anchor)`.
    with_reader_session_slot(|| {
    let p = write_temp(
        "anchors.md",
        "# Chương A\n\n## Mục B\n\n### Mục C\n\n## Chương A\n",
    );

    let s = open_book_reader_blocking(p.to_string_lossy().to_string()).unwrap();
    let anchors: Vec<&str> = s
        .toc
        .iter()
        .map(|i| i.anchor.as_deref().unwrap_or(""))
        .collect();
    assert_eq!(anchors, vec!["chuong-a", "muc-b", "muc-c", "chuong-a-1"]);
    for anchor in anchors {
        let id_attr = format!("id=\"{anchor}\"");
        assert!(
            s.chapter_html.contains(&id_attr),
            "HTML thiếu id {anchor}: {}",
            s.chapter_html
        );
    }

    let _ = fs::remove_file(&p);
    });
}
