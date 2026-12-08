//! Test hợp đồng của định dạng **phân trang**: epub, pdf, cbz.

use crate::*;
use super::*;
use std::fs;
use std::fs::File;
use std::io::Write;


#[test]
fn test_epub_reader() {
    with_reader_session_slot(|| {
    if let Some(path) = resolve_test_file("Ghi chép mới.epub") {
        let res = open_book_reader_blocking(path.clone());
        assert!(res.is_ok(), "Failed to open epub: {:?}", res.err());
        let session = res.unwrap();
        println!("Title: {}", session.title);
        println!("Chapters: {}", session.total_chapters);
        println!("TOC: {:?}", session.toc);

        // CHAR-BUG B7: index vượt biên rơi về chương 0 thay vì lỗi.
        // Sau khi sửa B7: kẹp về chương cuối, không quay về chương 0.
        let oob = get_book_chapter_blocking(path, 99_999).unwrap();
        assert_eq!(oob.chapter_index, session.total_chapters - 1);
    }
    });
}
#[test]
fn test_pdf_reader() {
    with_reader_session_slot(|| {
    if let Some(path) = resolve_test_file("3D LAB_HOP DONG GIA CONG NGUYEN NGOC PHONG.pdf") {
        let res = open_book_reader_blocking(path.clone());
        assert!(res.is_ok(), "Failed to open pdf: {:?}", res.err());
        let session = res.unwrap();
        println!("PDF Title: {}", session.title);
        println!("PDF Total Pages: {}", session.total_chapters);
        assert!(session.total_chapters >= 1);
        assert_eq!(session.format, "pdf");
        assert_eq!(
            session.page_src.as_deref(),
            Some("book://localhost/pdf/1"),
            "PDF phải trả URL trang qua custom protocol, không nhét HTML"
        );
        assert!(
            session.chapter_html.is_empty(),
            "định dạng paged không dùng chapter_html"
        );

        let ch2 = get_book_chapter_blocking(path, 1).unwrap();
        assert_eq!(ch2.chapter_index, 1);
        assert!(
            ch2.html.is_empty(),
            "trang PDF không còn dựng HTML; frontend đọc page_src của phiên"
        );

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
    });
}
#[test]
fn test_txt_reader() {
    with_reader_session_slot(|| {
    let path_opt = resolve_test_file("chat-Nguyên Nhân Sâu Xa Của Tai Biến Theo Các Góc Nhìn.txt");
    let path = path_opt.unwrap_or_else(|| "/home/ka/Books/chat-Nguyên Nhân Sâu Xa Của Tai Biến Theo Các Góc Nhìn.txt".to_string());
    if Path::new(&path).exists() {
        let res = open_book_reader_blocking(path);
        assert!(res.is_ok(), "Failed to open txt: {:?}", res.err());
        let session = res.unwrap();
        println!("Title: {}", session.title);
        println!("HTML len: {}", session.chapter_html.len());
    }
    });
}
#[test]
fn test_cbz_reader() {
    with_reader_session_slot(|| {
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
        ch2.html.is_empty(),
        "trang CBZ không còn dựng HTML; frontend dùng book://localhost/cbz/<n>"
    );
    assert_eq!(
        crate::features::reader::cbz::page_src(1),
        "book://localhost/cbz/1"
    );
    assert_eq!(
        session.page_src.as_deref(),
        Some("book://localhost/cbz/0"),
        "phiên CBZ phải trả URL trang đầu"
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

    // B7 đã sửa: trang vượt biên **kẹp về trang cuối**, không nhảy về bìa.
    // (Bản cũ trả 0, nên bấm "Trang kế" ở trang cuối là quay lại bìa.)
    let last = get_book_chapter_blocking(test_cbz_path.to_string(), 10_000).unwrap();
    assert_eq!(last.chapter_index, 1, "CBZ test có 2 trang -> kẹp về index 1");

    let _ = fs::remove_file(test_cbz_path);
    });
}
#[test]
fn char_paged_src_numbering_is_per_format() {
    // CBZ đếm trang từ 0, PDF đếm từ 1. Frontend KHÔNG được tự đoán: nó dùng
    // `page_src` do Rust trả, nếu không sẽ lệch một trang ở đúng một trong hai.
    with_reader_session_slot(|| {
    if let Some(path) = resolve_test_file("Sam and Lucky 1 - The Perfect Pet.cbz") {
        let ch0 = get_book_chapter_blocking(path.clone(), 0).unwrap();
        assert_eq!(ch0.page_src.as_deref(), Some("book://localhost/cbz/0"));
        let ch1 = get_book_chapter_blocking(path, 1).unwrap();
        assert_eq!(ch1.page_src.as_deref(), Some("book://localhost/cbz/1"));
    }

    if let Some(path) = resolve_test_file("3D LAB_HOP DONG GIA CONG NGUYEN NGOC PHONG.pdf") {
        let ch0 = get_book_chapter_blocking(path.clone(), 0).unwrap();
        assert_eq!(ch0.page_src.as_deref(), Some("book://localhost/pdf/1"));
        let ch1 = get_book_chapter_blocking(path.clone(), 1).unwrap();
        assert_eq!(ch1.page_src.as_deref(), Some("book://localhost/pdf/2"));
    }
    });
}
#[test]
fn char_flow_formats_have_no_page_src() {
    with_reader_session_slot(|| {
    let p = write_temp("flow.md", "# Tiêu đề\n\nthân\n");
    let s = open_book_reader_blocking(p.to_string_lossy().to_string()).unwrap();
    assert!(s.page_src.is_none(), "md không phải định dạng paged");
    assert!(!s.chapter_html.is_empty(), "md phải có HTML");
    let ch = get_book_chapter_blocking(p.to_string_lossy().to_string(), 0).unwrap();
    assert!(ch.page_src.is_none());
    let _ = fs::remove_file(&p);
    });
}
#[test]
fn char_pdf_toc_uses_real_outlines_when_present() {
    // Trước khi sửa: mọi PDF trả toc = "Trang 1..N", nên mục lục có sẵn trong
    // tệp bị bỏ qua. Fixture trong thư viện có 6 outline thật.
    with_reader_session_slot(|| {
        if let Some(path) = resolve_test_file("3D LAB_HOP DONG GIA CONG NGUYEN NGOC PHONG.pdf") {
            let s = open_book_reader_blocking(path).unwrap();
            assert!(
                s.toc.iter().any(|i| i.title.starts_with("Điều ")),
                "phải dùng mục lục thật của tệp: {:?}",
                s.toc.iter().map(|i| i.title.clone()).collect::<Vec<_>>()
            );
            assert!(
                s.toc.iter().all(|i| i.chapter_index < s.total_chapters),
                "chỉ số trang phải nằm trong 0..total_chapters"
            );
            assert!(
                s.toc.iter().all(|i| i.anchor.is_none()),
                "PDF không có anchor: nó chuyển trang, không cuộn"
            );
        }
    });
}

#[test]
fn char_pdf_toc_falls_back_when_outlines_missing() {
    // PDF không có outline vẫn phải có mục lục đủ trang để bấm sang trang khác.
    let pages = crate::features::reader::pdf::toc_from(&[], 3);
    assert_eq!(
        pages.iter().map(|i| i.title.as_str()).collect::<Vec<_>>(),
        vec!["Trang 1", "Trang 2", "Trang 3"]
    );
    assert_eq!(
        pages.iter().map(|i| i.chapter_index).collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
}

#[test]
fn char_pdf_toc_from_outlines_uses_one_based_pages() {
    // qpdf trả `destpageposfrom1`; chỉ số nội bộ của reader là 0-based.
    let outlines = vec![("Bìa".to_string(), 1usize), ("Chương 2".to_string(), 3usize)];
    let toc = crate::features::reader::pdf::toc_from(&outlines, 10);
    assert_eq!(
        toc.iter().map(|i| i.title.as_str()).collect::<Vec<_>>(),
        vec!["Bìa", "Chương 2"]
    );
    assert_eq!(
        toc.iter().map(|i| i.chapter_index).collect::<Vec<_>>(),
        vec![0, 2]
    );
}
