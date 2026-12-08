/**
 * Tuỳ chọn đọc (theme, cỡ chữ, font, dãn dòng, độ rộng) + persist localStorage.
 *
 * Tách khỏi ReaderView để component không phải chứa 5 useState + 5 useEffect.
 * Vẫn đọc các khoá `omawrite_*` cũ để không mất cấu hình của người dùng cũ.
 */

import { useEffect, useState } from 'react';
import type { ReaderMaxWidth, ReaderTheme } from './theme';
import { DEFAULT_COMIC_PREFS, type ComicPrefs } from './comicView';

export interface ReaderPrefs {
  theme: ReaderTheme;
  setTheme: (t: ReaderTheme) => void;
  fontSize: number;
  setFontSize: React.Dispatch<React.SetStateAction<number>>;
  fontFamily: string;
  setFontFamily: (f: string) => void;
  lineHeight: number;
  setLineHeight: (v: number) => void;
  maxWidth: ReaderMaxWidth;
  setMaxWidth: (w: ReaderMaxWidth) => void;
  /** Chế độ đọc truyện tranh/PDF: fit + hướng đọc. */
  comic: ComicPrefs;
  setComic: (c: ComicPrefs) => void;
}

export function useReaderPrefs(): ReaderPrefs {
    // Typography & Theme state with localStorage
    const [theme, setTheme] = useState<ReaderTheme>(() => {
      return (
        (localStorage.getItem('kareader_theme') ||
          localStorage.getItem('omawrite_reader_theme')) as ReaderTheme
      ) || 'omarchy';
    });
    const [fontSize, setFontSize] = useState<number>(() => {
      return (
        Number(
          localStorage.getItem('kareader_fontsize') ||
            localStorage.getItem('omawrite_reader_fontsize')
        ) || 18
      );
    });
    const [fontFamily, setFontFamily] = useState<string>(() => {
      return (
        localStorage.getItem('kareader_fontfamily') ||
        localStorage.getItem('omawrite_reader_fontfamily') ||
        'JetBrainsMono Nerd Font'
      );
    });
    const [lineHeight, setLineHeight] = useState<number>(() => {
      return (
        Number(
          localStorage.getItem('kareader_lineheight') ||
            localStorage.getItem('omawrite_reader_lineheight')
        ) || 1.8
      );
    });
    const [maxWidth, setMaxWidth] = useState<'normal' | 'wide' | 'full'>(() => {
      return (
        ((localStorage.getItem('kareader_maxwidth') ||
          localStorage.getItem('omawrite_reader_maxwidth')) as any) || 'normal'
      );
    });
  const [comic, setComic] = useState<ComicPrefs>(() => {
    try {
      const raw = localStorage.getItem('kareader_comic_prefs');
      const parsed = raw ? JSON.parse(raw) : null;
      if (parsed && (parsed.fit === 'width' || parsed.fit === 'height' || parsed.fit === 'page')) {
        return { fit: parsed.fit, rightToLeft: Boolean(parsed.rightToLeft) };
      }
    } catch {
      // Giá trị hỏng: rơi về mặc định thay vì làm hỏng cả reader.
    }
    return DEFAULT_COMIC_PREFS;
  });

  useEffect(() => {
    localStorage.setItem('kareader_comic_prefs', JSON.stringify(comic));
  }, [comic]);

  // Persist: 5 effect riêng để mỗi khoá chỉ ghi khi giá trị của nó đổi.
  useEffect(() => {
    localStorage.setItem('kareader_theme', theme);
  }, [theme]);
  useEffect(() => {
    localStorage.setItem('kareader_fontsize', fontSize.toString());
  }, [fontSize]);
  useEffect(() => {
    localStorage.setItem('kareader_fontfamily', fontFamily);
  }, [fontFamily]);
  useEffect(() => {
    localStorage.setItem('kareader_lineheight', lineHeight.toString());
  }, [lineHeight]);
  useEffect(() => {
    localStorage.setItem('kareader_maxwidth', maxWidth);
  }, [maxWidth]);

  return {
    theme,
    setTheme,
    fontSize,
    setFontSize,
    fontFamily,
    setFontFamily,
    lineHeight,
    setLineHeight,
    maxWidth,
    setMaxWidth,
    comic,
    setComic,
  };
}
