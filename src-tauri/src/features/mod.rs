//! Nghiệp vụ chia theo **feature dọc**, không phải theo layer ngang.
//!
//! Mỗi feature tự chứa `command` (adapter IPC, mỏng) → `service` (policy) →
//! adapter chạm OS. Không feature nào được import feature khác (luật L2 trong
//! `docs/architecture/LEARNING-MAP.md`); thứ dùng chung nằm ở crate root
//! (`error.rs`, `state.rs`) hoặc trong chính feature sở hữu nó.

pub mod documents;
pub mod fonts;
pub mod kual;
pub mod library;
pub mod reader;
pub mod sync;
pub mod theme;
