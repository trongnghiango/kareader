/**
 * Test render component mục lục.
 *
 * Vì sao cần: các test trong `tocActive.test.ts` chỉ kiểm *hàm chọn chỉ số*,
 * không kiểm component có dùng chỉ số đó hay không. Đúng lỗi đã xảy ra: hàm đúng
 * mà component vẫn so `item.chapter_index` nên mục đầu luôn sáng.
 *
 * Chạy qua harness `_tsx-register.mjs` (esbuild có sẵn, không cần cài thêm).
 */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { TocDrawer } from '../src/features/reader/components/TocDrawer.tsx';
import type { ReaderTocItem } from '../src/types/index.ts';
import type { ReaderThemeStyles } from '../src/features/reader/theme.ts';

// Đủ 7 khoá của ReaderThemeStyles: component chỉ dùng card/border, nhưng khai
// báo đủ để test gãy khi interface đổi thay vì lặng lẽ bỏ qua.
const THEME: ReaderThemeStyles = {
  bg: '',
  text: '',
  accent: '',
  border: 'BORDER',
  barBg: '',
  prose: '',
  card: 'CARD',
};

/** Nhãn của những mục đang được tô sáng trong markup. */
function highlightedTitles(toc: ReaderTocItem[], activeAnchor: string | null): string[] {
  const html = renderToStaticMarkup(
    <TocDrawer
      toc={toc}
      currentChapterIndex={0}
      activeAnchor={activeAnchor}
      onSelect={() => {}}
      onJumpToAnchor={() => {}}
      onClose={() => {}}
      isTocOpen
      themeStyles={THEME}
    />,
  );
  return [...html.matchAll(/<button[^>]*class="([^"]*)"[^>]*>([^<]*)</g)]
    .filter((m) => m[1].includes('bg-accent'))
    .map((m) => m[2].trim());
}

const mdToc: ReaderTocItem[] = [
  { title: 'Chương Một', chapter_index: 0, anchor: 'chuong-mot' },
  { title: 'Mục Hai', chapter_index: 0, anchor: 'muc-hai' },
  { title: 'Mục Ba', chapter_index: 0, anchor: 'muc-ba' },
];

test('markdown: tô sáng đúng mục đang đọc, không phải mục đầu', () => {
  assert.deepEqual(highlightedTitles(mdToc, 'muc-ba'), ['Mục Ba']);
  assert.deepEqual(highlightedTitles(mdToc, 'muc-hai'), ['Mục Hai']);
});

test('markdown: chưa cuộn thì mục đầu sáng', () => {
  assert.deepEqual(highlightedTitles(mdToc, null), ['Chương Một']);
});

test('anchor lạ không làm sáng nhầm mục giữa', () => {
  assert.deepEqual(highlightedTitles(mdToc, 'khong-ton-tai'), ['Chương Một']);
});

test('luôn có đúng một mục sáng', () => {
  for (const anchor of [null, 'chuong-mot', 'muc-hai', 'muc-ba', 'la']) {
    assert.equal(highlightedTitles(mdToc, anchor).length, 1, `anchor=${anchor}`);
  }
});

test('mọi mục trong danh sách đều được vẽ ra', () => {
  const html = renderToStaticMarkup(
    <TocDrawer
      toc={mdToc}
      currentChapterIndex={0}
      activeAnchor={null}
      onSelect={() => {}}
      onJumpToAnchor={() => {}}
      onClose={() => {}}
      isTocOpen
      themeStyles={THEME}
    />,
  );
  for (const item of mdToc) {
    assert.ok(html.includes(item.title), `thiếu mục ${item.title}`);
  }
  assert.ok(html.includes('Mục lục (3)'), 'tiêu đề đếm đúng số mục');
});

test('drawer đóng thì không vẽ gì', () => {
  const html = renderToStaticMarkup(
    <TocDrawer
      toc={mdToc}
      currentChapterIndex={0}
      activeAnchor={null}
      onSelect={() => {}}
      onJumpToAnchor={() => {}}
      onClose={() => {}}
      isTocOpen={false}
      themeStyles={THEME}
    />,
  );
  assert.equal(html, '');
});

test('paged: tô sáng theo chapter_index khi không có anchor', () => {
  const paged: ReaderTocItem[] = [
    { title: 'Trang 1', chapter_index: 0 },
    { title: 'Trang 2', chapter_index: 1 },
    { title: 'Trang 3', chapter_index: 2 },
  ];
  const html = renderToStaticMarkup(
    <TocDrawer
      toc={paged}
      currentChapterIndex={2}
      activeAnchor={null}
      onSelect={() => {}}
      onJumpToAnchor={() => {}}
      onClose={() => {}}
      isTocOpen
      themeStyles={THEME}
    />,
  );
  const lit = [...html.matchAll(/<button[^>]*class="([^"]*)"[^>]*>([^<]*)</g)]
    .filter((m) => m[1].includes('bg-accent'))
    .map((m) => m[2].trim());
  assert.deepEqual(lit, ['Trang 3']);
});