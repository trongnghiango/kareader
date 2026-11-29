/**
 * Phần khung dùng chung của 4 góc HUD.
 *
 * Nút góc bị copy 4 lần với cùng một chuỗi class 6 dòng; gom về đây để đổi style
 * chỉ sửa một chỗ.
 */

export function cornerButtonClass(active: boolean): string {
  return `w-9 h-9 rounded-xl flex items-center justify-center transition-all cursor-pointer shadow-md ${
    active
      ? 'bg-accent text-bg-dark border border-accent shadow-lg scale-105'
      : 'bg-bg-dark/70 hover:bg-bg-dark border border-accent/30 hover:border-accent text-fg-dim hover:text-fg-strong '
  }`;
}
