//! Danh sách font hệ thống, lấy từ `fc-list`.
//!
//! `fc-list` là subprocess nên hàm này chỉ chạy trên worker thread (command
//! `get_system_fonts` bọc trong `spawn_blocking`). Trên máy không có fontconfig,
//! danh sách fallback được trả về thay vì lỗi.
//!
//! Lưu ý portability: đây là một trong ba chỗ phụ thuộc Linux
//! (`fc-list`, `pdfinfo`, `pdftoppm`) — xem audit mục 6.

use std::process::Command;

pub fn load() -> Vec<String> {
    if let Ok(output) = Command::new("fc-list").args([":", "family"]).output() {
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout);
            let mut fonts: Vec<String> = text
                .lines()
                .flat_map(|line| line.split(','))
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty() && !s.starts_with('.') && s.to_lowercase() != "omarchy")
                .collect();
            fonts.sort();
            fonts.dedup();
            if !fonts.is_empty() {
                return fonts;
            }
        }
    }
    vec![
        "JetBrainsMono Nerd Font".to_string(),
        "iA Writer Mono S".to_string(),
        "Adwaita Mono".to_string(),
        "IBM Plex Mono".to_string(),
        "Adwaita Mono".to_string(),
        "Liberation Mono".to_string(),
        "monospace".to_string(),
    ]
}
