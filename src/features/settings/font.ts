/**
 * Chuẩn hoá tên font editor.
 *
 * `omarchy` và chuỗi rỗng là giá trị rác đã từng lọt vào config (tên theme bị
 * ghi nhầm vào trường font), nên luôn quy về font mặc định.
 */

export const FALLBACK_FONT = 'JetBrainsMono Nerd Font';

export function sanitizeFont(font?: string): string {
  return font && font.trim() !== '' && font.toLowerCase() !== 'omarchy'
    ? font
    : FALLBACK_FONT;
}
