import { test } from 'node:test';
import assert from 'node:assert/strict';
import { filterBooks } from '../src/features/library/filter.ts';
import type { BookMetadata } from '../src/types/index.ts';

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
