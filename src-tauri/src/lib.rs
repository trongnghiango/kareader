use tauri::Manager;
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


#[tauri::command]
async fn test_kindle_connection(
    state: tauri::State<'_, AppState>,
    ip: String,
    port: u16,
    user: Option<String>,
    password: Option<String>,
) -> Result<String, AppError> {
    let password = settings::resolve_password(password, &state.settings());
    crate::shared::blocking::run(move || {
        sync_service::test_connection(ip, port, user, Some(password))
    })
    .await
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
    crate::features::library::path_guard::ensure_inside(Path::new(&settings.local_library_dir), &local_path)?;
    let password = settings::resolve_password(password, &settings);

    crate::shared::blocking::run(move || {
        sync_service::send_book(ip, port, user, Some(password), remote_dir, local_path)
    })
    .await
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
    let password = settings::resolve_password(password, &settings);

    crate::shared::blocking::run(move || {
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
}

#[tauri::command]
async fn inspect_kual_zip(zip_path: String) -> Result<KualPackageInfo, AppError> {
    crate::shared::blocking::run(move || {
        crate::features::kual::package::inspect(zip_path)
    })
    .await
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
    crate::shared::blocking::run(move || {
        crate::features::kual::installer::install(ip, port, user, password, zip_path, preserve_db)
    })
    .await
}

#[tauri::command]
async fn read_text_file(path: String) -> Result<String, AppError> {
    crate::shared::blocking::run(move || crate::features::documents::io::read(path))
        .await
}


#[tauri::command]
async fn save_markdown_file(path: String, content: String) -> Result<String, AppError> {
    crate::shared::blocking::run(move || crate::features::documents::io::write(path, content))
        .await
}


#[tauri::command]
async fn import_file_to_library(
    state: tauri::State<'_, AppState>,
    source_path: String,
) -> Result<String, AppError> {
    let settings = state.settings();
    crate::shared::blocking::run(move || {
        crate::features::library::service::import(&settings, source_path)
    })
    .await
}


#[tauri::command]
async fn scan_library(
    state: tauri::State<'_, AppState>,
    custom_dir: Option<String>,
) -> Result<Vec<BookMetadata>, AppError> {
    let settings = state.settings();
    crate::shared::blocking::run(move || {
        crate::features::library::service::scan(&settings, custom_dir)
    })
    .await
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
    crate::shared::blocking::run(move || {
        crate::features::documents::epub_export::export(title, author, markdown_content, save_path, library_dir)
    })
    .await
}



/// Mở một tệp theo đường dẫn, **không** chép vào thư viện.
///
/// Đây là đường vào dùng chung cho menu "Mở tệp", palette `Ctrl+P`, tham số
/// dòng lệnh và "Open with" của trình quản lý tệp. Trả `OpenTarget` để UI quyết
/// định mở ở editor hay reader; app không tự quyết thay người dùng.
#[tauri::command]
fn open_document(
    state: tauri::State<'_, AppState>,
    path: String,
) -> Result<OpenTarget, AppError> {
    let settings = state.settings();
    crate::features::documents::open_target::classify(&path, std::path::Path::new(&settings.local_library_dir))
        .map_err(AppError::from)
}

/// Đường dẫn lấy từ dòng lệnh (`kareader ./note.md`), đã dọn một lần lúc khởi
/// động. UI gọi đúng một lần khi mount để mở tệp người dùng chỉ định.
fn startup_path() -> Option<String> {
    static ARG: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    ARG.get_or_init(|| {
        std::env::args()
            .skip(1)
            // Bỏ qua cờ của chính app và cờ Chromium/WebKit hay xuất hiện.
            .find(|a| !a.starts_with('-'))
            .filter(|a| std::path::Path::new(a).exists())
    })
    .clone()
}

#[tauri::command]
fn initial_document_path() -> Option<String> {
    startup_path()
}

/// Bảng định dạng là nguồn duy nhất; frontend đọc từ đây thay vì tự liệt kê.
#[tauri::command]
fn list_formats() -> Vec<FormatInfo> {
    crate::features::reader::formats::FORMATS
        .iter()
        .map(|f| FormatInfo {
            ext: f.ext.to_string(),
            viewer: match f.viewer {
                crate::features::reader::formats::Viewer::Flow => "flow".to_string(),
                crate::features::reader::formats::Viewer::Paged => "paged".to_string(),
                crate::features::reader::formats::Viewer::Unsupported => "unsupported".to_string(),
            },
            can_edit: f.can_edit,
            in_library: f.in_library,
        })
        .collect()
}

#[tauri::command]
async fn open_book_reader(path: String) -> Result<ReaderSession, AppError> {
    crate::shared::blocking::run(move || open_book_reader_blocking(path))
        .await
}

fn open_book_reader_blocking(path: String) -> Result<ReaderSession, String> {
    crate::features::reader::dispatch::open(&path)
}

/// Lớp chữ của một trang PDF (1-based), để chọn/copy/tìm được chữ trên trang
/// đã vẽ thành ảnh. PDF scan trả mảng rỗng — đó không phải lỗi.
#[tauri::command]
async fn get_pdf_text(
    path: String,
    page: usize,
) -> Result<Vec<TextWord>, AppError> {
    crate::shared::blocking::run(move || {
        crate::features::reader::pdf::text_layer(std::path::Path::new(&path), page).map(|words| {
            words
                .into_iter()
                .map(|w| TextWord {
                    x: w.x,
                    y: w.y,
                    w: w.w,
                    h: w.h,
                    text: w.text,
                })
                .collect()
        })
    })
    .await
}

#[tauri::command]
async fn get_book_chapter(path: String, chapter_index: usize) -> Result<ReaderChapter, AppError> {
    crate::shared::blocking::run(move || get_book_chapter_blocking(path, chapter_index))
        .await
}

fn get_book_chapter_blocking(path: String, chapter_index: usize) -> Result<ReaderChapter, String> {
    crate::features::reader::dispatch::chapter(&path, chapter_index)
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
            list_formats,
            open_document,
            initial_document_path,
            open_book_reader,
            get_book_chapter,
            get_pdf_text,
            inspect_kual_zip,
            install_kual_extension
        ])
        .run(tauri::generate_context!())
        .expect("error while running kareader application");
}

#[cfg(test)]
mod tests;
