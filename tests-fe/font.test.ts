import { test } from 'node:test';
import assert from 'node:assert/strict';
import { FALLBACK_FONT, sanitizeFont } from '../src/features/settings/font.ts';

test('font rác quy về mặc định', () => {
  assert.equal(sanitizeFont(undefined), FALLBACK_FONT);
  assert.equal(sanitizeFont(''), FALLBACK_FONT);
  assert.equal(sanitizeFont('   '), FALLBACK_FONT);
  assert.equal(sanitizeFont('omarchy'), FALLBACK_FONT);
  // tên theme lọt vào config với chữ hoa
  assert.equal(sanitizeFont('Omarchy'), FALLBACK_FONT);
});

test('font hợp lệ giữ nguyên', () => {
  assert.equal(sanitizeFont('IBM Plex Mono'), 'IBM Plex Mono');
  assert.equal(sanitizeFont('JetBrainsMono Nerd Font'), 'JetBrainsMono Nerd Font');
});
