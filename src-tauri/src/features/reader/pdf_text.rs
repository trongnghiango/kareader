//! Lớp chữ của trang PDF.
//!
//! Trang PDF được vẽ thành ảnh, nên mặc định người dùng **không** chọn, không
//! copy, không tìm được chữ. `pdftotext -bbox-layout` cho toạ độ từng từ trong
//! hệ point của PDF; phủ các span trong suốt lên ảnh là cách rẻ nhất để lấy lại
//! khả năng chọn/copy/tìm mà không cần engine render thật (pdfium/mupdf).
//!
//! Module này **thuần**: nhận chuỗi XML của `pdftotext`, trả dữ liệu. Không đọc
//! đĩa, không spawn process — phần đó ở `pdf.rs`.

/// Một từ đã quy đổi sang **tỉ lệ 0..1** của trang.
///
/// Dùng tỉ lệ chứ không dùng point: frontend phủ lớp chữ lên ảnh bằng phần trăm,
/// nên không cần biết ảnh được render ở DPI nào.
#[derive(Debug, Clone, PartialEq)]
pub struct TextWord {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub text: String,
}

/// Kích thước trang (point) đọc từ chính output của `pdftotext`.
#[derive(Debug, Clone, PartialEq)]
pub struct PageGeom {
    pub width: f32,
    pub height: f32,
    pub words: Vec<TextWord>,
}

fn attr(tag: &str, name: &str) -> Option<f32> {
    let needle = format!("{}=\"", name);
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    rest[..end].parse().ok()
}

/// Bóc nội dung của thẻ `<word ...>...</word>`, giải entity XML cơ bản.
fn word_text(tag_and_body: &str) -> (String, usize) {
    let open_end = match tag_and_body.find('>') {
        Some(i) => i,
        None => return (String::new(), 0),
    };
    let body = &tag_and_body[open_end + 1..];
    let close = body.find("</word>").unwrap_or(0);
    let raw = &body[..close];
    let text = raw
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'");
    (text, open_end + 1 + close + "</word>".len())
}

/// Phân tích output `-bbox-layout` của một trang.
///
/// Trả `None` khi không tìm thấy thẻ `<page>` — caller hiểu là "không có lớp
/// chữ", không phải lỗi: PDF scan ảnh không có chữ để bóc.
pub fn parse_bbox(xml: &str) -> Option<PageGeom> {
    let page_start = xml.find("<page ")?;
    let page_tag = &xml[page_start..xml[page_start..].find('>')? + page_start];
    let width = attr(page_tag, "width")?;
    let height = attr(page_tag, "height")?;
    if width <= 0.0 || height <= 0.0 {
        return None;
    }

    let mut words = Vec::new();
    let mut cursor = page_start;
    while let Some(found) = xml[cursor..].find("<word ") {
        let at = cursor + found;
        let slice = &xml[at..];
        let tag = &slice[..slice.find('>').unwrap_or(0)];
        let (text, consumed) = word_text(slice);
        if consumed == 0 {
            break;
        }
        cursor = at + consumed;

        let (Some(xmin), Some(ymin), Some(xmax), Some(ymax)) = (
            attr(tag, "xMin"),
            attr(tag, "yMin"),
            attr(tag, "xMax"),
            attr(tag, "yMax"),
        ) else {
            continue;
        };
        if text.trim().is_empty() {
            continue;
        }
        words.push(TextWord {
            x: xmin / width,
            y: ymin / height,
            w: (xmax - xmin) / width,
            h: (ymax - ymin) / height,
            text,
        });
    }

    Some(PageGeom {
        width,
        height,
        words,
    })
}

/// Ghép toàn bộ chữ của trang thành một chuỗi (dùng cho tìm kiếm/copy toàn trang).
#[cfg_attr(not(test), allow(dead_code))]
pub fn plain_text(geom: &PageGeom) -> String {
    let mut out = String::new();
    let mut last_y: Option<f32> = None;
    for w in &geom.words {
        // Xuống dòng khi sang dòng mới (y lệch quá nửa chiều cao từ).
        if let Some(prev) = last_y {
            if (w.y - prev).abs() > w.h * 0.5 {
                out.push('\n');
            } else if !out.ends_with(' ') && !out.is_empty() {
                out.push(' ');
            }
        }
        out.push_str(&w.text);
        last_y = Some(w.y);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"<html><body><doc>
  <page width="612.000000" height="792.000000">
    <flow>
      <block xMin="48.2" yMin="75.3" xMax="234.5" yMax="133.6">
        <line xMin="48.2" yMin="75.3" xMax="234.5" yMax="88.6">
          <word xMin="48.221291" yMin="75.356614" xMax="84.221291" yMax="88.645676">CÔNG</word>
          <word xMin="87.221291" yMin="75.356614" xMax="103.891213" yMax="88.645676">TY</word>
        </line>
        <line xMin="48.2" yMin="92.7" xMax="183.4" yMax="106.0">
          <word xMin="49.0" yMin="92.756028" xMax="64.0" yMax="106.045090">3D</word>
        </line>
      </block>
    </flow>
  </page>
</doc></body></html>"#;

    #[test]
    fn parses_page_size_and_words() {
        let g = parse_bbox(SAMPLE).expect("phải parse được");
        assert_eq!(g.width, 612.0);
        assert_eq!(g.height, 792.0);
        assert_eq!(g.words.len(), 3);
        assert_eq!(g.words[0].text, "CÔNG");
    }

    #[test]
    fn coordinates_become_fractions_of_the_page() {
        let g = parse_bbox(SAMPLE).unwrap();
        let w = &g.words[0];
        assert!((w.x - 48.221291 / 612.0).abs() < 1e-5, "x = {}", w.x);
        assert!((w.h - (88.645676 - 75.356614) / 792.0).abs() < 1e-5);
        assert!(w.x >= 0.0 && w.x < 1.0 && w.y >= 0.0 && w.y < 1.0);
    }

    #[test]
    fn vietnamese_diacritics_survive() {
        let g = parse_bbox(SAMPLE).unwrap();
        let text = plain_text(&g);
        assert!(text.contains("CÔNG"), "mất dấu: {text}");
    }

    #[test]
    fn scanned_pdf_without_text_returns_empty_words() {
        let xml = r#"<page width="612" height="792"></page>"#;
        let g = parse_bbox(xml).unwrap();
        assert!(g.words.is_empty(), "PDF scan không có chữ để bóc");
        assert!(plain_text(&g).is_empty());
    }

    #[test]
    fn page_without_tag_is_none() {
        assert!(parse_bbox("<html><body>nothing</body></html>").is_none());
    }

    #[test]
    fn zero_size_page_is_rejected() {
        assert!(parse_bbox(r#"<page width="0" height="0"></page>"#).is_none());
    }

    #[test]
    fn entities_are_decoded() {
        let xml = r#"<page width="100" height="100"><word xMin="1" yMin="1" xMax="2" yMax="2">a&amp;b</word></page>"#;
        let g = parse_bbox(xml).unwrap();
        assert_eq!(g.words[0].text, "a&b");
    }

    #[test]
    fn words_on_a_new_line_are_separated() {
        let g = parse_bbox(SAMPLE).unwrap();
        let text = plain_text(&g);
        assert!(text.contains("TY\n3D"), "phải xuống dòng giữa hai dòng: {text:?}");
    }

    #[test]
    fn words_on_the_same_line_are_space_separated() {
        let g = parse_bbox(SAMPLE).unwrap();
        assert!(plain_text(&g).starts_with("CÔNG TY"));
    }
}
