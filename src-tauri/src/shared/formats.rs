//! Bảng định dạng duy nhất của ứng dụng.
//!
//! Nằm ở `shared/` chứ không trong `features/reader/`: cả `library` (quét,
//! metadata) và `reader` (dispatch) đều cần, và luật L2 cấm feature import
//! feature. Đây là tri thức chung, không phải policy của riêng feature nào.
//!
//! Trước đây "app hiểu định dạng nào" được khai báo tay ở 20 chỗ trong 8 file
//! (dispatch trong `lib.rs`, quét thư viện, filter dialog, chips lọc, nhãn
//! "có sửa được không"). Hệ quả đo được: `mobi` có trong thư viện nhưng không
//! có trong chips và **bị đọc như txt**.
//!
//! Từ đây: mọi quyết định về định dạng đọc từ `FORMATS`. Thêm một định dạng =
//! thêm một dòng dữ liệu, không sửa chỗ nào khác.

use std::path::Path;

/// Cách trình bày nội dung — quyết định component nào dựng trang.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Viewer {
    /// Cuộn dọc, có mục lục theo heading/chương: md, txt, epub.
    Flow,
    /// Từng trang, có zoom/fit: pdf, cbz.
    Paged,
    /// Chưa có adapter đọc — chỉ hiện trong thư viện kèm nhãn.
    Unsupported,
}

#[derive(Debug, Clone, Copy)]
pub struct FormatSpec {
    pub ext: &'static str,
    pub viewer: Viewer,
    pub can_edit: bool,
    /// Có được quét vào thư viện không.
    pub in_library: bool,
}

/// Một dòng = một định dạng. Không có chỗ nào khác được liệt kê định dạng.
pub const FORMATS: &[FormatSpec] = &[
    FormatSpec { ext: "md", viewer: Viewer::Flow, can_edit: true, in_library: true },
    // Alias của md: file cũ đôi khi đặt đuôi .markdown.
    FormatSpec { ext: "markdown", viewer: Viewer::Flow, can_edit: true, in_library: true },
    FormatSpec { ext: "txt", viewer: Viewer::Flow, can_edit: true, in_library: true },
    FormatSpec { ext: "epub", viewer: Viewer::Flow, can_edit: false, in_library: true },
    FormatSpec { ext: "pdf", viewer: Viewer::Paged, can_edit: false, in_library: true },
    FormatSpec { ext: "cbz", viewer: Viewer::Paged, can_edit: false, in_library: true },
    // Có trong thư viện nhưng chưa có adapter: hiện nhãn thay vì đọc sai như txt.
    FormatSpec { ext: "mobi", viewer: Viewer::Unsupported, can_edit: false, in_library: true },
];

/// Đuôi file đã chuẩn hoá (chữ thường, không dấu chấm).
pub fn normalize_ext(raw: &str) -> String {
    raw.trim_start_matches('.').to_lowercase()
}

pub fn spec_for_ext(ext: &str) -> Option<&'static FormatSpec> {
    let ext = normalize_ext(ext);
    FORMATS.iter().find(|f| f.ext == ext)
}

pub fn spec_for_path(path: &Path) -> Option<&'static FormatSpec> {
    path.extension()
        .and_then(|s| s.to_str())
        .and_then(spec_for_ext)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_extension_has_no_spec() {
        assert!(spec_for_ext("docx").is_none());
        assert!(spec_for_ext("").is_none());
    }

    #[test]
    fn mobi_is_listed_but_not_readable() {
        let spec = spec_for_ext("MOBI").expect("mobi phải có trong bảng");
        assert_eq!(spec.viewer, Viewer::Unsupported);
        assert!(spec.in_library);
    }

    #[test]
    fn extension_is_case_insensitive() {
        assert_eq!(spec_for_ext(".PDF").unwrap().viewer, Viewer::Paged);
        assert_eq!(spec_for_path(Path::new("/x/a.MD")).unwrap().viewer, Viewer::Flow);
    }

    #[test]
    fn every_library_format_has_a_unique_ext() {
        let mut seen = std::collections::HashSet::new();
        for f in FORMATS {
            assert!(seen.insert(f.ext), "đuôi trùng trong bảng: {}", f.ext);
            assert_eq!(f.ext, f.ext.to_lowercase());
            assert!(!f.can_edit || f.viewer == Viewer::Flow, "chỉ định dạng flow mới sửa được");
        }
    }

    #[test]
    fn editable_list_matches_the_editor_contract() {
        let mut editable: Vec<&str> = FORMATS.iter().filter(|f| f.can_edit).map(|f| f.ext).collect();
        editable.sort_unstable();
        assert_eq!(editable, vec!["markdown", "md", "txt"]);
    }

    #[test]
    fn library_list_covers_every_readable_format() {
        for f in FORMATS {
            assert!(f.in_library, "{} phải nằm trong thư viện", f.ext);
        }
    }
}