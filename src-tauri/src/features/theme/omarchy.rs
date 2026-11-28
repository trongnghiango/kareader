//! Đọc bảng màu của theme Omarchy đang dùng.
//!
//! Định dạng `colors.toml` được parse bằng cách tách `key = value` trên từng
//! dòng — cố tình không kéo thêm crate TOML cho 7 khoá. Hệ quả đã biết: giá trị
//! chứa dấu `=` sẽ bị cắt sai (audit mục 3.9). Nếu file theme trở nên phức tạp,
//! thay bằng crate `toml` thật.

use crate::OmarchyTheme;
use std::fs;

pub fn load() -> OmarchyTheme {
    let mut theme = OmarchyTheme::default();
    if let Some(home) = dirs::home_dir() {
        let theme_file = home.join(".local/state/omarchy/current/theme/colors.toml");
        if theme_file.exists() {
            if let Ok(content) = fs::read_to_string(theme_file) {
                for line in content.lines() {
                    let parts: Vec<&str> = line.split('=').map(|s| s.trim()).collect();
                    if parts.len() == 2 {
                        let key = parts[0];
                        let val = parts[1].trim_matches('"');
                        match key {
                            "background" => theme.background = val.to_string(),
                            "foreground" => theme.foreground = val.to_string(),
                            "accent" => theme.accent = val.to_string(),
                            "muted" => theme.muted = val.to_string(),
                            "dark_background" => theme.dark_background = val.to_string(),
                            "lighter_background" => theme.lighter_background = val.to_string(),
                            "mode" => theme.mode = val.to_string(),
                            _ => {}
                        }
                    }
                }
            }
        }
    }
    theme
}
