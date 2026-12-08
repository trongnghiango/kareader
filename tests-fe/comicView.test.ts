import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  imageMaxWidth,
  stepPage,
  pageLabel,
  canStep,
  DEFAULT_COMIC_PREFS,
} from '../src/features/reader/comicView.ts';

test('fit width lấp đầy khung', () => {
  assert.equal(imageMaxWidth('width', 800, 1000, 1.4), 800);
});

test('fit height suy bề rộng từ tỉ lệ trang, không vượt khung', () => {
  assert.equal(imageMaxWidth('height', 800, 1000, 0.5), 500);
  assert.equal(imageMaxWidth('height', 800, 1000, 2), 800);
});

test('fit page vừa cả hai chiều, không tràn', () => {
  // Trang cao (aspect < 1): bị giới hạn bởi chiều cao khung.
  assert.equal(imageMaxWidth('page', 800, 1000, 0.7), 700);
  // Trang rộng (aspect > 1): bị giới hạn bởi chiều rộng khung.
  assert.equal(imageMaxWidth('page', 800, 400, 3), 800);
});

test('fit width luôn lấp đầy khung ngang, kể cả trang rất cao', () => {
  assert.equal(imageMaxWidth('width', 800, 400, 0.3), 800);
});

test('khung 0 không sinh NaN hay số âm', () => {
  const w = imageMaxWidth('height', 0, 0, 1);
  assert.ok(Number.isFinite(w) && (w as number) >= 1);
});

test('hướng trái sang phải: sang phải là tiến', () => {
  assert.equal(stepPage(3, 10, 1, false), 4);
  assert.equal(stepPage(3, 10, -1, false), 2);
});

test('hướng phải sang trái: sang phải là lùi', () => {
  assert.equal(stepPage(3, 10, 1, true), 2);
  assert.equal(stepPage(3, 10, -1, true), 4);
});

test('kẹp ở hai đầu, không nhảy về bìa', () => {
  assert.equal(stepPage(0, 10, -1, false), 0);
  assert.equal(stepPage(9, 10, 1, false), 9);
  assert.equal(stepPage(0, 0, 1, false), 0);
});

test('nhãn trang không phụ thuộc hướng đọc', () => {
  assert.equal(pageLabel(0, 14), 'Trang 1/14');
  assert.equal(pageLabel(13, 14), 'Trang 14/14');
  assert.equal(pageLabel(3, 0), 'Trang 1/1');
});

test('canStep dùng chung phép tính với stepPage', () => {
  // Ở trang cuối: không tiến được nữa, nhưng lùi được.
  assert.equal(canStep(9, 10, 1), false);
  assert.equal(canStep(9, 10, -1), true);
  // Ở trang đầu: ngược lại.
  assert.equal(canStep(0, 10, -1), false);
  assert.equal(canStep(0, 10, 1), true);
  // Tài liệu rỗng: không hướng nào bấm được.
  assert.equal(canStep(0, 0, 1), false);
  // Nhất quán với stepPage: nếu canStep sai thì stepPage phải giữ nguyên.
  for (let i = 0; i < 10; i++) {
    if (!canStep(i, 10, 1)) assert.equal(stepPage(i, 10, 1, false), i);
  }
});

test('mặc định: lấp đầy bề rộng, đọc trái sang phải', () => {
  assert.deepEqual(DEFAULT_COMIC_PREFS, { fit: 'width', rightToLeft: false });
});
