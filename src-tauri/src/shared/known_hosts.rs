//! TOFU (trust on first use) cho host key SSH.
//!
//! Trước đây `handshake()` được gọi trần: không so host key, nên một máy chen
//! giữa trong cùng mạng Wi-Fi nhận được mật khẩu Kindle. Với app này mô hình đe
//! doạ là có thật (dùng Wi-Fi nhà/quán).
//!
//! Lần đầu thấy một địa chỉ thì ghi nhớ khoá (TOFU) và log; lần sau khoá phải
//! khớp, nếu không thì từ chối kết nối. Khoá là public key nên lưu dạng base64
//! là đủ, không cần hash.

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

fn default_path() -> PathBuf {
    crate::settings::config_dir().join("known_hosts.json")
}

pub fn load() -> BTreeMap<String, String> {
    load_from(&default_path())
}

pub fn save(store: &BTreeMap<String, String>) {
    save_to(&default_path(), store)
}

fn load_from(path: &Path) -> BTreeMap<String, String> {
    let Ok(raw) = fs::read_to_string(path) else {
        return BTreeMap::new();
    };
    serde_json::from_str(&raw).unwrap_or_else(|e| {
        eprintln!("[ssh] known_hosts hỏng ({e}), coi như rỗng");
        BTreeMap::new()
    })
}

fn save_to(path: &Path, store: &BTreeMap<String, String>) {
    let Ok(json) = serde_json::to_string_pretty(store) else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, json);
}

/// So host key hiện tại với khoá đã ghi nhớ.
///
/// - Chưa có trong sổ: ghi nhớ (TOFU) và trả `Ok` kèm cờ `true` để nơi gọi log.
/// - Khớp: `Ok(false)`.
/// - Khác: `Err` — từ chối, không gửi mật khẩu.
pub fn verify_or_trust(
    store: &mut BTreeMap<String, String>,
    host: &str,
    key: &[u8],
) -> Result<bool, String> {
    let key_b64 = BASE64.encode(key);
    match store.get(host) {
        Some(existing) if existing == &key_b64 => Ok(false),
        Some(_) => Err(format!(
            "Host key của {host} đã thay đổi. Có thể có máy chen giữa; nếu bạn vừa cài lại KOReader, hãy xoá dòng {host} trong ~/.config/kareader/known_hosts.json rồi thử lại."
        )),
        None => {
            store.insert(host.to_string(), key_b64);
            Ok(true)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_use_is_remembered_then_must_match() {
        let mut store = BTreeMap::new();
        assert_eq!(verify_or_trust(&mut store, "192.168.1.15:2222", b"key-a"), Ok(true));
        assert_eq!(verify_or_trust(&mut store, "192.168.1.15:2222", b"key-a"), Ok(false));

        let err = verify_or_trust(&mut store, "192.168.1.15:2222", b"key-b")
            .expect_err("khoá khác phải bị từ chối");
        assert!(err.contains("Host key"), "{err}");
    }

    #[test]
    fn different_hosts_are_independent() {
        let mut store = BTreeMap::new();
        assert_eq!(verify_or_trust(&mut store, "a:22", b"k1"), Ok(true));
        assert_eq!(verify_or_trust(&mut store, "b:22", b"k2"), Ok(true));
        assert_eq!(store.len(), 2);
    }

    #[test]
    fn roundtrip_survives_save_and_load() {
        let path = std::env::temp_dir().join(format!("kh_{}.json", std::process::id()));
        let mut store = BTreeMap::new();
        store.insert("h:22".to_string(), "abc".to_string());
        save_to(&path, &store);
        assert_eq!(load_from(&path).get("h:22"), Some(&"abc".to_string()));
        let _ = fs::remove_file(path);
    }
}
