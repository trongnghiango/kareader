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
