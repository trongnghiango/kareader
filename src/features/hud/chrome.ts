/**
 * Phần khung dùng chung của 4 góc HUD.
 *
 * Nút góc bị copy 4 lần với cùng một chuỗi class 6 dòng; gom về đây để đổi style
 * chỉ sửa một chỗ.
 */

export function cornerButtonClass(active: boolean): string {
  return `w-9 h-9 rounded-xl flex items-center justify-center transition-all cursor-pointer shadow-md ${
    active
      ? 'bg-[#509475] text-[#0c1512] border border-[#509475] shadow-lg scale-105'
      : 'bg-[#0c1512]/70 hover:bg-[#0c1512] border border-[#509475]/30 hover:border-[#509475] text-[#81B8A8] hover:text-[#F7E8B2] '
  }`;
}
