//! Chạy tác vụ blocking trên worker thread, chuẩn hoá lỗi về `AppError`.
//!
//! Trước đây mỗi command lặp 3 dòng: `.await`, `map_err(join)`, `map_err(String
//! -> AppError)`. 8 command như vậy chiếm ~24 dòng chỉ để xử lý lỗi.

use crate::error::AppError;

/// `task` trả `Result<T, String>` (giữ nguyên câu chữ của service);
/// lỗi join thread cũng được gói lại thành `AppError::internal`.
pub async fn run<T, F>(task: F) -> Result<T, AppError>
where
    F: FnOnce() -> Result<T, String> + Send + 'static,
    T: Send + 'static,
{
    tauri::async_runtime::spawn_blocking(task)
        .await
        .map_err(|e| AppError::internal(format!("Lỗi tác vụ nền: {}", e)))?
        .map_err(AppError::from)
}
