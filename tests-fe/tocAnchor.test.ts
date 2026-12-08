import { test } from 'node:test';
import assert from 'node:assert/strict';
import { tocClickTarget } from '../src/features/reader/toc.ts';

test('mục lục có anchor thì cuộn tới anchor, không chuyển chương', () => {
  // Trước khi sửa: mọi mục .md đều chapter_index 0 nên bấm vào đâu cũng nhảy
  // về đầu tài liệu.
  const target = tocClickTarget({ title: 'Mục B', chapter_index: 0, anchor: 'muc-b' });
  assert.deepEqual(target, { anchor: 'muc-b' });
});

test('mục lục không có anchor thì chuyển chương như cũ', () => {
  // EPUB/CBZ/PDF không có anchor: chúng thật sự có nhiều chương/trang.
  const target = tocClickTarget({ title: 'Chương 2', chapter_index: 1 });
  assert.deepEqual(target, { chapterIndex: 1 });
});

test('anchor null hoặc rỗng thì rơi về chuyển chương', () => {
  assert.deepEqual(tocClickTarget({ title: 'A', chapter_index: 3, anchor: null }), {
    chapterIndex: 3,
  });
  assert.deepEqual(tocClickTarget({ title: 'B', chapter_index: 4, anchor: '   ' }), {
    chapterIndex: 4,
  });
});

test('anchor của mục đầu tiên vẫn được dùng dù chapter_index bằng 0', () => {
  // Đúng ca bug: chapter_index 0 KHÔNG được hiểu là "không có gì để cuộn".
  const target = tocClickTarget({ title: 'Mở đầu', chapter_index: 0, anchor: 'mo-dau' });
  assert.deepEqual(target, { anchor: 'mo-dau' });
});
