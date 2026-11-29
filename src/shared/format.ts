/**
 * Định dạng hiển thị dùng chung. Hàm thuần, không import gì — nhờ vậy test được
 * bằng `node --test` mà không cần bundler hay DOM.
 */

/** 1536 -> "1.5 KB". */
export function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

/**
 * Bảo đảm tên tài liệu có đuôi `.md`.
 *
 * Trước đây logic này nằm trong `handleSaveCurrentDoc`; tách ra để test được
 * trường hợp người dùng đặt tên không có đuôi.
 */
export function ensureMdExtension(filename: string): string {
  return filename.endsWith('.md') ? filename : `${filename}.md`;
}
