import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ensureMdExtension, formatSize } from '../src/shared/format.ts';

test('formatSize chuyển B / KB / MB', () => {
  assert.equal(formatSize(0), '0 B');
  assert.equal(formatSize(1023), '1023 B');
  assert.equal(formatSize(1024), '1.0 KB');
  assert.equal(formatSize(1536), '1.5 KB');
  assert.equal(formatSize(1024 * 1024), '1.0 MB');
  assert.equal(formatSize(5 * 1024 * 1024 + 512 * 1024), '5.5 MB');
});

test('ensureMdExtension chỉ thêm khi thiếu', () => {
  assert.equal(ensureMdExtension('ghi-chep'), 'ghi-chep.md');
  assert.equal(ensureMdExtension('ghi-chep.md'), 'ghi-chep.md');
  // .txt không được coi là markdown -> phải thêm .md
  assert.equal(ensureMdExtension('ghi-chep.txt'), 'ghi-chep.txt.md');
  // tên có dấu cách tiếng Việt giữ nguyên
  assert.equal(ensureMdExtension('Ghi chép mới'), 'Ghi chép mới.md');
});
