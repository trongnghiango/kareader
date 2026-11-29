//! SSH/SFTP primitives tới Dropbear trên Kindle KOReader.
//!
//! Dùng bởi cả `features/sync` (gửi sách) và `features/kual` (cài extension),
//! nên nằm ở `shared/`. Trước đây phần connect/handshake/auth bị copy 3 lần và
//! vòng upload bị copy 2 lần trong `lib.rs`.

use ssh2::{OpenFlags, OpenType, Session, Sftp};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{AddrParseError, TcpStream};
use std::path::Path;
use std::time::Duration;

/// Timeout theo từng loại việc: dò kết nối phải nhanh, truyền file phải kiên nhẫn.
pub struct Timeouts {
    pub connect: Duration,
    pub io: Duration,
    pub session_ms: u32,
}

impl Timeouts {
    /// Dò kết nối: fail nhanh để UI không treo lâu.
    pub const PROBE: Self = Self {
        connect: Duration::from_secs(4),
        io: Duration::from_secs(5),
        session_ms: 5_000,
    };

    /// Gửi sách: Kindle ghi flash chậm, cần timeout rộng hơn.
    pub const TRANSFER: Self = Self {
        connect: Duration::from_secs(5),
        io: Duration::from_secs(30),
        session_ms: 30_000,
    };

    /// Cài extension: upload zip + chạy script giải nén trên Kindle.
    pub const INSTALL: Self = Self {
        connect: Duration::from_secs(5),
        io: Duration::from_secs(60),
        session_ms: 60_000,
    };
}

/// Lỗi kết nối tách khỏi phần xác thực để mỗi caller tự đặt thông điệp phù hợp
/// ngữ cảnh (dò kết nối vs gửi sách vs cài extension).
pub enum ConnectFail {
    InvalidAddress(AddrParseError),
    Unreachable(std::io::Error),
    Handshake(ssh2::Error),
    /// Host key khác lần đầu thấy host này — có thể bị chen giữa.
    HostKeyChanged(String),
}

pub fn connect(ip: &str, port: u16, timeouts: Timeouts) -> Result<Session, ConnectFail> {
    let addr = format!("{}:{}", ip, port);

    let socket = TcpStream::connect_timeout(
        &addr
            .parse()
            .map_err(ConnectFail::InvalidAddress)?,
        timeouts.connect,
    )
    .map_err(ConnectFail::Unreachable)?;

    let _ = socket.set_nodelay(true);
    let _ = socket.set_read_timeout(Some(timeouts.io));
    let _ = socket.set_write_timeout(Some(timeouts.io));

    let mut sess = Session::new().map_err(ConnectFail::Handshake)?;
    sess.set_tcp_stream(socket);
    sess.set_timeout(timeouts.session_ms);
    sess.handshake().map_err(ConnectFail::Handshake)?;

    // TOFU: lần đầu ghi nhớ host key, lần sau bắt buộc khớp trước khi gửi mật khẩu.
    if let Some((key, _)) = sess.host_key() {
        let key = key.to_vec();
        let mut store = super::known_hosts::load();
        match super::known_hosts::verify_or_trust(&mut store, &addr, &key) {
            Ok(true) => {
                eprintln!("[ssh] lần đầu thấy {addr}, đã ghi nhớ host key");
                super::known_hosts::save(&store);
            }
            Ok(false) => {}
            Err(message) => return Err(ConnectFail::HostKeyChanged(message)),
        }
    } else {
        return Err(ConnectFail::HostKeyChanged(format!(
            "Máy chủ {addr} không gửi host key"
        )));
    }

    Ok(sess)
}

/// Xác thực theo đúng hành vi cũ: password người dùng → password rỗng → các
/// mật khẩu mặc định của KOReader. Giữ nguyên để không đổi hành vi kết nối.
pub fn authenticate(sess: &mut Session, username: &str, password: &str) -> Result<(), String> {
    let clean_user = if username.trim().is_empty() {
        "root"
    } else {
        username.trim()
    };

    let _ = sess.auth_methods(clean_user);
    if sess.authenticated() {
        return Ok(());
    }

    let clean_pw = password.trim();
    if sess.userauth_password(clean_user, clean_pw).is_ok() && sess.authenticated() {
        return Ok(());
    }

    if !clean_pw.is_empty()
        && sess.userauth_password(clean_user, "").is_ok()
        && sess.authenticated()
    {
        return Ok(());
    }

    for fallback in ["", "koreader", "root", "mario"] {
        if sess.userauth_password(clean_user, fallback).is_ok() && sess.authenticated() {
            return Ok(());
        }
    }

    if !sess.authenticated() {
        return Err(format!(
            "Không thể xác thực SSH với user '{}'. Vui lòng kiểm tra lại cấu hình.",
            clean_user
        ));
    }

    Ok(())
}

/// `mkdir -p` trên remote (mỗi lần lỗi bị bỏ qua vì thư mục có thể đã tồn tại).
pub fn mkdir_p(sftp: &Sftp, remote_dir: &str) {
    let clean = remote_dir.trim_end_matches('/');
    let mut current = String::new();
    for part in clean.split('/') {
        if part.is_empty() {
            current.push('/');
            continue;
        }
        if !current.ends_with('/') {
            current.push('/');
        }
        current.push_str(part);
        let _ = sftp.mkdir(Path::new(&current), 0o755);
    }
}

/// Ghi đè file remote theo chunk 16 KB.
///
/// 16 KB là mức an toàn cho cả maxlen packet của libssh2 (30 KB) và Dropbear.
/// Trả về số byte đã ghi.
pub fn upload_file(sftp: &Sftp, local: &Path, remote_path: &str) -> Result<u64, String> {
    let mut remote_file = sftp
        .open_mode(
            Path::new(remote_path),
            OpenFlags::WRITE | OpenFlags::CREATE | OpenFlags::TRUNCATE,
            0o644,
            OpenType::File,
        )
        .map_err(|e| format!("Không thể tạo/mở file trên Kindle ({}): {}", remote_path, e))?;

    let mut local_file = File::open(local).map_err(|e| e.to_string())?;
    let mut buffer = [0u8; 16 * 1024];
    let mut total_written = 0u64;

    loop {
        let bytes_read = local_file.read(&mut buffer).map_err(|e| e.to_string())?;
        if bytes_read == 0 {
            break;
        }
        let mut slice = &buffer[..bytes_read];
        while !slice.is_empty() {
            let written = remote_file.write(slice).map_err(|e| {
                format!(
                    "Lỗi ghi dữ liệu SFTP (đã truyền {} bytes): {}",
                    total_written, e
                )
            })?;
            if written == 0 {
                return Err(format!(
                    "SFTP connection stalled sau khi truyền {} bytes",
                    total_written
                ));
            }
            slice = &slice[written..];
            total_written += written as u64;
        }
    }

    let _ = remote_file.flush();
    Ok(total_written)
}
