//! Cấu hình người dùng: chuẩn hoá, đọc, ghi.
//!
//! Ba nguyên tắc:
//! 1. `load()` chỉ đọc — không ghi đè config (trước đây mỗi command gọi
//!    `load_settings()` là một lần ghi 2 file JSON).
//! 2. Config hỏng thì **backup rồi mới** dùng default, và ghi log. Trước đây
//!    `unwrap_or_default()` cộng với ghi lại ngay làm mất cấu hình im lặng.
//! 3. Chuẩn hoá nằm một chỗ (`normalize`), dùng cho cả đọc và ghi — trước đây
//!    logic này bị copy ở 2 hàm.

use crate::AppSettings;
use std::fs;
use std::path::PathBuf;

/// `~/.config/kareader`.
pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| {
            let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
            home.join(".config")
        })
        .join("kareader")
}

/// `~/.local/share/kareader/books`.
pub fn default_data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| {
            let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
            home.join(".local").join("share")
        })
        .join("kareader")
        .join("books")
}

pub fn default_editor_font() -> String {
    "JetBrainsMono Nerd Font".to_string()
}

/// Điền giá trị mặc định cho các trường rỗng. Idempotent.
pub fn normalize(mut settings: AppSettings) -> AppSettings {
    if settings.kindle_user.trim().is_empty() {
        settings.kindle_user = "root".to_string();
    }
    if settings.editor_font.trim().is_empty() || settings.editor_font.to_lowercase() == "omarchy" {
        settings.editor_font = default_editor_font();
    }
    if settings.local_library_dir.trim().is_empty() {
        settings.local_library_dir = default_data_dir().to_string_lossy().to_string();
    }
    settings
}

/// Đọc config một lần lúc khởi động. Không ghi đè config đang có.
pub fn load() -> AppSettings {
    let dir = config_dir();
    let _ = fs::create_dir_all(&dir);

    let data_dir = default_data_dir();
    let _ = fs::create_dir_all(&data_dir);
    seed_legacy_library(&data_dir);

    let config_json = dir.join("config.json");
    let settings_json = dir.join("settings.json");

    let loaded = if config_json.exists() {
        read_config(&config_json)
    } else if settings_json.exists() {
        read_config(&settings_json)
    } else {
        legacy_omawrite_config().and_then(|p| read_config(&p))
    };

    let settings = normalize(loaded.unwrap_or_default());

    // Chỉ ghi khi chưa có file nào (lần chạy đầu) để lần sau đọc được.
    if !config_json.exists() && !settings_json.exists() {
        let _ = save(&settings);
    }

    settings
}

/// Ghi config; tạo cả thư mục thư viện nếu chưa có.
pub fn save(settings: &AppSettings) -> Result<String, String> {
    let settings = normalize(settings.clone());
    let dir = config_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let _ = fs::create_dir_all(&settings.local_library_dir);

    let json = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;

    fs::write(dir.join("config.json"), &json).map_err(|e| e.to_string())?;
    // Giữ settings.json cho bản cũ / script bên ngoài đang đọc.
    let _ = fs::write(dir.join("settings.json"), &json);

    Ok("Cấu hình Kareader đã được lưu thành công".to_string())
}

/// Đọc + parse; file hỏng thì backup sang `.broken-<n>` rồi trả `None`.
fn read_config(path: &std::path::Path) -> Option<AppSettings> {
    let raw = fs::read_to_string(path).ok()?;
    match serde_json::from_str::<AppSettings>(&raw) {
        Ok(settings) => Some(settings),
        Err(e) => {
            let backup = path.with_extension(format!("json.broken-{}", timestamp()));
            let moved = fs::rename(path, &backup).is_ok();
            eprintln!(
                "[settings] {} không parse được ({}). {}",
                path.display(),
                e,
                if moved {
                    format!("đã backup sang {}", backup.display())
                } else {
                    "không backup được, giữ nguyên file".to_string()
                }
            );
            None
        }
    }
}

fn legacy_omawrite_config() -> Option<PathBuf> {
    let p = dirs::config_dir()?
        .join("omawrite-reader")
        .join("settings.json");
    p.exists().then_some(p)
}

/// Lần đầu chạy: copy sách từ `~/Books` (bố cục cũ) sang data dir mới.
/// Chỉ chạy một lần lúc khởi động, không chạy trong từng command nữa.
fn seed_legacy_library(data_dir: &std::path::Path) {
    let is_empty = fs::read_dir(data_dir)
        .map(|mut entries| entries.next().is_none())
        .unwrap_or(false);
    if !is_empty {
        return;
    }
    let Some(home) = dirs::home_dir() else {
        return;
    };
    let old_books = home.join("Books");
    if !old_books.is_dir() {
        return;
    }
    let Ok(entries) = fs::read_dir(&old_books) else {
        return;
    };
    for entry in entries.flatten() {
        let src = entry.path();
        if !src.is_file() {
            continue;
        }
        if let Some(name) = src.file_name() {
            let _ = fs::copy(&src, data_dir.join(name));
        }
    }
}

fn timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_fills_empty_fields() {
        let raw = AppSettings {
            kindle_user: "   ".to_string(),
            editor_font: "omarchy".to_string(),
            local_library_dir: String::new(),
            ..Default::default()
        };

        let fixed = normalize(raw);
        assert_eq!(fixed.kindle_user, "root");
        assert_eq!(fixed.editor_font, default_editor_font());
        assert!(fixed.local_library_dir.ends_with("kareader/books"));
    }

    #[test]
    fn normalize_is_idempotent() {
        let once = normalize(AppSettings::default());
        let twice = normalize(once.clone());
        assert_eq!(once, twice);
    }

    #[test]
    fn broken_config_is_backed_up_instead_of_overwritten() {
        // CHAR-BUG E1: trước đây JSON hỏng -> unwrap_or_default() -> ghi đè
        // config bằng default, mất cấu hình mà không báo gì.
        let dir = std::env::temp_dir();
        let path = dir.join(format!("kareader_broken_{}.json", std::process::id()));
        fs::write(&path, "{ đây không phải json").expect("ghi fixture");

        assert!(read_config(&path).is_none(), "JSON hỏng phải trả None");
        assert!(!path.exists(), "file hỏng phải được rename thành backup");

        let backup = fs::read_dir(&dir)
            .expect("đọc temp dir")
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .find(|p| {
                p.file_name()
                    .map(|n| {
                        let n = n.to_string_lossy();
                        n.starts_with("kareader_broken_") && n.contains(".json.broken-")
                    })
                    .unwrap_or(false)
            });
        assert!(backup.is_some(), "phải có file backup .json.broken-<ts>");
        if let Some(b) = backup {
            let _ = fs::remove_file(b);
        }
    }
}
