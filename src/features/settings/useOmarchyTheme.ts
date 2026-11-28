/**
 * Áp bảng màu Omarchy của hệ thống vào CSS variable, một lần lúc khởi động.
 *
 * Lưu ý còn tồn tại: nhiều component vẫn hardcode mã màu thay vì dùng
 * `var(--accent)`, nên đổi theme chỉ đổi được nền `body`. Xem audit mục 2.3.
 */

import { useEffect } from 'react';
import { loadOmarchyTheme } from '../../shared/ipc';

export function useOmarchyTheme(): void {
  useEffect(() => {
    loadOmarchyTheme()
      .then((theme) => {
        const root = document.documentElement;
        root.style.setProperty('--bg', theme.background);
        root.style.setProperty('--bg-dark', theme.dark_background);
        root.style.setProperty('--bg-lighter', theme.lighter_background);
        root.style.setProperty('--fg', theme.foreground);
        root.style.setProperty('--accent', theme.accent);
        root.style.setProperty('--muted', theme.muted);
      })
      .catch(() => {
        // Giữ màu mặc định trong index.css
      });
  }, []);
}
