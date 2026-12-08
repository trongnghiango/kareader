/** Logic chọn đích khi bấm một mục trong mục lục. */
import type { ReaderTocItem } from '../../types';

export type TocTarget = { anchor: string } | { chapterIndex: number };

/**
 * Bấm một mục mục lục thì đi đâu.
 *
 * Định dạng cuộn dọc (markdown) là **một** khối nội dung: mọi mục đều
 * `chapter_index: 0`, nên gọi `onSelect(0)` chỉ nhảy về đầu tài liệu. Ở đó mục
 * lục mang `anchor` — id của heading trong HTML — và ta cuộn tới đúng nó.
 * Định dạng phân trang (epub/cbz/pdf) không có anchor nên vẫn chuyển chương.
 */
export function tocClickTarget(item: ReaderTocItem): TocTarget {
  const anchor = item.anchor?.trim();
  if (anchor) return { anchor };
  return { chapterIndex: item.chapter_index };
}

/**
 * Chỉ số mục mục lục đang là "mục đang đọc".
 *
 * Định dạng cuộn dọc (markdown) là một khối duy nhất: mọi mục đều
 * `chapter_index: 0`, nên so theo `chapter_index` thì mục ĐẦU luôn sáng. Ở đó
 * việc chọn mục do `activeAnchor` quyết định — heading đang ở trên cùng khung đọc.
 * Định dạng phân trang không có anchor nên vẫn so theo `chapter_index`.
 */
export function tocActiveIndex(
  toc: ReaderTocItem[],
  currentChapterIndex: number,
  activeAnchor: string | null | undefined,
): number {
  const anchor = activeAnchor?.trim();
  if (anchor) {
    const found = toc.findIndex((item) => item.anchor === anchor);
    // Anchor lạ (vd. còn sót từ tài liệu trước) thì rơi về cách so cũ thay vì
    // làm sáng nhầm mục đầu.
    if (found >= 0) return found;
  }
  return toc.findIndex((item) => item.chapter_index === currentChapterIndex);
}

/** Một heading trong khung đọc: id + mép trên so với khung. */
export interface HeadingPosition {
  id: string;
  /** `getBoundingClientRect().top - container.getBoundingClientRect().top`. */
  top: number;
}

/**
 * Heading nào đang ở đầu khung đọc.
 *
 * Mục đang đọc là heading **cuối cùng** đã đi qua mép trên khung (top <= 0).
 * Danh sách phải theo đúng thứ tự tài liệu — hàm dừng ở heading đầu tiên còn
 * nằm dưới khung, nên không cần sắp xếp.
 *
 * Trả `null` khi không có heading nào (tài liệu không có tiêu đề).
 */
export function activeAnchorFrom(positions: HeadingPosition[]): string | null {
  let current: string | null = null;
  for (const { id, top } of positions) {
    if (top <= 1) current = id;
    else break;
  }
  return current;
}
