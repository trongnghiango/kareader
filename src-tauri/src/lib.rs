use tauri::Manager;
use std::fs;
use std::path::{Path, PathBuf};
use crate::features::sync::service as sync_service;
use state::AppState;
mod features;
mod settings;
mod shared;
mod state;

mod error;
mod dto;
pub use dto::*;
pub use error::{AppError, ErrorCode};

#[tauri::command]
async fn get_system_fonts() -> Vec<String> {
    tauri::async_runtime::spawn_blocking(crate::features::fonts::system::load)
        .await
        .unwrap_or_else(|_| vec!["monospace".to_string()])
}


#[tauri::command]
fn load_omarchy_theme() -> OmarchyTheme {
    crate::features::theme::omarchy::load()
}

#[tauri::command]
fn load_settings(state: tauri::State<'_, AppState>) -> AppSettings {
    // Frontend không bao giờ nhận mật khẩu: nó chỉ cần biết "đã cấu hình chưa"
    // qua độ dài chuỗi. Command nào cần mật khẩu thì đọc từ State.
    let mut settings = state.settings();
    settings.kindle_password.clear();
    settings
}

#[tauri::command]
fn save_settings(
    state: tauri::State<'_, AppState>,
    settings: AppSettings,
) -> Result<String, AppError> {
    let normalized = crate::settings::normalize(settings);
    let message = crate::settings::save(&normalized).map_err(AppError::from)?;
    state.set_settings(normalized);
    Ok(message)
}


/// Chỉ cho phép gửi file nằm trong thư viện: chặn việc lợi dụng command này để
/// đẩy file bất kỳ (vd `~/.ssh/id_ed25519`) lên một host do JS chỉ định.
fn ensure_inside_library(library_dir: &Path, path: &str) -> Result<(), String> {
    let base = library_dir
        .canonicalize()
        .map_err(|e| format!("Thư mục thư viện không dùng được: {}", e))?;
    let target = Path::new(path)
        .canonicalize()
        .map_err(|_| format!("File không tồn tại: {}", path))?;
    if target.starts_with(&base) {
        Ok(())
    } else {
        Err("Chỉ được gửi file nằm trong thư viện sách".to_string())
    }
}

/// Mật khẩu do frontend gửi lên thường rỗng (nó không được nhận mật khẩu nữa);
/// khi đó dùng mật khẩu đã lưu trong State.
fn resolve_password(incoming: Option<String>, stored: &AppSettings) -> String {
    match incoming {
        Some(p) if !p.trim().is_empty() => p,
        _ => stored.kindle_password.clone(),
    }
}

#[tauri::command]
async fn test_kindle_connection(
    state: tauri::State<'_, AppState>,
    ip: String,
    port: u16,
    user: Option<String>,
    password: Option<String>,
) -> Result<String, AppError> {
    let password = resolve_password(password, &state.settings());
    tauri::async_runtime::spawn_blocking(move || {
        sync_service::test_connection(ip, port, user, Some(password))
    })
    .await
    .map_err(|e| AppError::internal(format!("Lỗi tác vụ nền: {}", e)))?
    .map_err(AppError::from)
}



#[tauri::command]
async fn send_book_to_kindle(
    state: tauri::State<'_, AppState>,
    ip: String,
    port: u16,
    user: Option<String>,
    password: Option<String>,
    remote_dir: String,
    local_path: String,
) -> Result<TransferResult, AppError> {
    let settings = state.settings();
    ensure_inside_library(Path::new(&settings.local_library_dir), &local_path)?;
    let password = resolve_password(password, &settings);

    tauri::async_runtime::spawn_blocking(move || {
        sync_service::send_book(ip, port, user, Some(password), remote_dir, local_path)
    })
    .await
    .map_err(|e| AppError::internal(format!("Lỗi tác vụ nền: {}", e)))?
    .map_err(AppError::from)
}


// Hợp đồng IPC với FE là danh sách tham số phẳng (mỗi khoá là 1 field JSON).
// Gộp thành struct ở đây sẽ phải đổi phía TS; việc đó thuộc nhát B4.
// Hợp đồng IPC với FE là danh sách tham số phẳng (mỗi khoá là 1 field JSON).
// Gộp thành struct ở đây sẽ phải đổi phía TS; việc đó thuộc nhát B4.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
async fn send_markdown_to_kindle(
    state: tauri::State<'_, AppState>,
    ip: String,
    port: u16,
    user: Option<String>,
    password: Option<String>,
    remote_dir: String,
    title: String,
    author: String,
    content: String,
    as_epub: bool,
) -> Result<TransferResult, AppError> {
    let settings = state.settings();
    let library_dir = PathBuf::from(&settings.local_library_dir);
    let password = resolve_password(password, &settings);

    tauri::async_runtime::spawn_blocking(move || {
        // Command là nơi duy nhất nối 2 feature: documents chuẩn bị file, sync
        // gửi file. Không feature nào import feature kia (luật L2).
        let local_path =
            crate::features::documents::service::prepare_for_send(
                &title, &author, &content, as_epub, &library_dir,
            )
            ?;
        sync_service::send_book(
            ip,
            port,
            user,
            Some(password),
            remote_dir,
            local_path.to_string_lossy().to_string(),
        )
    })
    .await
    .map_err(|e| AppError::internal(format!("Lỗi tác vụ nền: {}", e)))?
    .map_err(AppError::from)
}

#[tauri::command]
async fn inspect_kual_zip(zip_path: String) -> Result<KualPackageInfo, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::features::kual::package::inspect(zip_path)
    })
    .await
    .map_err(|e| AppError::internal(format!("Lỗi tác vụ nền: {}", e)))?
    .map_err(AppError::from)
}

#[tauri::command]
async fn install_kual_extension(
    ip: String,
    port: u16,
    user: Option<String>,
    password: Option<String>,
    zip_path: String,
    preserve_db: bool,
) -> Result<KualInstallResult, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::features::kual::installer::install(ip, port, user, password, zip_path, preserve_db)
    })
    .await
    .map_err(|e| AppError::internal(format!("Lỗi tác vụ nền: {}", e)))?
    .map_err(AppError::from)
}

#[tauri::command]
async fn read_text_file(path: String) -> Result<String, AppError> {
    tauri::async_runtime::spawn_blocking(move || crate::features::documents::io::read(path))
        .await
        .map_err(|e| AppError::internal(format!("Lỗi tác vụ nền: {}", e)))?
        .map_err(AppError::from)
}


#[tauri::command]
async fn save_markdown_file(path: String, content: String) -> Result<String, AppError> {
    tauri::async_runtime::spawn_blocking(move || crate::features::documents::io::write(path, content))
        .await
        .map_err(|e| AppError::internal(format!("Lỗi tác vụ nền: {}", e)))?
        .map_err(AppError::from)
}


#[tauri::command]
async fn import_file_to_library(
    state: tauri::State<'_, AppState>,
    source_path: String,
) -> Result<String, AppError> {
    let settings = state.settings();
    tauri::async_runtime::spawn_blocking(move || {
        crate::features::library::service::import(&settings, source_path)
    })
    .await
    .map_err(|e| AppError::internal(format!("Lỗi tác vụ nền: {}", e)))?
    .map_err(AppError::from)
}


#[tauri::command]
async fn scan_library(
    state: tauri::State<'_, AppState>,
    custom_dir: Option<String>,
) -> Result<Vec<BookMetadata>, AppError> {
    let settings = state.settings();
    tauri::async_runtime::spawn_blocking(move || {
        crate::features::library::service::scan(&settings, custom_dir)
    })
    .await
    .map_err(|e| AppError::internal(format!("Lỗi tác vụ nền: {}", e)))?
    .map_err(AppError::from)
}


#[tauri::command]
async fn export_markdown_to_epub(
    state: tauri::State<'_, AppState>,
    title: String,
    author: String,
    markdown_content: String,
    save_path: Option<String>,
) -> Result<String, AppError> {
    let library_dir = PathBuf::from(&state.settings().local_library_dir);
    tauri::async_runtime::spawn_blocking(move || {
        crate::features::documents::epub_export::export(title, author, markdown_content, save_path, library_dir)
    })
    .await
    .map_err(|e| AppError::internal(format!("Lỗi tác vụ nền: {}", e)))?
    .map_err(AppError::from)
}



#[tauri::command]
async fn open_book_reader(path: String) -> Result<ReaderSession, AppError> {
    tauri::async_runtime::spawn_blocking(move || open_book_reader_blocking(path))
        .await
        .map_err(|e| AppError::internal(format!("Lỗi tác vụ nền: {}", e)))?
        .map_err(AppError::from)
}

fn open_book_reader_blocking(path: String) -> Result<ReaderSession, String> {
    use crate::features::reader;

    let p = Path::new(&path);
    if !p.exists() {
        return Err(format!("Tệp không tồn tại: {}", path));
    }
    let ext = p
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    let filename = p
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    if ext == "epub" {
        let book = reader::epub::open(p, &filename)?;
        Ok(ReaderSession {
            path,
            filename,
            title: book.title,
            author: book.author,
            format: ext,
            total_chapters: book.total_chapters,
            current_chapter: 0,
            toc: book.toc,
            chapter_html: book.first_chapter_html,
            raw_text: None,
        })
    } else if ext == "md" {
        let content = fs::read_to_string(p).map_err(|e| e.to_string())?;
        let doc = reader::markdown::parse(&filename, &content);
        Ok(ReaderSession {
            path,
            filename,
            title: doc.title,
            author: "Tài liệu Markdown".to_string(),
            format: ext,
            total_chapters: 1,
            current_chapter: 0,
            toc: doc.toc,
            chapter_html: doc.html,
            raw_text: Some(content),
        })
    } else if ext == "cbz" {
        let book = reader::cbz::open(p)?;
        let title = filename.clone();
        Ok(ReaderSession {
            path,
            filename,
            title,
            author: "Manga / Truyện tranh".to_string(),
            format: ext,
            total_chapters: book.total_pages,
            current_chapter: 0,
            toc: book.toc,
            chapter_html: book.first_page_html,
            raw_text: None,
        })
    } else if ext == "pdf" {
        let book = reader::pdf::open(p)?;
        Ok(ReaderSession {
            path,
            filename,
            title: book.title,
            author: book.author,
            format: ext,
            total_chapters: book.total_pages,
            current_chapter: 0,
            toc: book.toc,
            chapter_html: book.first_page_html,
            raw_text: None,
        })
    } else {
        let doc = reader::txt::open(p)?;
        let title = filename.clone();
        Ok(ReaderSession {
            path,
            filename,
            title,
            author: "Tài liệu văn bản".to_string(),
            format: ext,
            total_chapters: 1,
            current_chapter: 0,
            toc: doc.toc,
            chapter_html: doc.html,
            raw_text: Some(doc.raw),
        })
    }
}

#[tauri::command]
async fn get_book_chapter(path: String, chapter_index: usize) -> Result<ReaderChapter, AppError> {
    tauri::async_runtime::spawn_blocking(move || get_book_chapter_blocking(path, chapter_index))
        .await
        .map_err(|e| AppError::internal(format!("Lỗi tác vụ nền: {}", e)))?
        .map_err(AppError::from)
}

fn get_book_chapter_blocking(path: String, chapter_index: usize) -> Result<ReaderChapter, String> {
    use crate::features::reader;

    let p = Path::new(&path);
    if !p.exists() {
        return Err(format!("Tệp không tồn tại: {}", path));
    }
    let ext = p
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();

    if ext == "epub" {
        reader::epub::chapter(p, chapter_index)
    } else if ext == "cbz" {
        reader::cbz::chapter(p, chapter_index)
    } else if ext == "pdf" {
        reader::pdf::chapter(p, chapter_index)
    } else {
        // md/txt: toàn bộ tài liệu là một "chương" duy nhất.
        open_book_reader_blocking(path).map(|s| ReaderChapter {
            chapter_index: 0,
            title: s.title,
            html: s.chapter_html,
        })
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // Nạp cấu hình đúng một lần: trước đây mỗi command tự gọi
            // load_settings() (đọc + ghi 2 file JSON + read_dir mỗi lần).
            app.manage(AppState::new(settings::load()));
            Ok(())
        })
        // Ảnh trang sách phục vụ qua `book://` thay vì base64 trong HTML.
        .register_uri_scheme_protocol("book", |_app, request| {
            crate::features::reader::assets::handle(request)
        })
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            load_omarchy_theme,
            load_settings,
            save_settings,
            get_system_fonts,
            test_kindle_connection,
            send_book_to_kindle,
            send_markdown_to_kindle,
            read_text_file,
            save_markdown_file,
            import_file_to_library,
            scan_library,
            export_markdown_to_epub,
            open_book_reader,
            get_book_chapter,
            inspect_kual_zip,
            install_kual_extension
        ])
        .run(tauri::generate_context!())
        .expect("error while running kareader application");
}

#[cfg(test)]
mod tests;
