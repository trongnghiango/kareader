//! Lọc HTML lấy từ file người dùng trước khi đưa vào webview.
//!
//! Vì sao bắt buộc: HTML của EPUB (XHTML trong zip) và HTML thô trong Markdown
//! được render vào `dangerouslySetInnerHTML`. Không lọc thì một EPUB/Markdown
//! chứa `<img onerror=...>` sẽ chạy JavaScript trong webview, mà app này bật
//! `withGlobalTauri` — script đó gọi được mọi command Rust (đọc/ghi file, gửi
//! SSH). Đây là chuỗi leo thang ở audit mục S1.
//!
//! Nguyên tắc: allowlist, không blacklist. ammonia tự bỏ `<script>`, `on*`
//! attribute và mọi scheme lạ; ta chỉ mở thêm đúng thứ reader cần.

use std::collections::HashSet;

/// Lọc HTML của một chương/tài liệu.
///
/// Giữ: ảnh (`img` với `src` http/https/**data:**), bảng, danh sách, heading,
/// định dạng chữ, chú thích. Bỏ: script, style attribute, iframe, form, mọi
/// event handler, và mọi URL scheme ngoài danh sách trắng.
pub fn sanitize(html: &str) -> String {
    let mut schemes: HashSet<&'static str> = HashSet::new();
    schemes.insert("http");
    schemes.insert("https");
    // Ảnh trong EPUB được inline thành data URL (xem reader/epub.rs).
    schemes.insert("data");
    // Ảnh phục vụ qua custom protocol của app: `book://localhost/<kind>/<n>`.
    // URL chỉ mang loại + chỉ số, KHÔNG mang đường dẫn tệp, nên một .md độc hại
    // không thể dùng nó để đọc file ngoài phạm vi (xem reader/assets.rs).
    schemes.insert("book");

    let mut builder = ammonia::Builder::default();
    builder
        .add_tags(["img", "figure", "figcaption", "hr"])
        .add_tag_attributes("img", ["src", "alt", "width", "height"])
        // Mục lục của .md cuộn tới `getElementById(anchor)`, nên heading phải giữ
        // `id`. Chỉ heading mới được giữ id: gắn id lên mọi thẻ cho phép tài liệu
        // độc hại đè lên id của chính app (vd. phần tử giao diện).
        .add_tag_attributes("h1", ["id"])
        .add_tag_attributes("h2", ["id"])
        .add_tag_attributes("h3", ["id"])
        .add_tag_attributes("h4", ["id"])
        .add_tag_attributes("h5", ["id"])
        .add_tag_attributes("h6", ["id"])
        .add_url_schemes(schemes);

    builder.clean(html).to_string()
}

#[cfg(test)]
mod tests {
    use super::sanitize;

    #[test]
    fn strips_scripts_and_event_handlers() {
        let dirty = r#"<p onclick="alert(1)">hi</p><script>alert(2)</script><img src="x" onerror="alert(3)">"#;
        let clean = sanitize(dirty);
        assert!(!clean.contains("script"), "script phải bị bỏ: {clean}");
        assert!(!clean.contains("onerror"), "event handler phải bị bỏ: {clean}");
        assert!(!clean.contains("onclick"), "event handler phải bị bỏ: {clean}");
        assert!(clean.contains("hi"));
    }

    #[test]
    fn keeps_data_url_images() {
        // Ảnh bìa/truyện được inline bằng data URL; lọc không được xoá chúng.
        let png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFAAH/q842iQAAAABJRU5ErkJggg==";
        let html = format!(r#"<p><img src="{png}" alt="cover"></p>"#);
        let clean = sanitize(&html);
        assert!(clean.contains("data:image/png;base64"), "ảnh data URL bị xoá: {clean}");
        assert!(clean.contains("alt=\"cover\""));
    }

    #[test]
    fn strips_javascript_urls_and_iframes() {
        let dirty = r#"<a href="javascript:alert(1)">x</a><iframe src="https://evil"></iframe>"#;
        let clean = sanitize(dirty);
        assert!(!clean.contains("javascript:"), "scheme lạ phải bị bỏ: {clean}");
        assert!(!clean.contains("iframe"), "iframe phải bị bỏ: {clean}");
    }

    #[test]
    fn keeps_basic_structure() {
        let html = "<h1>T</h1><p>đoạn</p><ul><li>a</li></ul><table><tr><td>1</td></tr></table>";
        let clean = sanitize(html);
        for tag in ["<h1>", "<p>", "<ul>", "<li>", "<table>", "<td>"] {
            assert!(clean.contains(tag), "mất {tag}: {clean}");
        }
    }
}
