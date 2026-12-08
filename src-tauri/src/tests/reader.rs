//! Test hợp đồng của reader: md, txt, epub, cbz, pdf.

use crate::*;
use super::*;
use std::fs;
use std::fs::File;
use std::io::Write;

#[test]
fn test_epub_reader() {
    if let Some(path) = resolve_test_file("Ghi chép mới.epub") {
        let res = open_book_reader_blocking(path.clone());
        assert!(res.is_ok(), "Failed to open epub: {:?}", res.err());
        let session = res.unwrap();
        println!("Title: {}", session.title);
        println!("Chapters: {}", session.total_chapters);
        println!("TOC: {:?}", session.toc);

        // CHAR-BUG B7: index vượt biên rơi về chương 0 thay vì lỗi.
        let oob = get_book_chapter_blocking(path, 99_999).unwrap();
        assert_eq!(oob.chapter_index, 0);
    }
}

#[test]
fn test_pdf_reader() {
    if let Some(path) = resolve_test_file("3D LAB_HOP DONG GIA CONG NGUYEN NGOC PHONG.pdf") {
        let res = open_book_reader_blocking(path.clone());
        assert!(res.is_ok(), "Failed to open pdf: {:?}", res.err());
        let session = res.unwrap();
        println!("PDF Title: {}", session.title);
        println!("PDF Total Pages: {}", session.total_chapters);
        assert!(session.total_chapters >= 1);
        assert_eq!(session.format, "pdf");
        assert!(
            session.chapter_html.contains("book://localhost/pdf/1"),
            "ảnh PDF phải phục vụ qua custom protocol: {}",
            session.chapter_html
        );

        let ch2 = get_book_chapter_blocking(path, 1).unwrap();
        assert_eq!(ch2.chapter_index, 1);
        assert!(ch2.html.contains("book://localhost/pdf/2"));

        // Trang đã render phải nằm trong cache để lần sau không chạy pdftoppm lại.
        let cached_pages = fs::read_dir(crate::shared::cache::dir())
            .map(|d| {
                d.filter_map(|e| e.ok())
                    .filter(|e| e.file_name().to_string_lossy().starts_with("page-"))
                    .count()
            })
            .unwrap_or(0);
        assert!(cached_pages >= 1, "phải có ít nhất 1 trang PDF trong cache");
    }
}

#[test]
fn test_txt_reader() {
    let path_opt = resolve_test_file("chat-Nguyên Nhân Sâu Xa Của Tai Biến Theo Các Góc Nhìn.txt");
    let path = path_opt.unwrap_or_else(|| "/home/ka/Books/chat-Nguyên Nhân Sâu Xa Của Tai Biến Theo Các Góc Nhìn.txt".to_string());
    if Path::new(&path).exists() {
        let res = open_book_reader_blocking(path);
        assert!(res.is_ok(), "Failed to open txt: {:?}", res.err());
        let session = res.unwrap();
        println!("Title: {}", session.title);
        println!("HTML len: {}", session.chapter_html.len());
    }
}

#[test]
fn test_cbz_reader() {
    let test_cbz_path = "/tmp/test_comic.cbz";
    {
        let file = File::create(test_cbz_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::FileOptions::default();

        // Page 1 (valid 1x1 transparent png)
        zip.start_file("001.png", options).unwrap();
        let png_bytes = [
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00,
            0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78,
            0x9C, 0x63, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00,
            0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
        ];
        zip.write_all(&png_bytes).unwrap();

        // Page 2
        zip.start_file("002.png", options).unwrap();
        zip.write_all(&png_bytes).unwrap();

        zip.finish().unwrap();
    }

    let session = open_book_reader_blocking(test_cbz_path.to_string()).unwrap();
    assert_eq!(session.total_chapters, 2);
    assert_eq!(session.format, "cbz");

    let ch2 = get_book_chapter_blocking(test_cbz_path.to_string(), 1).unwrap();
    assert_eq!(ch2.chapter_index, 1);
    assert!(
        ch2.html.contains(r#"<img src="book://localhost/cbz/1""#),
        "ảnh CBZ phải phục vụ qua custom protocol: {}",
        ch2.html
    );

    // Protocol phải trả đúng bytes + MIME cho trang đang mở.
    let req = tauri::http::Request::builder()
        .uri("book://localhost/cbz/0")
        .body(Vec::new())
        .unwrap();
    let res = crate::features::reader::assets::handle(req);
    assert_eq!(res.status(), 200, "protocol phải trả 200 cho trang 0");
    assert_eq!(
        res.headers().get("content-type").and_then(|v| v.to_str().ok()),
        Some("image/png")
    );
    assert!(!res.body().is_empty(), "trang ảnh không được rỗng");

    // Trang ngoài phạm vi phải 404 chứ không panic / không đọc bừa.
    let req = tauri::http::Request::builder()
        .uri("book://localhost/cbz/999")
        .body(Vec::new())
        .unwrap();
    assert_eq!(crate::features::reader::assets::handle(req).status(), 404);

    // CHAR-BUG B7: trang vượt biên rơi về trang 0.
    let oob = get_book_chapter_blocking(test_cbz_path.to_string(), 99).unwrap();
    assert_eq!(oob.chapter_index, 0);

    let _ = fs::remove_file(test_cbz_path);
}

#[test]
fn char_md_open_reader_contract() {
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
}

#[test]
fn char_md_toc_from_headings() {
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
}

#[test]
fn char_md_chapter_index_out_of_range_is_zero() {
    // CHAR-BUG B7: index vượt biên âm thầm trả chương 0 thay vì lỗi.
    let p = write_temp("oob.md", "# Chỉ một chương\n\nnội dung\n");

    let ch = get_book_chapter_blocking(p.to_string_lossy().to_string(), 99).unwrap();
    assert_eq!(ch.chapter_index, 0);
    assert!(ch.html.contains("Chỉ một chương"));

    let _ = fs::remove_file(&p);
}

#[test]
fn char_txt_lf_paragraphs() {
    let p = write_temp("lf.txt", "đoạn 1\n\nđoạn 2\n\nđoạn 3\n");

    let s = open_book_reader_blocking(p.to_string_lossy().to_string()).unwrap();
    assert_eq!(s.format, "txt");
    assert_eq!(s.total_chapters, 1);
    assert_eq!(s.chapter_html.matches("<p ").count(), 3);
    assert!(s.raw_text.is_some());

    let _ = fs::remove_file(&p);
}

#[test]
fn char_txt_crlf_is_one_paragraph() {
    // CHAR-BUG B3: file CRLF (Windows) không tách được đoạn và để lọt '\r'.
    // Khi sửa bug: đổi 1 -> 2 và bỏ assert '\r'.
    let p = write_temp("crlf.txt", "đoạn 1\r\n\r\nđoạn 2\r\n");

    let s = open_book_reader_blocking(p.to_string_lossy().to_string()).unwrap();
    assert_eq!(s.chapter_html.matches("<p ").count(), 1);
    assert!(s.chapter_html.contains("\r<br/>"));

    let _ = fs::remove_file(&p);
}

#[test]
fn char_txt_escapes_html() {
    let p = write_temp("escape.txt", "a < b & c > d\n");

    let s = open_book_reader_blocking(p.to_string_lossy().to_string()).unwrap();
    assert!(s.chapter_html.contains("a &lt; b &amp; c &gt; d"));
    assert!(!s.chapter_html.contains("< b"));

    let _ = fs::remove_file(&p);
}

#[test]
fn char_extract_xml_tag() {
    assert_eq!(
        crate::features::kual::package::extract_xml_tag("<information><name>Ext</name></information>", "name").as_deref(),
        Some("Ext")
    );
    assert_eq!(
        crate::features::kual::package::extract_xml_tag(r#"<name lang="vi">Có thuộc tính</name>"#, "name").as_deref(),
        Some("Có thuộc tính")
    );
    assert_eq!(crate::features::kual::package::extract_xml_tag("<information></information>", "name"), None);
}

#[test]
fn char_export_epub_uses_the_requested_path() {
    // Khoá phía Rust của bug B1: hàm phải ghi đúng đường dẫn được yêu cầu và
    // trả về chính đường dẫn đó, không rơi về thư mục thư viện.
    let out = std::env::temp_dir().join(format!(
        "kareader_export_{}.epub",
        std::process::id()
    ));
    let _ = fs::remove_file(&out);

    let written = crate::features::documents::epub_export::export(
        "Tiêu đề kiểm thử".to_string(),
        "Ka".to_string(),
        "# Tiêu đề kiểm thử\n\nNội dung **đậm**.\n\n- một\n- hai\n".to_string(),
        Some(out.to_string_lossy().to_string()),
        std::env::temp_dir(),
    )
    .expect("export epub");

    assert_eq!(
        PathBuf::from(&written),
        out,
        "export phải ghi đúng đường dẫn được yêu cầu"
    );

    let bytes = fs::read(&out).expect("đọc lại epub vừa ghi");
    assert!(bytes.len() > 200, "epub quá nhỏ: {} bytes", bytes.len());

    let archive =
        zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("epub phải là zip hợp lệ");
    let names: Vec<String> = archive.file_names().map(|s| s.to_string()).collect();
    assert!(
        names.iter().any(|n| n == "mimetype"),
        "thiếu mimetype: {:?}",
        names
    );
    assert!(
        names.iter().any(|n| n == "META-INF/container.xml"),
        "thiếu container.xml: {:?}",
        names
    );
    assert!(
        names.iter().any(|n| n.ends_with(".opf")),
        "thiếu OPF: {:?}",
        names
    );

    let _ = fs::remove_file(&out);
}

#[test]
fn char_save_and_read_roundtrip() {
    let p = std::env::temp_dir().join(format!("kareader_rt_{}.md", std::process::id()));
    let content = "# Tiêu đề\n\nnội dung tiếng Việt có dấu\n";

    let returned = crate::features::documents::io::write(
        p.to_string_lossy().to_string(),
        content.to_string(),
    )
    .expect("ghi file");
    assert_eq!(returned, p.to_string_lossy());

    let back = crate::features::documents::io::read(p.to_string_lossy().to_string()).expect("đọc lại");
    assert_eq!(back, content);

    let missing = crate::features::documents::io::read(
        std::env::temp_dir()
            .join("kareader_khong_ton_tai.md")
            .to_string_lossy()
            .to_string(),
    );
    assert!(missing.is_err());
    assert!(missing.unwrap_err().contains("không tồn tại"));

    let _ = fs::remove_file(&p);
}
