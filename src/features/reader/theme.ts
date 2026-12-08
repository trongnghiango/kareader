/**
 * Bảng màu + độ rộng của reader. Tách khỏi component để đổi theme không phải
 * sửa JSX, và để 4 theme x 7 class không chiếm chỗ trong logic.
 */

export type ReaderTheme = 'omarchy' | 'sepia' | 'black' | 'light';
export type ReaderMaxWidth = 'normal' | 'wide' | 'full';

export interface ReaderThemeStyles {
  bg: string;
  text: string;
  accent: string;
  border: string;
  barBg: string;
  prose: string;
  card: string;
}

export const READER_THEME_STYLES: Record<ReaderTheme, ReaderThemeStyles> = {
    omarchy: {
      bg: 'bg-[#111c18]',
      text: 'text-[#C1C497]',
      accent: 'text-[#509475]',
      border: 'border-[#509475]/30',
      barBg: 'bg-[#0c1512]',
      prose: 'prose-invert',
      card: 'bg-[#0c1512]',
    },
    sepia: {
      bg: 'bg-[#fbf0d9]',
      text: 'text-[#433422]',
      accent: 'text-[#8c5e29]',
      border: 'border-[#dfcfb0]',
      barBg: 'bg-[#f4e4c3]',
      prose: 'prose-sepia',
      card: 'bg-[#f4e4c3]',
    },
    black: {
      bg: 'bg-[#000000]',
      text: 'text-[#d4d4d4]',
      accent: 'text-[#10b981]',
      border: 'border-neutral-800',
      barBg: 'bg-[#0a0a0a]',
      prose: 'prose-invert',
      card: 'bg-[#0a0a0a]',
    },
    light: {
      bg: 'bg-[#fcfcfc]',
      text: 'text-[#222222]',
      accent: 'text-[#2d6a4f]',
      border: 'border-neutral-200',
      barBg: 'bg-[#f1f3f5]',
      prose: '',
      card: 'bg-[#ffffff]',
    },
};

  export const READER_WIDTH_CLASS: Record<ReaderMaxWidth, string> = {
    normal: 'max-w-[720px]',
    wide: 'max-w-[920px]',
    full: 'max-w-none px-8',
};

/**
 * Swatch xem trước của 4 theme đọc sách.
 *
 * Nguồn **duy nhất**: `ReaderHeader` trước đây khai báo lại đúng bảng này
 * inline, và bản sao đó đã lệch (theme `omarchy` ghi `bg-bg` thay vì màu
 * cứng). Màu hex ở đây nằm trong ngoạn lệ đã tuyên bố của repo: `theme.ts` là
 * nơi duy nhất được phép chứa palette đọc sách.
 */
export const THEME_OPTIONS = [
  { id: 'omarchy', label: 'Omarchy', bg: 'bg-bg', text: 'text-fg' },
  { id: 'sepia', label: 'Sepia', bg: 'bg-[#fbf0d9]', text: 'text-[#433422]' },
  { id: 'black', label: 'OLED', bg: 'bg-[#000000]', text: 'text-[#ffffff]' },
  { id: 'light', label: 'Sáng', bg: 'bg-[#ffffff]', text: 'text-[#222222]' },
] as const;

/** Swatch font cho popover tuỳ chỉnh đọc. Một nguồn, dùng ở `ReaderHeader`. */
export const FONT_OPTIONS = [
  { id: 'IBM Plex Mono', label: 'Mono' },
  { id: 'Merriweather, Georgia, serif', label: 'Serif' },
  { id: '-apple-system, system-ui, sans-serif', label: 'Sans' },
] as const;
