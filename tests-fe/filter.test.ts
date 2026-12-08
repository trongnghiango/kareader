import { test } from 'node:test';
import assert from 'node:assert/strict';
import { filterBooks, formatChips, isEditable } from '../src/features/library/filter.ts';
import type { BookMetadata, FormatInfo } from '../src/types/index.ts';

function book(over: Partial<BookMetadata>): BookMetadata {
  return {
    id: 'x',
    path: '/books/x',
    filename: 'x.md',
    title: 'X',
    author: 'Ka',
    description: '',
    format: 'md',
    size_bytes: 1,
    cover_data_url: null,
    ...over,
  };
}

const books = [
  book({ id: '1', title: 'Sam and Lucky', author: 'Little Fox', format: 'cbz', filename: 'sam.cbz' }),
  book({ id: '2', title: 'Hợp đồng', author: 'Ngọc Phong', format: 'pdf', filename: 'hd.pdf' }),
  book({ id: '3', title: 'Ghi chép', author: 'Ka', format: 'md', filename: 'note.md' }),
];

/** Bảng định dạng như Rust trả về (nguồn duy nhất). */
const formats: FormatInfo[] = [
  { ext: 'md', viewer: 'flow', can_edit: true, in_library: true },
  { ext: 'markdown', viewer: 'flow', can_edit: true, in_library: true },
  { ext: 'txt', viewer: 'flow', can_edit: true, in_library: true },
  { ext: 'epub', viewer: 'flow', can_edit: false, in_library: true },
  { ext: 'pdf', viewer: 'paged', can_edit: false, in_library: true },
  { ext: 'cbz', viewer: 'paged', can_edit: false, in_library: true },
  { ext: 'mobi', viewer: 'unsupported', can_edit: false, in_library: true },
];

test('không query, không filter -> trả hết', () => {
  assert.equal(filterBooks(books, '', 'all').length, 3);
});

test('tìm không phân biệt hoa thường và bỏ khoảng trắng', () => {
  assert.deepEqual(filterBooks(books, '  SAM ', 'all').map((b) => b.id), ['1']);
  assert.deepEqual(filterBooks(books, 'hợp', 'all').map((b) => b.id), ['2']);
});

test('tìm theo author và filename', () => {
  assert.deepEqual(filterBooks(books, 'ngọc phong', 'all').map((b) => b.id), ['2']);
  assert.deepEqual(filterBooks(books, 'note', 'all').map((b) => b.id), ['3']);
});

test('lọc theo định dạng, kết hợp với query', () => {
  assert.deepEqual(filterBooks(books, '', 'pdf').map((b) => b.id), ['2']);
  assert.deepEqual(filterBooks(books, 'ka', 'md').map((b) => b.id), ['3']);
  assert.deepEqual(filterBooks(books, 'sam', 'md'), []);
});

test('không khớp gì -> rỗng, không lỗi', () => {
  assert.deepEqual(filterBooks(books, 'zzz', 'all'), []);
  assert.deepEqual(filterBooks([], 'x', 'all'), []);
});

test('chips: all + định dạng đang có, theo thứ tự bảng định dạng', () => {
  assert.deepEqual(formatChips(books, formats), ['all', 'md', 'pdf', 'cbz']);
});

test('chips: định dạng chưa có sách nào thì không hiện', () => {
  assert.deepEqual(formatChips([book({ format: 'txt', filename: 'a.txt' })], formats), ['all', 'txt']);
});

test('chips: sách định dạng lạ không làm vỡ danh sách', () => {
  assert.deepEqual(formatChips([book({ format: 'docx', filename: 'a.docx' })], formats), ['all']);
});

test('isEditable đọc từ bảng, không từ danh sách cứng trong component', () => {
  assert.equal(isEditable(book({ format: 'md' }), formats), true);
  assert.equal(isEditable(book({ format: 'txt' }), formats), true);
  assert.equal(isEditable(book({ format: 'pdf' }), formats), false);
  assert.equal(isEditable(book({ format: 'mobi' }), formats), false);
  assert.equal(isEditable(book({ format: 'docx' }), formats), false);
});
