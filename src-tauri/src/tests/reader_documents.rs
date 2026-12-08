//! Test hợp đồng của tài liệu văn bản: lưu/đọc, xuất EPUB, tiện ích XML.

use crate::*;
use std::fs;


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