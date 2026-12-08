/**
 * Thanh trên của reader + popover tuỳ chỉnh kiểu chữ.
 *
 * Nhận `prefs` thay vì 10 prop rời; các setter giữ nguyên tên để phần JSX bên
 * trong không phải sửa — nhát này chỉ tách file, không đổi hành vi.
 */
import React from 'react';
import {
  ArrowLeft, List, Type, X, Edit3, RefreshCw, Maximize2, Palette, Check,
} from 'lucide-react';
import type { ReaderSession } from '../../../types';
import type { ReaderPrefs } from '../useReaderPrefs';
import type { ReaderThemeStyles } from '../theme';
export interface ReaderHeaderProps {
  session: ReaderSession;
  themeStyles: ReaderThemeStyles;
  currentChapterIndex: number;
  isTocOpen: boolean;
  setIsTocOpen: (open: boolean) => void;
  isStyleMenuOpen: boolean;
  setIsStyleMenuOpen: (open: boolean) => void;
  setIsZenMode: (zen: boolean) => void;
  onClose: () => void;
  onOpenEditor?: () => void;
  onEditBook?: (path: string, filename: string, content: string) => void;
  onSync: () => void;
  syncing: boolean;
  isZenMode: boolean;
  prefs: ReaderPrefs;
}

export const ReaderHeader: React.FC<ReaderHeaderProps> = ({
  session,
  themeStyles,
  currentChapterIndex,
  isTocOpen,
  setIsTocOpen,
  isStyleMenuOpen,
  setIsStyleMenuOpen,
  setIsZenMode,
  onClose,
  onOpenEditor,
  onEditBook,
  onSync,
  syncing,
  isZenMode,
  prefs,
}) => {
  const {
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
  } = prefs;

  return (
    <>
      {/* Top Header Bar */}
      {!isZenMode && (
        <header
          className={`h-14 border-b shrink-0 px-4 flex items-center justify-between select-none z-20 ${themeStyles.barBg} ${themeStyles.border}`}
        >
          {/* Left: Back to Library or Editor */}
          <div className="flex items-center gap-2 min-w-0 flex-1">
            <button
              onClick={onClose}
              className={`p-2 rounded-lg border text-xs font-mono transition-all cursor-pointer ${themeStyles.border} hover:opacity-80`}
              title="Quay lại Thư viện (Esc)"
            >
              <ArrowLeft className="w-3.5 h-3.5" />
            </button>

            {onOpenEditor && (
              <button
                onClick={onOpenEditor}
                className={`p-2 rounded-lg border text-xs font-mono transition-all cursor-pointer ${themeStyles.border} hover:opacity-80`}
                title="Quay lại Trình soạn thảo (Kareader)"
              >
                <Edit3 className="w-3.5 h-3.5" />
              </button>
            )}

            <div className="h-5 w-[1px] bg-current opacity-20 mx-1 shrink-0" />

            <div className="min-w-0 flex-1">
              <div className="flex items-center gap-2">
                <span className={`text-[9px] uppercase font-mono px-1.5 py-0.2 rounded border ${themeStyles.border} opacity-80`}>
                  {session.format}
                </span>
                <h2 className="text-xs font-semibold truncate" title={session.title}>
                  {session.title}
                </h2>
              </div>
              <p className="text-[11px] opacity-60 truncate">
                {session.author}
                {session.total_chapters > 1 && (
                  <span className="ml-2 font-mono">
                    • {session.format === 'pdf' || session.format === 'cbz' ? 'Trang' : 'Chương'}{' '}
                    {currentChapterIndex + 1}/{session.total_chapters}
                  </span>
                )}
              </p>
            </div>
          </div>

          {/* Right Controls */}
          <div className="flex items-center gap-2 shrink-0">
            {/* Table of Contents Button */}
            <button
              onClick={() => setIsTocOpen(!isTocOpen)}
              className={`p-2 rounded-lg border text-xs font-mono transition-all cursor-pointer ${
                isTocOpen ? 'bg-black/20 font-semibold ring-1 ring-emerald-500' : ''
              } ${themeStyles.border}`}
              title="Mục lục & Các chương (T)"
            >
              <List className="w-3.5 h-3.5" />
            </button>

            {/* Typography & Theme Popover Toggle */}
            <div className="relative">
              <button
                onClick={() => setIsStyleMenuOpen(!isStyleMenuOpen)}
                className={`p-2 rounded-lg border text-xs font-mono transition-all cursor-pointer ${
                  isStyleMenuOpen ? 'bg-black/20 font-semibold ring-1 ring-emerald-500' : ''
                } ${themeStyles.border}`}
                title="Tùy chỉnh font chữ & giao diện đọc"
              >
                <Type className="w-3.5 h-3.5" />
              </button>

              {/* Style & Theme Dropdown Menu */}
              {isStyleMenuOpen && (
                <div
                  className={`absolute right-0 top-full mt-2 w-72 rounded-xl p-4 shadow-2xl border z-50 animate-in fade-in zoom-in-95 duration-150 ${themeStyles.card} ${themeStyles.border}`}
                >
                  <div className="flex items-center justify-between pb-2 mb-3 border-b opacity-40">
                    <span className="text-xs font-semibold font-mono flex items-center gap-1.5">
                      <Palette className="w-3.5 h-3.5" /> Tùy chỉnh đọc
                    </span>
                    <button
                      onClick={() => setIsStyleMenuOpen(false)}
                      className="cursor-pointer opacity-70 hover:opacity-100"
                    >
                      <X className="w-3.5 h-3.5" />
                    </button>
                  </div>

                  {/* Themes */}
                  <div className="mb-4">
                    <label className="text-[11px] font-mono opacity-70 block mb-1.5">Màu nền</label>
                    <div className="grid grid-cols-4 gap-1.5">
                      {(
                        [
                          { id: 'omarchy', label: 'Omarchy', bg: 'bg-bg', text: 'text-fg' },
                          { id: 'sepia', label: 'Sepia', bg: 'bg-[#fbf0d9]', text: 'text-[#433422]' },
                          { id: 'black', label: 'OLED', bg: 'bg-[#000000]', text: 'text-[#ffffff]' },
                          { id: 'light', label: 'Sáng', bg: 'bg-[#ffffff]', text: 'text-[#222222]' },
                        ] as const
                      ).map((th) => (
                        <button
                          key={th.id}
                          onClick={() => setTheme(th.id)}
                          className={`py-1.5 px-2 rounded-lg border text-[10px] font-mono flex flex-col items-center gap-1 cursor-pointer transition-all ${th.bg} ${th.text} ${
                            theme === th.id ? 'ring-2 ring-emerald-500 font-bold' : 'opacity-80 hover:opacity-100'
                          }`}
                        >
                          <span>{th.label}</span>
                          {theme === th.id && <Check className="w-2.5 h-2.5" />}
                        </button>
                      ))}
                    </div>
                  </div>

                  {/* Font Size */}
                  <div className="mb-4">
                    <div className="flex justify-between items-center mb-1.5">
                      <label className="text-[11px] font-mono opacity-70">Cỡ chữ</label>
                      <span className="text-xs font-mono font-bold">{fontSize}px</span>
                    </div>
                    <div className="flex items-center gap-2">
                      <button
                        onClick={() => setFontSize((s) => Math.max(12, s - 2))}
                        className={`flex-1 py-1 rounded border text-xs font-mono cursor-pointer hover:bg-black/10 ${themeStyles.border}`}
                      >
                        A -
                      </button>
                      <button
                        onClick={() => setFontSize((s) => Math.min(32, s + 2))}
                        className={`flex-1 py-1 rounded border text-xs font-mono cursor-pointer hover:bg-black/10 ${themeStyles.border}`}
                      >
                        A +
                      </button>
                    </div>
                  </div>

                  {/* Font Family */}
                  <div className="mb-4">
                    <label className="text-[11px] font-mono opacity-70 block mb-1.5">Font chữ</label>
                    <div className="grid grid-cols-3 gap-1.5">
                      {[
                        { id: 'IBM Plex Mono', label: 'Mono' },
                        { id: 'Merriweather, Georgia, serif', label: 'Serif' },
                        { id: '-apple-system, system-ui, sans-serif', label: 'Sans' },
                      ].map((f) => (
                        <button
                          key={f.id}
                          onClick={() => setFontFamily(f.id)}
                          className={`py-1.5 px-2 rounded-lg border text-[11px] font-mono cursor-pointer transition-all ${themeStyles.border} ${
                            fontFamily === f.id ? 'bg-emerald-500/20 font-bold border-emerald-500' : 'opacity-70 hover:opacity-100'
                          }`}
                        >
                          {f.label}
                        </button>
                      ))}
                    </div>
                  </div>

                  {/* Line Height & Width */}
                  <div className="grid grid-cols-2 gap-2">
                    <div>
                      <label className="text-[11px] font-mono opacity-70 block mb-1">Dãn dòng</label>
                      <select
                        value={lineHeight}
                        onChange={(e) => setLineHeight(Number(e.target.value))}
                        className={`w-full p-1 rounded border text-xs font-mono cursor-pointer bg-transparent ${themeStyles.border}`}
                      >
                        <option value={1.5} className="text-black">1.5x</option>
                        <option value={1.8} className="text-black">1.8x</option>
                        <option value={2.0} className="text-black">2.0x</option>
                      </select>
                    </div>
                    <div>
                      <label className="text-[11px] font-mono opacity-70 block mb-1">Độ rộng</label>
                      <select
                        value={maxWidth}
                        onChange={(e) => setMaxWidth(e.target.value as any)}
                        className={`w-full p-1 rounded border text-xs font-mono cursor-pointer bg-transparent ${themeStyles.border}`}
                      >
                        <option value="normal" className="text-black">Chuẩn (720px)</option>
                        <option value="wide" className="text-black">Rộng (920px)</option>
                        <option value="full" className="text-black">Toàn viền</option>
                      </select>
                    </div>
                  </div>
                </div>
              )}
            </div>

            {/* Edit in Omawrite (if Markdown or Text) */}
            {['md', 'txt', 'markdown'].includes(session.format.toLowerCase()) && session.raw_text && onEditBook && (
              <button
                onClick={() => onEditBook(session.path, session.filename, session.raw_text!)}
                className={`p-2 rounded-lg border text-xs font-mono transition-all cursor-pointer ${themeStyles.border} hover:opacity-80`}
                title="Mở chỉnh sửa trực tiếp tệp này trong Kareader"
              >
                <Edit3 className="w-3.5 h-3.5 text-emerald-400" />
              </button>
            )}

            {/* Sync to Kindle Button */}
            <button
              onClick={onSync}
              disabled={syncing}
              className={`p-2 rounded-lg bg-accent hover:bg-accent-hover text-bg-dark font-semibold text-xs font-mono transition-all cursor-pointer shadow-sm active:scale-95`}
              title="Bắn trực tiếp sang KOReader qua Wi-Fi SFTP"
            >
              <RefreshCw className={`w-3.5 h-3.5 ${syncing ? 'animate-spin' : ''}`} />
            </button>

            {/* Zen Mode Button */}
            <button
              onClick={() => setIsZenMode(true)}
              className={`p-1.5 rounded-lg border transition-all cursor-pointer ${themeStyles.border} opacity-80 hover:opacity-100`}
              title="Chế độ đọc tập trung (Zen Mode - phím Z)"
            >
              <Maximize2 className="w-3.5 h-3.5" />
            </button>
          </div>
        </header>
      )}
    </>
  );
};
