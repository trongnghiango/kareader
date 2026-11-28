//! Vị trí và khoá cache dùng chung (cover sách, trang PDF).
//!
//! Dùng bởi `features/library` (cover) và `features/reader` (trang PDF) nên nằm
//! ở `shared/`. Khoá cache = hash(path, size, mtime): file đổi thì key đổi, nên
//! không cần invalidate bằng tay.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub fn dir() -> PathBuf {
    // Resolve 1 lần/process. Nếu cache dir của user không ghi được (home chỉ
    // đọc, container, sandbox), rơi về temp dir thay vì làm vỡ cover/PDF.
    static DIR: OnceLock<PathBuf> = OnceLock::new();

    DIR.get_or_init(|| {
        let base = dirs::cache_dir().unwrap_or_else(|| {
            let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
            home.join(".cache")
        });
        let primary = base.join("kareader").join("thumbs");
        let fallback = std::env::temp_dir().join("kareader").join("thumbs");

        for candidate in [primary, fallback] {
            let _ = fs::create_dir_all(&candidate);
            let probe = candidate.join(format!(".probe-{}", std::process::id()));
            if File::create(&probe).is_ok() {
                let _ = fs::remove_file(&probe);
                return candidate;
            }
        }
        std::env::temp_dir()
    })
    .clone()
}

pub fn file_key(path: &Path) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    if let Ok(meta) = path.metadata() {
        meta.len().hash(&mut hasher);
        if let Ok(mtime) = meta.modified() {
            mtime.hash(&mut hasher);
        }
    }
    format!("{:016x}", hasher.finish())
}
