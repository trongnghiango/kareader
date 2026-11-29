/**
 * Lọc sách theo từ khoá và định dạng. Hàm thuần: nhận mảng, trả mảng mới.
 *
 * Tách khỏi `LibraryView` để test được mà không cần render React.
 */

import type { BookMetadata } from '../../types';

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
