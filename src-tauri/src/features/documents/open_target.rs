//! Phân loại một đường dẫn để UI biết nên làm gì với nó.
//!
//! Đây là phần "mở tệp như ứng dụng khác": người dùng đưa một đường dẫn bất kỳ
//! (từ menu, từ `Ctrl+P`, từ tham số dòng lệnh, từ "Open with"), app trả lời
//! **mở ở đâu** chứ không tự động chép vào thư viện.
//!
//! Nguyên tắc an toàn kế thừa từ `path_guard`: mở rộng quyền **đọc** không
//! được mở rộng quyền **gửi**. `send_book_to_kindle` vẫn chỉ nhận file trong
//! thư viện.

use crate::shared::formats::{self, Viewer};
use crate::OpenTarget;
use std::fs;
use std::path::{Path, PathBuf};

/// Ngưỡng đọc nội dung vào bộ nhớ. Lớn hơn thì trả metadata và để editor tự
/// đọc khi người dùng thật sự sửa — tránh treo UI vì một file 500 MB.
const MAX_INLINE_BYTES: u64 = 8 * 1024 * 1024;

/// Đổi `~` thành thư mục nhà, và trả đường dẫn tuyệt đối.
pub fn resolve(raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Đường dẫn rỗng".to_string());
    }
    // Không nhận URL: app này đọc tệp cục bộ, không phải trình duyệt.
    if trimmed.contains("://") {
        return Err("Chỉ mở được tệp cục bộ, không nhận URL".to_string());
    }

    let expanded: PathBuf = if let Some(rest) = trimmed.strip_prefix("~/") {
        dirs::home_dir()
            .ok_or_else(|| "Không xác định được thư mục nhà".to_string())?
            .join(rest)
    } else if trimmed == "~" {
        dirs::home_dir().ok_or_else(|| "Không xác định được thư mục nhà".to_string())?
    } else {
        PathBuf::from(trimmed)
    };

    let absolute = if expanded.is_absolute() {
        expanded
    } else {
        std::env::current_dir()
            .map_err(|e| format!("Không xác định được thư mục hiện tại: {e}"))?
            .join(expanded)
    };

    Ok(absolute)
}

/// Phân loại đường dẫn. Không đọc nội dung nếu tệp quá lớn hoặc không sửa được.
pub fn classify(raw_path: &str, library_dir: &Path) -> Result<OpenTarget, String> {
    let path = resolve(raw_path)?;

    let meta = fs::metadata(&path).map_err(|_| format!("Tệp không tồn tại: {}", path.display()))?;
    if meta.is_dir() {
        return Err(format!("Đây là thư mục, không phải tệp: {}", path.display()));
    }

    let filename = path
        .file_name()
        .ok_or_else(|| "Tên tệp không hợp lệ".to_string())?
        .to_string_lossy()
        .to_string();

    let spec = formats::spec_for_path(&path).ok_or_else(|| {
        format!(
            "Định dạng không được hỗ trợ: .{}",
            path.extension()
                .and_then(|s| s.to_str())
                .unwrap_or("(không có đuôi)")
        )
    })?;

    let in_library = match library_dir.canonicalize() {
        Ok(base) => path.canonicalize().map(|p| p.starts_with(&base)).unwrap_or(false),
        Err(_) => false,
    };

    let content = if spec.can_edit && meta.len() <= MAX_INLINE_BYTES {
        fs::read_to_string(&path).ok()
    } else {
        None
    };

    Ok(OpenTarget {
        path: path.to_string_lossy().to_string(),
        filename,
        format: spec.ext.to_string(),
        viewer: match spec.viewer {
            Viewer::Flow => "flow",
            Viewer::Paged => "paged",
            Viewer::Unsupported => "unsupported",
        }
        .to_string(),
        can_edit: spec.can_edit,
        in_library,
        size_bytes: meta.len(),
        content,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp(name: &str, bytes: &[u8]) -> PathBuf {
        let p = std::env::temp_dir().join(format!("kareader_open_{}_{}", std::process::id(), name));
        let mut f = std::fs::File::create(&p).unwrap();
        f.write_all(bytes).unwrap();
        p
    }

    #[test]
    fn tilde_is_expanded_to_home() {
        let home = dirs::home_dir().unwrap();
        assert_eq!(resolve("~/a.md").unwrap(), home.join("a.md"));
        assert_eq!(resolve("~").unwrap(), home);
    }

    #[test]
    fn relative_path_is_made_absolute() {
        let got = resolve("a.md").unwrap();
        assert!(got.is_absolute(), "{got:?}");
        assert!(got.ends_with("a.md"));
    }

    #[test]
    fn urls_are_refused() {
        let err = resolve("https://example.com/a.md").unwrap_err();
        assert!(err.contains("URL"));
    }

    #[test]
    fn markdown_comes_back_editable_with_content() {
        let p = temp("note.md", "# Tiêu đề\n\nthân bài\n".as_bytes());
        let t = classify(p.to_string_lossy().as_ref(), Path::new("/tmp/khong-co-thu-vien")).unwrap();
        assert_eq!(t.format, "md");
        assert_eq!(t.viewer, "flow");
        assert!(t.can_edit);
        assert_eq!(t.content.as_deref(), Some("# Tiêu đề\n\nthân bài\n"));
        assert!(!t.in_library);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn pdf_is_paged_and_never_inlined() {
        let p = temp("doc.pdf", b"%PDF-1.4 fake");
        let t = classify(p.to_string_lossy().as_ref(), Path::new("/tmp/khong-co-thu-vien")).unwrap();
        assert_eq!(t.viewer, "paged");
        assert!(!t.can_edit);
        assert!(t.content.is_none(), "không đọc nội dung của định dạng không sửa được");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn directory_is_refused() {
        let err = classify("/tmp", Path::new("/tmp")).unwrap_err();
        assert!(err.contains("thư mục"));
    }

    #[test]
    fn missing_file_is_refused() {
        let err = classify("/tmp/kareader_khong_ton_tai_abc.md", Path::new("/tmp")).unwrap_err();
        assert!(err.contains("không tồn tại"));
    }

    #[test]
    fn library_membership_is_reported_not_enforced() {
        let dir = std::env::temp_dir().join(format!("kareader_lib_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("a.md");
        std::fs::write(&p, "x").unwrap();
        let t = classify(p.to_string_lossy().as_ref(), &dir).unwrap();
        assert!(t.in_library, "tệp trong thư viện phải được báo in_library");
        let _ = std::fs::remove_file(&p);
        let _ = std::fs::remove_dir(&dir);
    }
}
