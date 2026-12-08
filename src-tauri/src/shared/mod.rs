//! Hạ tầng dùng chung cho ≥2 feature. Không biết feature nào tồn tại, không
//! chứa policy (gửi cái gì, đi đâu) — chỉ chứa cơ chế.

pub mod blocking;
pub mod cache;
pub mod formats;
pub mod html;
pub mod known_hosts;
pub mod pdf;
pub mod sftp;
