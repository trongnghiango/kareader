/**
 * Phần trăm đã đọc của khung nội dung.
 *
 * Thuần số học để test được: trước đây nằm inline trong `handleScroll` và không
 * có cách nào kiểm ngoài việc cuộn tay.
 */
export function scrollPercent(
  scrollTop: number,
  scrollHeight: number,
  clientHeight: number,
): number {
  const maxScroll = scrollHeight - clientHeight;
  if (maxScroll <= 0) return 100;
  return Math.min(100, Math.max(0, Math.round((scrollTop / maxScroll) * 100)));
}
