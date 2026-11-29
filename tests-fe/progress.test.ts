import { test } from 'node:test';
import assert from 'node:assert/strict';
import { scrollPercent } from '../src/features/reader/progress.ts';

test('không cuộn được (nội dung ngắn) -> 100%', () => {
  assert.equal(scrollPercent(0, 500, 500), 100);
  assert.equal(scrollPercent(0, 400, 500), 100);
});

test('đầu và cuối tài liệu', () => {
  assert.equal(scrollPercent(0, 2000, 1000), 0);
  assert.equal(scrollPercent(1000, 2000, 1000), 100);
  assert.equal(scrollPercent(500, 2000, 1000), 50);
});

test('luôn kẹp trong 0..100', () => {
  assert.equal(scrollPercent(-50, 2000, 1000), 0);
  assert.equal(scrollPercent(5000, 2000, 1000), 100);
});
