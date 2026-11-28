/**
 * Cấu hình + danh sách font hệ thống.
 *
 * Tách khỏi App để `App.tsx` không phải giữ 2 state và 2 invoke lúc khởi động.
 * `settings` vẫn là nguồn sự thật duy nhất ở phía UI; Rust giữ bản của nó trong
 * `AppState` (xem `src-tauri/src/state.rs`), hai bên đồng bộ qua `save_settings`.
 */

import { useCallback, useEffect, useState } from 'react';
import type { AppSettings } from '../../types';
import { getSystemFonts, loadSettings, saveSettings } from '../../shared/ipc';
import { DEFAULT_SETTINGS } from './defaults';

/** Font hiển thị khi config trỏ tới giá trị không dùng được. */
const FALLBACK_FONT = 'JetBrainsMono Nerd Font';

function sanitizeFont(font?: string): string {
  return font && font.toLowerCase() !== 'omarchy' ? font : FALLBACK_FONT;
}

export interface SettingsApi {
  settings: AppSettings;
  fonts: string[];
  /** Ghi xuống Rust rồi cập nhật state. */
  persist: (next: AppSettings) => Promise<void>;
  /** Đổi font editor và ghi ngay (không cần bấm Lưu trong Settings). */
  selectFont: (font: string) => Promise<void>;
}

export function useSettings(): SettingsApi {
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [fonts, setFonts] = useState<string[]>([]);

  useEffect(() => {
    let alive = true;

    getSystemFonts()
      .then((list) => {
        if (alive) setFonts(list);
      })
      .catch(() => {});

    loadSettings()
      .then((loaded) => {
        if (!alive) return;
        setSettings({
          ...loaded,
          kindle_user: loaded.kindle_user || 'root',
          editor_font: sanitizeFont(loaded.editor_font),
        });
      })
      .catch(() => {});

    return () => {
      alive = false;
    };
  }, []);

  const persist = useCallback(async (next: AppSettings) => {
    await saveSettings(next);
    setSettings(next);
  }, []);

  const selectFont = useCallback(
    async (font: string) => {
      const updated = { ...settings, editor_font: font };
      await saveSettings(updated);
      setSettings(updated);
    },
    [settings],
  );

  return { settings, fonts, persist, selectFont };
}
