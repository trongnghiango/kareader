//! Đọc metadata của một gói KUAL (.zip) mà không giải nén ra đĩa.

use crate::KualPackageInfo;
use regex::Regex;
use std::fs::File;
use std::io::Read;
use std::path::Path;

pub fn extract_xml_tag(xml: &str, tag: &str) -> Option<String> {
    let pattern = format!(r"(?s)<{tag}[^>]*>(.*?)</{tag}>");
    if let Ok(re) = Regex::new(&pattern) {
        if let Some(caps) = re.captures(xml) {
            let val = caps.get(1)?.as_str().trim();
            let cleaned = if val.starts_with("<![CDATA[") && val.ends_with("]]>") {
                &val[9..val.len() - 3]
            } else {
                val
            };
            return Some(cleaned.trim().to_string());
        }
    }
    None
}

pub fn inspect(zip_path: String) -> Result<KualPackageInfo, String> {
    let path = Path::new(&zip_path);
    if !path.exists() {
        return Err(format!("File không tồn tại: {}", zip_path));
    }

    let file = File::open(path).map_err(|e| format!("Không thể mở file ZIP: {}", e))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("File ZIP không hợp lệ: {}", e))?;

    let mut config_xml_content: Option<String> = None;
    let mut config_xml_path: Option<String> = None;
    let mut total_size_bytes = 0u64;
    let mut file_count = 0usize;
    let mut has_binary = false;
    let mut has_database = false;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| format!("Lỗi đọc mục trong file ZIP: {}", e))?;
        let entry_name = entry.name().to_string();

        if !entry.is_dir() {
            file_count += 1;
            total_size_bytes += entry.size();

            let lower = entry_name.to_lowercase();
            if lower.ends_with(".db") || lower.ends_with(".sqlite") || lower.ends_with(".sqlite3") {
                has_database = true;
            }
            if lower.contains("/bin/") || lower.starts_with("bin/") || lower.ends_with(".sh") {
                has_binary = true;
            }

            if entry_name.ends_with("config.xml") {
                let mut content = String::new();
                if entry.read_to_string(&mut content).is_ok() {
                    config_xml_content = Some(content);
                    config_xml_path = Some(entry_name.clone());
                }
            }
        }
    }

    let xml = config_xml_content.ok_or_else(|| {
        "Tệp ZIP không phải là KUAL Extension hợp lệ (không tìm thấy config.xml)".to_string()
    })?;

    let raw_folder = if let Some(ref c_path) = config_xml_path {
        let parts: Vec<&str> = c_path.split('/').filter(|s| !s.is_empty()).collect();
        if parts.len() >= 2 {
            if parts[0] == "extensions" && parts.len() >= 3 {
                parts[1].to_string()
            } else {
                parts[0].to_string()
            }
        } else {
            path.file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "kual_app".to_string())
                .replace("-kual", "")
                .replace("_kual", "")
        }
    } else {
        "kual_app".to_string()
    };

    let folder_name: String = raw_folder
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    let folder_name = if folder_name.is_empty() {
        "kual_app".to_string()
    } else {
        folder_name
    };

    let name = extract_xml_tag(&xml, "name").unwrap_or_else(|| folder_name.clone());
    let version = extract_xml_tag(&xml, "version").unwrap_or_else(|| "1.0.0".to_string());
    let author = extract_xml_tag(&xml, "author").unwrap_or_else(|| "Unknown".to_string());
    let id = extract_xml_tag(&xml, "id").unwrap_or_else(|| format!("kual.extension.{}", folder_name));
    let description = extract_xml_tag(&xml, "description");

    Ok(KualPackageInfo {
        name,
        version,
        author,
        id,
        folder_name,
        file_count,
        total_size_bytes,
        has_binary,
        has_database,
        zip_path,
        description,
    })
}
