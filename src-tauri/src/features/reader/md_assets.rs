//! Ảnh tương đối trong tài liệu Markdown.
//!
//! Markdown hay dùng `![](./anh.png)` hoặc `![](images/a.jpg)` — đường dẫn
//! tương đối so với **chính tệp .md**. Trước đây sanitizer chỉ cho
//! `http/https/data`, nên mọi ảnh chèn cạnh tài liệu đều bị xoá: ghi chép có
//! ảnh hiển thị trống.
//!
//! Nguyên tắc an toàn giữ nguyên như `assets.rs`: **URL không chứa đường dẫn
//! tệp**. Ở đây URL chỉ mang một **chỉ số**; bảng ánh xạ chỉ số → đường dẫn
//! được dựng từ thư mục của tài liệu đang mở, nên một tệp .md độc hại không
//! thể trỏ ra ngoài thư mục của chính nó.

use super::mime;
use crate::shared::html::sanitize;
use std::path::{Path, PathBuf};

/// Phần đầu của thuộc tính `src` cho ảnh tương đối.
pub const REL_SCHEME: &str = "book://localhost/rel/";

/// Kết quả thay ảnh: HTML mới + bảng chỉ số → đường dẫn.
///
/// Bảng do **caller** giữ (trong phiên đọc), không phải một ô toàn cục thứ hai:
/// hai ô toàn cục với hai khoá khác nhau là đúng thứ làm test flaky và làm
/// ảnh của tài liệu này lẫn sang tài liệu khác.
pub struct Rewritten {
    pub html: String,
    pub files: Vec<PathBuf>,
}

/// Bytes + MIME của một ảnh, theo bảng do phiên đọc giữ.
pub fn bytes(files: &[PathBuf], index: usize) -> Option<(Vec<u8>, &'static str)> {
    let path = files.get(index)?;
    let data = std::fs::read(path).ok()?;
    let mime = mime::image_mime(&path.to_string_lossy());
    Some((data, mime))
}
/// Có phải đường dẫn ảnh "tương đối trong tài liệu" không.
///
/// Từ chối: tuyệt đối (`/etc/...`), có scheme khác, hoặc chứa `..` để thoát
/// khỏi thư mục tài liệu.
pub fn is_relative_asset(src: &str) -> bool {
    let s = src.trim();
    if s.is_empty() {
        return false;
    }
    if s.contains("://") || s.starts_with("//") || s.starts_with('/') {
        return false;
    }
    if s.starts_with('#') || s.starts_with("mailto:") {
        return false;
    }
    !s.split('/').any(|part| part == "..")
}

/// Thay mọi `src` ảnh tương đối trong HTML đã render bằng URL `book://localhost/rel/N`.
///
/// `doc_dir` là thư mục chứa tệp .md. Đường dẫn resolve xong phải **nằm trong**
/// `doc_dir`; nếu không, ảnh bị bỏ qua chứ không được đăng ký.
pub fn rewrite(html: &str, doc_dir: &Path) -> Rewritten {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut out = String::with_capacity(html.len());
    let mut rest = html;

    while let Some(pos) = rest.find("<img") {
        out.push_str(&rest[..pos]);
        let tail = &rest[pos..];
        let Some(end) = tail.find('>') else {
            out.push_str(tail);
            return Rewritten { html: sanitize(&out), files };
        };
        let tag = &tail[..=end];
        out.push_str(&rewrite_tag(tag, doc_dir, &mut files));
        rest = &tail[end + 1..];
    }
    out.push_str(rest);
    Rewritten { html: sanitize(&out), files }
}

/// Đăng ký một ảnh trong bảng của caller, trả về URL dùng trong HTML.
fn register(path: PathBuf, files: &mut Vec<PathBuf>) -> String {
    // Cùng một ảnh xuất hiện nhiều lần -> dùng lại chỉ số cũ.
    if let Some(idx) = files.iter().position(|p| *p == path) {
        return format!("{}{}", REL_SCHEME, idx);
    }
    files.push(path);
    format!("{}{}", REL_SCHEME, files.len() - 1)
}
fn rewrite_tag(tag: &str, doc_dir: &Path, files: &mut Vec<PathBuf>) -> String {
    let Some(src_start) = tag.find("src=\"").or_else(|| tag.find("src='")) else {
        return tag.to_string();
    };
    let quote = &tag[src_start + 4..src_start + 5];
    let value_start = src_start + 5;
    let Some(rel_end) = tag[value_start..].find(quote) else {
        return tag.to_string();
    };
    let value = &tag[value_start..value_start + rel_end];
    if !is_relative_asset(value) {
        return tag.to_string();
    }

    let joined = doc_dir.join(value);
    // Ảnh không tồn tại: để nguyên `src` tương đối; webview sẽ hiện ảnh hỏng
    // thay vì im lặng mất hẳn cả thẻ — người dùng thấy là đường dẫn sai.
    let Ok(canon) = joined.canonicalize() else {
        return tag.to_string();
    };
    let Ok(base) = doc_dir.canonicalize() else {
        return tag.to_string();
    };
    if !canon.starts_with(&base) {
        return tag.to_string();
    }

    let url = register(canon, files);
    format!(
        "{}src={}{}{}",
        &tag[..src_start],
        quote,
        url,
        &tag[value_start + rel_end..]
    )
}
#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kareader_mda_{}_{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("anh.png"), [0x89u8, 0x50, 0x4e, 0x47]).unwrap();
        dir
    }

    fn index_of(html: &str) -> usize {
        html.split(REL_SCHEME).nth(1).unwrap().split('"').next().unwrap().parse().unwrap()
    }

    #[test]
    fn relative_image_gets_a_book_url() {
        let dir = fixture("rel");
        let r = rewrite("<p><img src=\"anh.png\" alt=\"x\" /></p>", &dir);
        assert!(r.html.contains(REL_SCHEME), "got: {}", r.html);
        assert_eq!(r.files.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn absolute_and_remote_urls_are_untouched() {
        let dir = fixture("abs");
        let r = rewrite("<img src=\"https://x/y.png\">", &dir);
        assert!(r.html.contains("https://x/y.png"));
        assert!(!r.html.contains(REL_SCHEME));
        assert!(r.files.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parent_traversal_is_refused() {
        let dir = fixture("trav");
        let r = rewrite("<img src=\"../secret.png\">", &dir);
        assert!(!r.html.contains(REL_SCHEME), "không được cấp URL cho ảnh ngoài thư mục");
        assert!(r.files.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_file_keeps_the_original_src() {
        let dir = fixture("miss");
        let r = rewrite("<img src=\"khong-co.png\">", &dir);
        assert!(r.html.contains("khong-co.png"));
        assert!(!r.html.contains(REL_SCHEME));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn same_image_reuses_one_index() {
        let dir = fixture("same");
        let r = rewrite("<img src=\"anh.png\"><img src=\"anh.png\">", &dir);
        assert_eq!(r.files.len(), 1, "cùng ảnh chỉ đăng ký một lần");
        assert_eq!(r.html.matches(REL_SCHEME).count(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn nested_subdirectory_image_works() {
        let dir = fixture("nest");
        std::fs::create_dir_all(dir.join("images")).unwrap();
        std::fs::write(dir.join("images/a.jpg"), b"jpeg").unwrap();
        let r = rewrite("<img src=\"images/a.jpg\">", &dir);
        assert!(r.html.contains(REL_SCHEME), "got: {}", r.html);
        let (bytes, mime) = bytes(&r.files, index_of(&r.html)).unwrap();
        assert_eq!(bytes, b"jpeg");
        assert_eq!(mime, "image/jpeg");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn data_urls_survive() {
        let dir = fixture("data");
        let r = rewrite("<img src=\"data:image/png;base64,AAAA\">", &dir);
        assert!(r.html.contains("data:image/png;base64,AAAA"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn indices_are_local_to_one_document() {
        let a = fixture("doca");
        let b = fixture("docb");
        let ra = rewrite("<img src=\"anh.png\">", &a);
        let rb = rewrite("<img src=\"anh.png\">", &b);
        assert_eq!(index_of(&ra.html), 0, "bảng của tài liệu mới bắt đầu từ 0");
        assert_eq!(index_of(&rb.html), 0);
        assert_eq!(ra.files.len(), 1);
        let _ = std::fs::remove_dir_all(&a);
        let _ = std::fs::remove_dir_all(&b);
    }

    #[test]
    fn single_quoted_src_also_works() {
        let dir = fixture("sq");
        let r = rewrite("<img src='anh.png'>", &dir);
        assert!(r.html.contains(REL_SCHEME), "got: {}", r.html);
        let _ = std::fs::remove_dir_all(&dir);
    }
}