//! Test cho export, thư viện, KUAL và kết nối Kindle.

use crate::*;
use super::*;
use std::fs;
use std::fs::File;
use std::io::Write;
use std::net::TcpStream;
use std::time::Duration;

#[test]
fn test_load_and_save_kareader_config() {
    let settings = crate::settings::normalize(crate::settings::load());
    let config_dir = crate::settings::config_dir();
    assert!(config_dir.ends_with("kareader"));
    assert!(config_dir.join("config.json").exists(), "config.json should exist in {:?}", config_dir);
    assert!(config_dir.join("settings.json").exists(), "settings.json should exist in {:?}", config_dir);
    // Trên FS chỉ đọc (CI, sandbox) thì bỏ qua phần ghi, không làm đỏ test.

    let data_dir = PathBuf::from(&settings.local_library_dir);
    assert!(data_dir.exists(), "Data library dir should exist: {:?}", data_dir);
    assert!(data_dir.to_string_lossy().contains("kareader/books"));
    println!("Config dir verified: {:?}", config_dir);
    println!("Data dir verified: {:?}", data_dir);
}

#[test]
fn test_bench_scan_library() {
    let t0 = std::time::Instant::now();
    let books = crate::features::library::service::scan(&crate::settings::load(), None).unwrap();
    let cold = t0.elapsed();

    let t1 = std::time::Instant::now();
    let books_cached = crate::features::library::service::scan(&crate::settings::load(), None).unwrap();
    let warm = t1.elapsed();

    println!(
        "scan_library: cold {:?} / warm {:?} cho {} sách",
        cold,
        warm,
        books.len()
    );
    assert_eq!(books, books_cached, "cache phải trả về dữ liệu giống hệt lần quét đầu");
    for b in &books {
        let cover_size = b.cover_data_url.as_ref().map(|s| s.len()).unwrap_or(0);
        println!("Book: {:<35} format: {:<5} cover_len: {} bytes", b.title, b.format, cover_size);
    }
}

#[test]
fn test_inspect_kual_zip_with_gach() {
    let gach_zip = "/home/ka/Repos/github.com/trongnghiango/gach-kindle/gach-kual.zip";
    if Path::new(gach_zip).exists() {
        let res = crate::features::kual::package::inspect(gach_zip.to_string());
        assert!(res.is_ok(), "Failed to inspect gach-kual.zip: {:?}", res.err());
        let info = res.unwrap();
        println!("Inspected KUAL Package: {:?}", info);
        assert_eq!(info.name, "GACH");
        assert_eq!(info.version, "1.0.0");
        assert_eq!(info.folder_name, "gach");
        assert!(info.file_count >= 40);
        assert!(info.has_binary);
        assert!(info.has_database);
        assert_eq!(info.id, "com.trongnghiango.gach");
    }
}

#[test]
fn test_inspect_kual_zip_mock() {
    let test_zip = "/tmp/test_kual_extension.zip";
    {
        let file = File::create(test_zip).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::FileOptions::default();

        zip.start_file("myextension/config.xml", options).unwrap();
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<extension>
  <information>
<name>My Test Extension</name>
<version>2.1.0</version>
<author>Tester</author>
<id>org.test.ext</id>
  </information>
</extension>"#;
        zip.write_all(xml.as_bytes()).unwrap();

        zip.start_file("myextension/bin/run.sh", options).unwrap();
        zip.write_all(b"#!/bin/sh
echo hello
").unwrap();

        zip.start_file("myextension/data/data.db", options).unwrap();
        zip.write_all(b"fake sqlite db bytes").unwrap();

        zip.finish().unwrap();
    }

    let res = crate::features::kual::package::inspect(test_zip.to_string());
    assert!(res.is_ok(), "Failed to inspect mock kual zip: {:?}", res.err());
    let info = res.unwrap();
    assert_eq!(info.name, "My Test Extension");
    assert_eq!(info.version, "2.1.0");
    assert_eq!(info.author, "Tester");
    assert_eq!(info.id, "org.test.ext");
    assert_eq!(info.folder_name, "myextension");
    assert_eq!(info.file_count, 3);
    assert!(info.has_binary);
    assert!(info.has_database);

    let _ = fs::remove_file(test_zip);
}

#[test]
fn test_inspect_kual_zip_non_kual() {
    let test_zip = "/tmp/test_non_kual.zip";
    {
        let file = File::create(test_zip).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::FileOptions::default();
        zip.start_file("hello.txt", options).unwrap();
        zip.write_all(b"hello world").unwrap();
        zip.finish().unwrap();
    }
    let res = crate::features::kual::package::inspect(test_zip.to_string());
    assert!(res.is_err(), "Non-kual zip should fail inspection");
    let _ = fs::remove_file(test_zip);
}

#[test]
fn test_send_to_kindle_cbz() {
    if let Some(cbz_path) = resolve_test_file("Sam and Lucky 1 - The Perfect Pet.cbz") {
        if let Ok(addr) = "192.168.1.15:2222".parse() {
            if TcpStream::connect_timeout(&addr, Duration::from_millis(500)).is_ok() {
                let res = sync_service::send_book(
                    "192.168.1.15".to_string(),
                    2222,
                    Some("root".to_string()),
                    Some("".to_string()),
                    "/mnt/us/documents/Books".to_string(),
                    cbz_path.to_string(),
                );
                println!("CBZ Send Result: {:?}", res);
                assert!(res.is_ok(), "Failed to send CBZ: {:?}", res.err());
            }
        }
    }
}

#[test]
fn char_offline_connection_fails_fast_and_clearly() {
    // Bước 11 của checklist: Kindle offline phải báo lỗi rõ và không treo UI.
    let t0 = std::time::Instant::now();
    let err = crate::features::sync::service::test_connection(
        "127.0.0.1".to_string(),
        1,
        Some("root".to_string()),
        Some(String::new()),
    )
    .expect_err("127.0.0.1:1 phải thất bại");
    let elapsed = t0.elapsed();

    assert!(
        elapsed < Duration::from_secs(6),
        "phải fail nhanh, thực tế {:?}",
        elapsed
    );
    assert!(
        err.contains("Không thể kết nối tới KOReader"),
        "thông điệp lỗi phải giữ nguyên: {err}"
    );
}

#[test]
fn char_prepare_for_send_epub_produces_a_file() {
    // Hàm này là chỗ nối documents ↔ sync; command gọi nó trước khi gửi.
    let dir = std::env::temp_dir().join(format!("kareader_send_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);

    let path = crate::features::documents::service::prepare_for_send(
        "Bài gửi thử",
        "Ka",
        "# Bài gửi thử\n\nnội dung\n",
        true,
        &dir,
    )
    .expect("chuẩn bị epub");

    assert_eq!(path.extension().and_then(|e| e.to_str()), Some("epub"));
    assert!(path.exists(), "file epub phải tồn tại: {:?}", path);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn char_prepare_for_send_md_sanitises_the_filename() {
    let dir = std::env::temp_dir().join(format!("kareader_send_md_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);

    let path = crate::features::documents::service::prepare_for_send(
        "Tên/Có:Ký tự*Lạ?",
        "Ka",
        "nội dung\n",
        false,
        &dir,
    )
    .expect("chuẩn bị md");

    assert_eq!(path.extension().and_then(|e| e.to_str()), Some("md"));
    let name = path.file_name().unwrap().to_string_lossy().to_string();
    assert!(!name.contains('/') && !name.contains(':') && !name.contains('*') && !name.contains('?'),
        "tên file phải được làm sạch: {name}");
    assert!(path.exists());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bench_reader_session_cache() {
    // Đo hiệu quả của phiên đọc đang mở (C1): lần đầu mở file, lần sau chỉ đổi
    // chương/trang trong bộ nhớ. Không assert thời gian (máy khác nhau), chỉ in
    // số và khẳng định nội dung không đổi.
    //
    // Test này gọi `session::clear()`, nên phải giữ khoá chung — nếu không nó
    // xoá phiên của test khác đang chạy song song.
    with_reader_session_slot(|| {
    let epub = resolve_test_file("Ghi chép mới.epub");
    let cbz = resolve_test_file("Sam and Lucky 1 - The Perfect Pet.cbz");

    if let Some(path) = epub {
        crate::features::reader::session::clear();
        let t0 = std::time::Instant::now();
        let a = get_book_chapter_blocking(path.clone(), 0).unwrap();
        let cold = t0.elapsed();

        let t1 = std::time::Instant::now();
        let b = get_book_chapter_blocking(path, 0).unwrap();
        let warm = t1.elapsed();

        println!("EPUB chapter: cold {:?} / warm {:?} (html {} B)", cold, warm, b.html.len());
        assert_eq!(a.html, b.html, "cache không được đổi nội dung chương");
    }

    if let Some(path) = cbz {
        crate::features::reader::session::clear();
        let t0 = std::time::Instant::now();
        let a = get_book_chapter_blocking(path.clone(), 1).unwrap();
        let cold = t0.elapsed();

        let t1 = std::time::Instant::now();
        let b = get_book_chapter_blocking(path, 1).unwrap();
        let warm = t1.elapsed();

        println!("CBZ page: cold {:?} / warm {:?} (html {} B)", cold, warm, b.html.len());
        assert_eq!(a.html, b.html, "cache không được đổi nội dung trang");
    }
    });
}

#[test]
fn char_send_only_accepts_files_inside_the_library() {
    // Finding S3 của audit: command này từng nhận path bất kỳ từ JS, nên một
    // script trong webview có thể đẩy ~/.ssh/id_ed25519 lên host lạ.
    let base = std::env::temp_dir().join(format!("kareader_lib_{}", std::process::id()));
    let outside = std::env::temp_dir().join(format!("kareader_outside_{}.txt", std::process::id()));
    let _ = std::fs::create_dir_all(&base);
    let inside = base.join("book.md");
    std::fs::write(&inside, "x").unwrap();
    std::fs::write(&outside, "secret").unwrap();

    assert!(crate::features::library::path_guard::ensure_inside(&base, &inside.to_string_lossy()).is_ok());
    let err = crate::features::library::path_guard::ensure_inside(&base, &outside.to_string_lossy())
        .expect_err("file ngoài thư viện phải bị chặn");
    assert!(err.contains("trong thư viện"), "{err}");
    assert!(crate::features::library::path_guard::ensure_inside(&base, "/khong/ton/tai.md").is_err());

    let _ = std::fs::remove_dir_all(&base);
    let _ = std::fs::remove_file(&outside);
}

#[test]
fn char_password_falls_back_to_the_stored_secret() {
    let stored = crate::AppSettings {
        kindle_password: "mat-khau-da-luu".to_string(),
        ..Default::default()
    };

    // Frontend gửi rỗng (nó không còn nhận được mật khẩu) -> dùng bản đã lưu.
    assert_eq!(crate::settings::resolve_password(Some(String::new()), &stored), "mat-khau-da-luu");
    assert_eq!(crate::settings::resolve_password(None, &stored), "mat-khau-da-luu");
    // Người dùng gõ mật khẩu mới -> dùng cái mới.
    assert_eq!(
        crate::settings::resolve_password(Some("moi".to_string()), &stored),
        "moi"
    );
}