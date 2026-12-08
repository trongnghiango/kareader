/**
 * Lọc sách theo từ khoá và định dạng. Hàm thuần: nhận mảng, trả mảng mới.
 *
 * Tách khỏi `LibraryView` để test được mà không cần render React.
 */

import type { BookMetadata, FormatInfo } from '../../types';

export function filterBooks(
  books: BookMetadata[],
  query: string,
  format: string,
): BookMetadata[] {
  const q = query.trim().toLowerCase();
  return books.filter((book) => {
    const matchSearch =
      !q ||
      book.title.toLowerCase().includes(q) ||
      book.author.toLowerCase().includes(q) ||
      book.filename.toLowerCase().includes(q);
    const matchFormat = format === 'all' || book.format.toLowerCase() === format;
    return matchSearch && matchFormat;
  });
}

/** Chip lọc: 'all' + mọi đuôi thực sự có trong thư viện đang mở. */
export function formatChips(books: BookMetadata[], formats: FormatInfo[]): string[] {
  const present = new Set(books.map((b) => b.format.toLowerCase()));
  const known = formats
    .filter((f) => f.in_library)
    .map((f) => f.ext)
    // 'markdown' là alias của 'md': chỉ hiện một chip cho người dùng.
    .filter((ext) => (ext === 'markdown' ? present.has('markdown') : true));
  return ['all', ...known.filter((ext) => present.has(ext))];
}

/** Sách này có mở được trong editor không — theo bảng định dạng, không hardcode. */
export function isEditable(book: BookMetadata, formats: FormatInfo[]): boolean {
  const ext = book.format.toLowerCase();
  return formats.some((f) => f.ext === ext && f.can_edit);
}
