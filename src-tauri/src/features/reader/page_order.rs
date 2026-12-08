//! Thứ tự trang của truyện tranh CBZ.
//!
//! Mẫu CBZ trong thư viện (`001.jpg`, `002.jpg`) không lộ lỗi này, nhưng các bộ
//! truyện thật đặt tên rất đa dạng: `page1.jpg`, `Page2.jpg`, `ch01/p10.png`,
//! `001 - cover.jpg`. `sort()` theo byte cho ra thứ tự
//! `Page3, cover, page1, page10, page11, page2` — tức là đọc loạn trang.
//!
//! Luật ở đây: **so theo chuỗi số trong tên**, không theo ký tự; chữ hoa/thường
//! không quan trọng; tên không có số xếp trước tên có số (bìa, credit...), và
//! hai tên cùng "trọng số" thì so theo byte để kết quả tất định.

/// Chìa khoá sắp xếp của một tên tệp trong zip.
pub fn natural_key(name: &str) -> Vec<Segment> {
    let mut out = Vec::new();
    let bytes = name.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            // Bỏ số 0 đứng đầu để "007" == "7"; số quá dài thì so chuỗi.
            let digits = &name[start..i];
            let trimmed = digits.trim_start_matches('0');
            let value: Option<u64> = if trimmed.is_empty() {
                Some(0)
            } else if trimmed.len() <= 19 {
                trimmed.parse().ok()
            } else {
                None
            };
            out.push(match value {
                Some(v) => Segment::Number(v),
                None => Segment::Text(digits.to_lowercase()),
            });
        } else {
            let start = i;
            while i < bytes.len() && !bytes[i].is_ascii_digit() {
                i += 1;
            }
            out.push(Segment::Text(name[start..i].to_lowercase()));
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Segment {
    Text(String),
    Number(u64),
}

/// Kẹp chỉ số chương/trang vào `[0, total-1]`.
///
/// Bản cũ ở cả `cbz.rs` và `epub.rs` trả **0** khi vượt biên: bấm "trang kế" ở
/// trang cuối là nhảy về bìa. Một hàm, hai chỗ dùng, một hành vi.
pub fn clamp_index(index: usize, total: usize) -> usize {
    if total == 0 {
        0
    } else {
        index.min(total - 1)
    }
}

/// Sắp xếp tên trang theo thứ tự tự nhiên; trả về đúng mảng đã sắp.
pub fn sort_pages(names: &[String]) -> Vec<String> {
    let mut out = names.to_vec();
    out.sort_by(|a, b| {
        natural_key(a)
            .cmp(&natural_key(b))
            // Cùng trọng số (ví dụ "a1.jpg" và "a01.jpg") thì so byte để tất định.
            .then_with(|| a.cmp(b))
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(items: &[&str]) -> Vec<String> {
        sort_pages(&items.iter().map(|x| x.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn numeric_suffix_is_ordered_by_value_not_by_character() {
        assert_eq!(
            s(&["page10.jpg", "page2.jpg", "page1.jpg"]),
            vec!["page1.jpg", "page2.jpg", "page10.jpg"]
        );
    }

    #[test]
    fn mixed_case_does_not_reorder_pages() {
        assert_eq!(
            s(&["Page3.jpg", "page1.jpg", "Page2.jpg"]),
            vec!["page1.jpg", "Page2.jpg", "Page3.jpg"]
        );
    }

    #[test]
    fn zero_padding_is_ignored() {
        assert_eq!(s(&["007.png", "7b.png", "8.png"]).len(), 3);
        assert_eq!(s(&["2.jpg", "02.jpg"])[0], "02.jpg");
    }

    #[test]
    fn leading_zeros_make_equal_keys_and_fall_back_to_bytes() {
        // "2" và "02" cùng giá trị số -> so byte, "02" đứng trước "2".
        assert_eq!(s(&["2.jpg", "02.jpg"]), vec!["02.jpg", "2.jpg"]);
    }

    #[test]
    fn paths_with_directories_sort_naturally() {
        assert_eq!(
            s(&["ch1/p10.png", "ch1/p2.png", "ch2/p1.png"]),
            vec!["ch1/p2.png", "ch1/p10.png", "ch2/p1.png"]
        );
    }

    #[test]
    fn names_without_digits_come_before_numbered_pages() {
        // Luật: bìa/credit (không số) đứng trước, rồi mới tới trang đánh số.
        assert_eq!(
            s(&["cover.jpg", "credits.jpg", "001.jpg"]),
            vec!["cover.jpg", "credits.jpg", "001.jpg"]
        );
    }

    #[test]
    fn digits_longer_than_u64_do_not_panic() {
        let huge = format!("{}.jpg", "9".repeat(25));
        let out = s(&[huge.as_str(), "1.jpg"]);
        assert_eq!(out.len(), 2);
        assert!(out.contains(&"1.jpg".to_string()));
    }

    #[test]
    fn sorting_is_idempotent() {
        let once = s(&["p10.jpg", "p2.jpg", "p1.jpg"]);
        let twice = sort_pages(&once);
        assert_eq!(once, twice);
    }

    #[test]
    fn empty_list_is_fine() {
        assert!(s(&[]).is_empty());
    }

    #[test]
    fn clamp_goes_to_the_last_page_not_back_to_the_cover() {
        assert_eq!(clamp_index(0, 10), 0);
        assert_eq!(clamp_index(9, 10), 9);
        assert_eq!(clamp_index(99, 10), 9);
        assert_eq!(clamp_index(usize::MAX, 10), 9);
    }

    #[test]
    fn clamp_handles_an_empty_document() {
        assert_eq!(clamp_index(5, 0), 0);
    }
}
