import type { AppSettings } from '../../types';

/**
 * Giá trị mặc định khi chưa có config (lần chạy đầu).
 *
 * `local_library_dir` ở đây chỉ là fallback hiển thị: giá trị thật do Rust
 * quyết định (`settings::default_data_dir`) và trả về qua `load_settings`.
 */
export const DEFAULT_SETTINGS: AppSettings = {
  kindle_ip: '192.168.1.15',
  kindle_port: 2222,
  kindle_user: 'root',
  kindle_password: '',
  remote_books_dir: '/mnt/us/documents/Books',
  local_library_dir: '/home/ka/.local/share/kareader/books',
  editor_font: 'JetBrainsMono Nerd Font',
};
