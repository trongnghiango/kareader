//! Kiểu dữ liệu đi qua biên giới IPC.
//!
//! Đây là **hợp đồng** với frontend: mỗi field ở đây phải khớp với
//! `src/types/index.ts`. Không có gì kiểm tra hai phía tự khớp — đó là lý do
//! audit xếp `tauri-specta` vào roadmap (tiêu chí chống lớp bug B1).
//!
//! Đổi tên field ở đây = đổi API: phải sửa `src/types/index.ts` cùng lúc.

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OmarchyTheme {
    pub background: String,
    pub foreground: String,
    pub accent: String,
    pub muted: String,
    pub dark_background: String,
    pub lighter_background: String,
    pub mode: String,
}

impl Default for OmarchyTheme {
    fn default() -> Self {
        Self {
            background: "#111c18".to_string(),
            foreground: "#C1C497".to_string(),
            accent: "#509475".to_string(),
            muted: "#53685B".to_string(),
            dark_background: "#0c1512".to_string(),
            lighter_background: "#23372B".to_string(),
            mode: "dark".to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct AppSettings {
    pub kindle_ip: String,
    pub kindle_port: u16,
    pub kindle_user: String,
    #[serde(default)]
    pub kindle_password: String,
    pub remote_books_dir: String,
    pub local_library_dir: String,
    #[serde(default = "crate::settings::default_editor_font")]
    pub editor_font: String,
}



impl Default for AppSettings {
    fn default() -> Self {
        let default_lib = crate::settings::default_data_dir();
        Self {
            kindle_ip: "192.168.1.15".to_string(),
            kindle_port: 2222,
            kindle_user: "root".to_string(),
            kindle_password: String::new(),
            remote_books_dir: "/mnt/us/documents/Books".to_string(),
            local_library_dir: default_lib.to_string_lossy().to_string(),
            editor_font: crate::settings::default_editor_font(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct BookMetadata {
    pub id: String,
    pub path: String,
    pub filename: String,
    pub title: String,
    pub author: String,
    pub description: String,
    pub format: String,
    pub size_bytes: u64,
    pub cover_data_url: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TransferResult {
    pub success: bool,
    pub filename: String,
    pub bytes_sent: u64,
    pub message: String,
}

/// Một dòng trong bảng định dạng, để frontend không phải tự khai báo lại
/// danh sách đuôi file (chips lọc, filter dialog, nhãn "sửa được").
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FormatInfo {
    pub ext: String,
    /// "flow" | "paged" | "unsupported" — frontend chọn component theo giá trị này.
    pub viewer: String,
    pub can_edit: bool,
    pub in_library: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ReaderTocItem {
    pub title: String,
    pub chapter_index: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReaderSession {
    pub path: String,
    pub filename: String,
    pub title: String,
    pub author: String,
    pub format: String,
    pub total_chapters: usize,
    pub current_chapter: usize,
    pub toc: Vec<ReaderTocItem>,
    pub chapter_html: String,
    pub raw_text: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReaderChapter {
    pub chapter_index: usize,
    pub title: String,
    pub html: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KualPackageInfo {
    pub name: String,
    pub version: String,
    pub author: String,
    pub id: String,
    pub folder_name: String,
    pub file_count: usize,
    pub total_size_bytes: u64,
    pub has_binary: bool,
    pub has_database: bool,
    pub zip_path: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KualInstallResult {
    pub success: bool,
    pub message: String,
    pub target_dir: String,
    pub preserved_db: bool,
    pub files_extracted: usize,
    pub duration_ms: u64,
}
