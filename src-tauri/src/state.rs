//! Trạng thái dùng chung của app: cấu hình đã nạp một lần lúc khởi động.
//!
//! Trước đây mỗi command tự gọi `load_settings()` — đọc + **ghi** 2 file JSON
//! mỗi lần, kèm `read_dir` và có thể copy toàn bộ `~/Books`. Đó là lý do
//! `scan_library` không thể test và mỗi lần lưu tài liệu lại chạm đĩa.
//!
//! Giờ: `setup` nạp một lần → `manage(AppState)` → command chỉ đọc từ đây.
//! Ghi config chỉ xảy ra ở command `save_settings`.

use crate::AppSettings;
use std::sync::RwLock;

pub struct AppState {
    settings: RwLock<AppSettings>,
}

impl AppState {
    pub fn new(settings: AppSettings) -> Self {
        Self {
            settings: RwLock::new(settings),
        }
    }

    /// Bản sao cấu hình hiện tại. Clone vì command chạy trên thread khác.
    pub fn settings(&self) -> AppSettings {
        self.settings
            .read()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    /// Thay cấu hình trong bộ nhớ (sau khi đã ghi xuống đĩa thành công).
    pub fn set_settings(&self, settings: AppSettings) {
        if let Ok(mut guard) = self.settings.write() {
            *guard = settings;
        }
    }
}
