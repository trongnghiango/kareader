//! Policy của việc đồng bộ: dò kết nối, gửi 1 file, gửi markdown (thành .md
//! hoặc đóng gói .epub trước khi gửi).
//!
//! Cơ chế SSH/SFTP nằm ở `shared::sftp`; file này chỉ quyết định *cái gì* được
//! gửi và *đi đâu*, nên không chứa TcpStream/Session.

use crate::shared::sftp::{self as sftp_ops, ConnectFail, Timeouts};
use crate::TransferResult;
use std::path::Path;

pub fn test_connection(
    ip: String,
    port: u16,
    user: Option<String>,
    password: Option<String>,
) -> Result<String, String> {
    let addr = format!("{}:{}", ip, port);

    let mut sess = sftp_ops::connect(&ip, port, Timeouts::PROBE).map_err(|e| match e {
        ConnectFail::InvalidAddress(d) => format!("Địa chỉ IP không hợp lệ: {}", d),
        ConnectFail::Unreachable(d) => format!("Không thể kết nối tới KOReader tại {}: {}", addr, d),
        ConnectFail::Handshake(d) => format!("SSH Handshake thất bại: {}", d),
        ConnectFail::HostKeyChanged(m) => m,
    })?;

    let username = user.unwrap_or_else(|| "root".to_string());
    let pw = password.unwrap_or_default();
    sftp_ops::authenticate(&mut sess, &username, &pw)?;

    Ok(format!(
        "Đã kết nối và xác thực thành công tới KOReader ({})!",
        addr
    ))
}

pub fn send_book(
    ip: String,
    port: u16,
    user: Option<String>,
    password: Option<String>,
    remote_dir: String,
    local_path: String,
) -> Result<TransferResult, String> {
    let path = Path::new(&local_path);
    if !path.exists() {
        return Err(format!("File không tồn tại: {}", local_path));
    }

    let filename = path
        .file_name()
        .ok_or_else(|| "Tên file không hợp lệ".to_string())?
        .to_string_lossy()
        .to_string();

    let addr = format!("{}:{}", ip, port);
    let mut sess = sftp_ops::connect(&ip, port, Timeouts::TRANSFER).map_err(|e| match e {
        ConnectFail::InvalidAddress(d) => format!("Địa chỉ Kindle không hợp lệ: {}", d),
        ConnectFail::Unreachable(d) => format!(
            "Không kết nối được tới Kindle tại {}: {}. Vui lòng kiểm tra màn hình Kindle có sáng và đã bật SSH Server trong KOReader chưa.",
            addr, d
        ),
        ConnectFail::Handshake(d) => format!("SSH handshake thất bại: {}", d),
        ConnectFail::HostKeyChanged(m) => m,
    })?;

    let username = user.unwrap_or_else(|| "root".to_string());
    let pw = password.unwrap_or_default();
    sftp_ops::authenticate(&mut sess, &username, &pw)?;

    let channel = sess
        .sftp()
        .map_err(|e| format!("Không mở được SFTP channel: {}", e))?;
    sftp_ops::mkdir_p(&channel, &remote_dir);

    let remote_file_path = format!("{}/{}", remote_dir.trim_end_matches('/'), filename);
    let bytes_sent = sftp_ops::upload_file(&channel, path, &remote_file_path)?;

    Ok(TransferResult {
        success: true,
        filename,
        bytes_sent,
        message: format!(
            "Đã đồng bộ {} bytes sang Kindle ({})",
            bytes_sent, remote_file_path
        ),
    })
}
