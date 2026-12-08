/**
 * Logic thuần cho chế độ đọc truyện tranh (CBZ).
 *
 * Tách khỏi component để test được bằng `node --test`, không cần DOM — cùng
 * cách `progress.ts` và `filter.ts` đang làm.
 */

export type ComicFit = 'width' | 'height' | 'page';

export interface ComicPrefs {
  fit: ComicFit;
  /** Hướng đọc: truyện Nhật đọc phải-sang-trái. */
  rightToLeft: boolean;
}

export const DEFAULT_COMIC_PREFS: ComicPrefs = { fit: 'width', rightToLeft: false };

/**
 * Bề rộng tối đa (CSS px) của một trang ảnh khi hiển thị trong khung.
 *
 * `fit: width`  — tràn hết bề rộng khung (truyện thường).
 * `fit: height` — vừa chiều cao, dùng khi đọc 2 trang cạnh nhau.
 * `fit: page`   — toàn bộ trang nằm trong khung, không phải cuộn.
 *
 * Trả về `undefined` cho `page` để CSS tự lo bằng `object-fit: contain`.
 */
export function imageMaxWidth(
  fit: ComicFit,
  frameWidth: number,
  frameHeight: number,
  pageAspect: number,
): number {
  const aspect = pageAspect > 0 ? pageAspect : 1;
  const byWidth = frameWidth;
  const byHeight = frameHeight * aspect;
  // 'page' phải vừa CẢ HAI chiều. Trước đây nó trả `undefined` để CSS lo bằng
  // `max-height:100%`, nhưng khung là flex + `items-start` nên phần trăm chiều
  // cao không quy chiếu được → trang cao bị cắt đúng như thấy khi kiểm tay.
  return Math.max(1, Math.round(fit === 'width' ? byWidth : Math.min(byWidth, byHeight)));
}

/**
 * Trang kế/trước theo hướng đọc. Giữ chỉ số 0-based, kẹp ở hai đầu.
 *
 * Không đảo *thứ tự trang* — chỉ đảo *phím/nút* người dùng bấm. Đảo dữ liệu sẽ
 * làm hỏng số trang hiển thị ("Trang 3/14" khi đang xem trang 12).
 */
export function stepPage(current: number, total: number, delta: 1 | -1, rightToLeft: boolean): number {
  if (total <= 0) return 0;
  const direction = rightToLeft ? -delta : delta;
  return Math.min(Math.max(current + direction, 0), total - 1);
}

/** Nhãn trang hiển thị: 1-based, không phụ thuộc hướng đọc. */
export function pageLabel(index: number, total: number): string {
  return `Trang ${Math.min(index + 1, Math.max(total, 1))}/${Math.max(total, 1)}`;
}

/**
 * Có bấm được theo hướng `delta` không (để tắt nút).
 *
 * Nhận `delta` đã quy đổi theo hướng đọc — tức là cùng tham số đưa cho
 * `stepPage`. Nhờ vậy không có hai khái niệm "forward" chồng nhau: nút và
 * phím dùng chung một phép tính.
 */
export function canStep(current: number, total: number, delta: 1 | -1): boolean {
  if (total <= 0) return false;
  const next = current + delta;
  return next >= 0 && next <= total - 1;
}
