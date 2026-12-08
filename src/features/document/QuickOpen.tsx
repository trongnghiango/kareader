/**
 * Palette mở nhanh (`Ctrl+P`): gõ hoặc dán đường dẫn, hoặc chọn tệp vừa mở.
 *
 * Không sao chép tệp vào thư viện — đây là điểm khác biệt so với nút "Nạp sách
 * vào Thư viện", và là hành vi quen thuộc của editor khác. Đường dẫn được phân
 * loại bên Rust (`open_document`) nên luật an toàn nằm một chỗ.
 */

import React, { useEffect, useRef, useState } from 'react';
import { CornerDownLeft, FileWarning, Search, X } from 'lucide-react';
import { openDocument } from '../../shared/ipc';
import type { OpenTarget } from '../../types';

const RECENT_KEY = 'kareader_recent_paths';
const RECENT_MAX = 8;

export function readRecentPaths(): string[] {
  try {
    const raw = localStorage.getItem(RECENT_KEY);
    const parsed = raw ? JSON.parse(raw) : [];
    return Array.isArray(parsed) ? parsed.filter((p) => typeof p === 'string') : [];
  } catch {
    return [];
  }
}

export function rememberRecentPath(path: string): void {
  const next = [path, ...readRecentPaths().filter((p) => p !== path)].slice(0, RECENT_MAX);
  try {
    localStorage.setItem(RECENT_KEY, JSON.stringify(next));
  } catch {
    // localStorage đầy hoặc bị chặn: mất danh sách gần đây không phải lỗi chặn.
  }
}

interface QuickOpenProps {
  isOpen: boolean;
  onClose: () => void;
  onOpened: (target: OpenTarget) => void;
  onNotify: (msg: string, type?: 'success' | 'error') => void;
}

export const QuickOpen: React.FC<QuickOpenProps> = ({ isOpen, onClose, onOpened, onNotify }) => {
  const [query, setQuery] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [recent, setRecent] = useState<string[]>([]);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (!isOpen) return;
    setQuery('');
    setError(null);
    setRecent(readRecentPaths());
    // Focus sau khi dialog hiện, nếu không ô nhập không nhận phím.
    const id = window.setTimeout(() => inputRef.current?.focus(), 0);
    return () => window.clearTimeout(id);
  }, [isOpen]);

  if (!isOpen) return null;

  const filtered = query
    ? recent.filter((p) => p.toLowerCase().includes(query.toLowerCase()))
    : recent;

  const submit = async (path: string) => {
    if (!path.trim() || busy) return;
    setBusy(true);
    setError(null);
    try {
      const target = await openDocument(path);
      rememberRecentPath(target.path);
      onOpened(target);
      onClose();
      onNotify(`Đã mở: ${target.filename}`, 'success');
    } catch (e) {
      setError(String(e).replace(/^Error:\s*/, ''));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div
      className="fixed inset-0 z-[60] flex items-start justify-center pt-[12vh] bg-bg-dark/70"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div className="w-full max-w-xl rounded-2xl border border-accent/40 bg-bg-dark shadow-2xl overflow-hidden">
        <div className="flex items-center gap-2 px-4 h-12 border-b border-accent/20">
          <Search className="w-4 h-4 text-muted shrink-0" />
          <input
            ref={inputRef}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Escape') onClose();
              if (e.key === 'Enter') submit(query || filtered[0] || '');
            }}
            placeholder="Dán hoặc gõ đường dẫn tệp — ví dụ ~/Ghi chép.md"
            spellCheck={false}
            className="flex-1 bg-transparent text-sm text-fg-strong font-mono focus:outline-none placeholder:text-muted"
          />
          <button
            onClick={onClose}
            className="p-1 rounded text-muted hover:text-fg cursor-pointer"
            title="Đóng (Esc)"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </div>

        {error && (
          <div className="flex items-start gap-2 px-4 py-3 text-xs text-rose-300 border-b border-accent/20">
            <FileWarning className="w-4 h-4 shrink-0 mt-0.5" />
            <span className="font-mono break-all">{error}</span>
          </div>
        )}

        {filtered.length > 0 && (
          <div className="max-h-64 overflow-y-auto py-1">
            <div className="px-4 py-1 text-[10px] uppercase tracking-wider text-muted">
              Vừa mở
            </div>
            {filtered.map((p) => (
              <button
                key={p}
                onMouseDown={(e) => {
                  e.preventDefault();
                  submit(p);
                }}
                className="w-full text-left px-4 py-2 text-xs font-mono text-fg-dim hover:bg-accent/15 hover:text-fg-strong cursor-pointer truncate"
                title={p}
              >
                {p}
              </button>
            ))}
          </div>
        )}

        <div className="flex items-center justify-between px-4 h-9 border-t border-accent/20 text-[10px] text-muted font-mono">
          <span>Enter để mở · Esc để đóng</span>
          <span className="flex items-center gap-1">
            <CornerDownLeft className="w-3 h-3" />
            {busy ? 'đang mở...' : 'không chép vào thư viện'}
          </span>
        </div>
      </div>
    </div>
  );
};
