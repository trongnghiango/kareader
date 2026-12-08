import { test } from 'node:test';
import assert from 'node:assert/strict';
import { tocActiveIndex } from '../src/features/reader/toc.ts';

const mdToc = [
  { title: 'Chương Một', chapter_index: 0, anchor: 'chuong-mot' },
  { title: '• Mục Hai', chapter_index: 0, anchor: 'muc-hai' },
  { title: '  – Mục Ba', chapter_index: 0, anchor: 'muc-ba' },
];

test('markdown: mục đang đọc do anchor quyết định, không do chapter_index', () => {
  // Trước khi sửa: mọi mục .md đều chapter_index 0 nên mục ĐẦU luôn sáng.
  assert.equal(tocActiveIndex(mdToc, 0, 'muc-ba'), 2);
  assert.equal(tocActiveIndex(mdToc, 0, 'muc-hai'), 1);
});

test('markdown: chưa cuộn tới đâu thì sáng mục đầu', () => {
  assert.equal(tocActiveIndex(mdToc, 0, null), 0);
  assert.equal(tocActiveIndex(mdToc, 0, ''), 0);
});

test('markdown: anchor không có trong mục lục thì rơi về chapter_index', () => {
  assert.equal(tocActiveIndex(mdToc, 0, 'khong-ton-tai'), 0);
});

test('paged: không có anchor thì theo chapter_index, không phải theo anchor cũ', () => {
  const paged = [
    { title: 'Trang 1', chapter_index: 0 },
    { title: 'Trang 2', chapter_index: 1 },
    { title: 'Trang 3', chapter_index: 2 },
  ];
  assert.equal(tocActiveIndex(paged, 2, null), 2);
  // Rời một tài liệu markdown sang PDF: anchor cũ không được kéo mục lục đi.
  assert.equal(tocActiveIndex(paged, 1, 'chuong-mot'), 1);
});
