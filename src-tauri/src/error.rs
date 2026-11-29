//! Kiểu lỗi ở biên giới IPC.
//!
//! Trước đây mọi command trả `Result<T, String>`: mất thông tin về loại lỗi,
//! nên frontend chỉ có thể hiện chuỗi và không phân biệt được "file không tồn
//! tại" với "không có quyền" hay "host key đổi".
//!
//! `AppError` mang **code** + **message**. Nó serialize thành *chuỗi message*
//! (không phải object) để hợp đồng với frontend không đổi: `String(e)` vẫn cho
//! ra đúng câu tiếng Việt như trước, còn code dùng được ở phía Rust và có thể
//! đưa lên UI sau này mà không phải phá contract.
//!
//! Phạm vi: chỉ biên giới command. Các service bên trong vẫn trả `String` với
//! câu chữ cụ thể của chúng — chuyển toàn bộ 42 chữ ký bên trong là việc lớn
//! với lợi ích thấp (xem docs/roadmap.md).

use serde::ser::{Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    NotFound,
    PermissionDenied,
    InvalidInput,
    Network,
    Format,
    Internal,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::NotFound => "NOT_FOUND",
            ErrorCode::PermissionDenied => "PERMISSION_DENIED",
            ErrorCode::InvalidInput => "INVALID_INPUT",
            ErrorCode::Network => "NETWORK",
            ErrorCode::Format => "FORMAT",
            ErrorCode::Internal => "INTERNAL",
        }
    }
}

#[derive(Debug, Clone)]
pub struct AppError {
    code: ErrorCode,
    message: String,
}

impl AppError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Internal, message)
    }

    pub fn code(&self) -> ErrorCode {
        self.code
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for AppError {}

/// Serialize thành **chuỗi message**: frontend đang dùng `String(e)` nên không
/// được đổi thành object (sẽ hiện "[object Object]").
impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.message)
    }
}

/// Phân loại từ câu chữ. Service bên trong đã viết câu tiếng Việt cụ thể, nên
/// đây là chỗ duy nhất gán code mà không phải sửa 56 điểm `map_err`.
impl From<String> for AppError {
    fn from(message: String) -> Self {
        let lower = message.to_lowercase();
        let code = if lower.contains("không tồn tại") || lower.contains("không tìm thấy") {
            ErrorCode::NotFound
        } else if lower.contains("quyền") || lower.contains("permission denied") {
            ErrorCode::PermissionDenied
        } else if lower.contains("host key")
            || lower.contains("kết nối")
            || lower.contains("ssh")
            || lower.contains("sftp")
        {
            ErrorCode::Network
        } else if lower.contains("không hợp lệ")
            || lower.contains("không an toàn")
            || lower.contains("không dùng được")
        {
            ErrorCode::InvalidInput
        } else if lower.contains("epub") || lower.contains("zip") || lower.contains("lỗi đọc file nén")
        {
            ErrorCode::Format
        } else {
            ErrorCode::Internal
        };
        Self::new(code, message)
    }
}

impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> Self {
        use std::io::ErrorKind;
        let code = match error.kind() {
            ErrorKind::NotFound => ErrorCode::NotFound,
            ErrorKind::PermissionDenied => ErrorCode::PermissionDenied,
            _ => ErrorCode::Internal,
        };
        Self::new(code, error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_messages_into_codes() {
        let cases = [
            ("File không tồn tại: /x", ErrorCode::NotFound),
            ("Không tìm thấy trang ảnh yêu cầu", ErrorCode::NotFound),
            ("Không thể xác thực SSH với user 'root'", ErrorCode::Network),
            ("Host key của 1.2.3.4:2222 đã thay đổi", ErrorCode::Network),
            ("Chỉ được gửi file nằm trong thư viện sách", ErrorCode::Internal),
            ("Địa chỉ Kindle không hợp lệ: x", ErrorCode::InvalidInput),
            ("Không thể mở sách EPUB: x", ErrorCode::Format),
            ("chuyện gì đó", ErrorCode::Internal),
        ];
        for (message, expected) in cases {
            let err = AppError::from(message.to_string());
            assert_eq!(err.code(), expected, "message: {message}");
            assert_eq!(err.message(), message, "message phải giữ nguyên");
        }
    }

    #[test]
    fn io_error_kind_is_preserved() {
        let not_found = AppError::from(std::io::Error::new(std::io::ErrorKind::NotFound, "x"));
        assert_eq!(not_found.code(), ErrorCode::NotFound);

        let denied = AppError::from(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "x",
        ));
        assert_eq!(denied.code(), ErrorCode::PermissionDenied);
    }

    #[test]
    fn serializes_as_a_plain_string() {
        let json = serde_json::to_string(&AppError::internal("lỗi gì đó")).expect("serialize");
        assert_eq!(json, "\"lỗi gì đó\"", "phải là chuỗi, không phải object");
    }
}
