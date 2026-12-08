//! Test lớp chữ PDF trên tệp thật trong thư viện (tự skip nếu không có).

use crate::*;
use super::*;

#[test]
fn char_pdf_text_layer_has_selectable_words() {
    let Some(path) = resolve_test_file("3D LAB_HOP DONG GIA CONG NGUYEN NGOC PHONG.pdf") else {
        return;
    };
    let words = crate::features::reader::pdf::text_layer(std::path::Path::new(&path), 1)
        .expect("bóc lớp chữ trang 1");

    assert!(!words.is_empty(), "PDF có chữ, lớp text không được rỗng");

    // Toạ độ phải là tỉ lệ của trang, nằm trong [0,1] — nếu không lớp phủ sẽ
    // lệch khỏi ảnh và người dùng chọn trúng chữ ở chỗ khác.
    for w in &words {
        assert!((0.0..=1.0).contains(&w.x), "x ngoài trang: {} ({:?})", w.x, w.text);
        assert!((0.0..=1.0).contains(&w.y), "y ngoài trang: {} ({:?})", w.y, w.text);
        assert!(w.w > 0.0 && w.h > 0.0, "kích thước từ không hợp lệ: {:?}", w);
    }

    // Tiếng Việt có dấu phải sống sót qua pdftotext -> parse.
    let joined: String = words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
    assert!(
        joined.to_uppercase().contains("CÔNG") || joined.to_uppercase().contains("THIẾT"),
        "mất dấu tiếng Việt trong lớp chữ: {joined:.200}"
    );
}

#[test]
fn char_pdf_text_layer_is_cached() {
    let Some(path) = resolve_test_file("3D LAB_HOP DONG GIA CONG NGUYEN NGOC PHONG.pdf") else {
        return;
    };
    let p = std::path::Path::new(&path);
    let a = crate::features::reader::pdf::text_layer(p, 2).unwrap();
    let t0 = std::time::Instant::now();
    let b = crate::features::reader::pdf::text_layer(p, 2).unwrap();
    let warm = t0.elapsed();
    assert_eq!(a.len(), b.len());
    assert!(
        warm < std::time::Duration::from_millis(20),
        "lần 2 phải lấy từ cache, đo được {warm:?}"
    );
}

#[test]
fn char_concurrent_render_of_the_same_page_succeeds() {
    // Prefetch nền và lệnh chính có thể render cùng một trang. Bản cũ dùng tên
    // tệp tạm theo PID nên hai luồng ghi chồng, một bên rename mất tệp của bên
    // kia và trả "Lỗi kết xuất trang PDF sang hình ảnh".
    let Some(path) = resolve_test_file("3D LAB_HOP DONG GIA CONG NGUYEN NGOC PHONG.pdf") else {
        return;
    };
    let p = std::path::PathBuf::from(path);
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let p = p.clone();
            std::thread::spawn(move || {
                crate::features::reader::pdf::page_jpeg_at(&p, 3, 96).map(|b| b.len())
            })
        })
        .collect();
    for h in handles {
        let res = h.join().expect("thread không được panic");
        let n = res.expect("render đồng thời phải thành công");
        assert!(n > 1000, "ảnh trang quá nhỏ: {n} bytes");
    }
}

#[test]
fn char_pdf_text_layer_rejects_a_non_pdf() {
    let p = write_temp("not-a-pdf.pdf", "day khong phai pdf");
    let res = crate::features::reader::pdf::text_layer(&p, 1);
    assert!(res.is_err() || res.unwrap().is_empty(), "không được panic");
    let _ = fs::remove_file(&p);
}
