//! Cài KUAL extension lên Kindle: upload zip, chạy script giải nén từ xa.
//!
//! Script nằm ở `scripts/install_kual.sh` (review được như code, không phải
//! chuỗi 54 dòng nằm trong `format!`). Hai placeholder `__FOLDER__` và
//! `__PRESERVE__` được thay ngay trước khi gửi; `__FOLDER__` đã được validate
//! `[A-Za-z0-9_-]` nên không thể chèn lệnh.

use crate::shared::sftp as sftp_ops;
use crate::KualInstallResult;
use std::io::Read;
use std::path::Path;

/// Script chạy trên Kindle. `include_str!` để nội dung là file thật trong repo.
const INSTALL_SCRIPT: &str = include_str!("../../../scripts/install_kual.sh");

/// Thay placeholder bằng giá trị đã validate.
pub fn render_script(folder: &str, preserve_flag: &str) -> String {
    INSTALL_SCRIPT
        .replace("__FOLDER__", folder)
        .replace("__PRESERVE__", preserve_flag)
}

pub fn install(
    ip: String,
    port: u16,
    user: Option<String>,
    password: Option<String>,
    zip_path: String,
    preserve_db: bool,
) -> Result<KualInstallResult, String> {
    let start_time = std::time::Instant::now();

    // 1. Pre-flight inspect package locally
    let pkg_info = super::package::inspect(zip_path.clone())?;
    let folder_name = &pkg_info.folder_name;

    // Validate folder name against malicious characters
    if folder_name.is_empty() || !folder_name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return Err("Tên thư mục extension chứa ký tự không hợp lệ hoặc không an toàn".to_string());
    }

    let target_dir = format!("/mnt/us/extensions/{}", folder_name);

    // 2. Connect to Kindle SSH/SFTP
    let addr = format!("{}:{}", ip, port);
    let mut sess = sftp_ops::connect(&ip, port, sftp_ops::Timeouts::INSTALL)
        .map_err(|e| match e {
            sftp_ops::ConnectFail::InvalidAddress(d) => format!("Địa chỉ Kindle không hợp lệ: {}", d),
            sftp_ops::ConnectFail::Unreachable(d) => format!(
                "Không kết nối được tới Kindle tại {}: {}. Vui lòng kiểm tra màn hình Kindle có sáng và đã bật SSH Server trong KOReader chưa.",
                addr, d
            ),
            sftp_ops::ConnectFail::Handshake(d) => format!("SSH handshake thất bại: {}", d),
            sftp_ops::ConnectFail::HostKeyChanged(m) => m,
        })?;

    let username = user.unwrap_or_else(|| "root".to_string());
    let pw = password.unwrap_or_default();
    sftp_ops::authenticate(&mut sess, &username, &pw)?;

    // 3. SFTP upload local zip to /tmp/kual_upload.zip
    {
        let channel = sess
            .sftp()
            .map_err(|e| format!("Không mở được SFTP channel: {}", e))?;
        sftp_ops::mkdir_p(&channel, "/tmp");
        sftp_ops::mkdir_p(&channel, "/mnt/us/extensions");
        sftp_ops::upload_file(&channel, Path::new(&zip_path), "/tmp/kual_upload.zip")?;
    }

    // 4. Remote execution via SSH exec channel
    let preserve_flag = if preserve_db { "1" } else { "0" };
    let script = format!("sh -c '{}'", render_script(folder_name, preserve_flag));

    let mut channel = sess.channel_session().map_err(|e| format!("Không thể mở SSH channel: {}", e))?;
    channel.exec(&script).map_err(|e| format!("Không thể thực thi script cài đặt trên Kindle: {}", e))?;

    let mut stdout_str = String::new();
    channel.read_to_string(&mut stdout_str).map_err(|e| format!("Lỗi đọc kết quả cài đặt: {}", e))?;

    let mut stderr_str = String::new();
    let mut stderr_channel = channel.stderr();
    let _ = stderr_channel.read_to_string(&mut stderr_str);

    channel.wait_close().map_err(|e| format!("Lỗi hoàn tất SSH channel: {}", e))?;
    let exit_code = channel.exit_status().unwrap_or(0);

    if exit_code != 0 || !stdout_str.contains("KUAL_INSTALL_SUCCESS") {
        return Err(format!(
            "Lỗi cài đặt KUAL Extension trên Kindle (mã lỗi {}): {} {}",
            exit_code, stdout_str, stderr_str
        ));
    }

    let duration_ms = start_time.elapsed().as_millis() as u64;
    Ok(KualInstallResult {
        success: true,
        message: format!(
            "Đã cài đặt thành công extension '{}' ({}) vào {}!",
            pkg_info.name, pkg_info.version, target_dir
        ),
        target_dir,
        preserved_db: preserve_db && pkg_info.has_database,
        files_extracted: pkg_info.file_count,
        duration_ms,
    })
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_has_no_unresolved_placeholder() {
        let script = render_script("myext", "1");
        assert!(!script.contains("__FOLDER__"));
        assert!(!script.contains("__PRESERVE__"));
        assert!(script.contains(r#"/mnt/us/extensions/myext"#));
        assert!(script.contains(r#"if [ "1" = "1" ]"#));
        assert!(script.contains("KUAL_INSTALL_SUCCESS"));
    }

    #[test]
    fn script_does_not_interpolate_braces() {
        // Nếu quên gỡ escape của format!, script sẽ chứa "{{" và shell sẽ lỗi.
        let script = render_script("x", "0");
        assert!(!script.contains("{{"), "còn escape {{ }} của format!");
        assert!(!script.contains("}}"));
    }
}
