/** Góc trên-trái: điều hướng tab + quản lý tài liệu. */
import React from 'react';
import { Compass, BookOpen, Edit3, Monitor, Tablet, FilePlus, FileUp, FolderOpen } from 'lucide-react';
import type { AppSettings } from '../../types';
import { cornerButtonClass } from './chrome';

export interface TopLeftMenuProps {
  currentTab: 'editor' | 'local' | 'kindle' | 'reader';
  onTabChange: (tab: 'editor' | 'local' | 'kindle' | 'reader') => void;
  onNewDoc: () => void;
  onOpenFile: () => void;
  onQuickOpen: () => void;
  onImportFile: () => void;
  onOpenSettings: () => void;
  readingBookTitle?: string | null;
  settings: AppSettings;
  active: boolean;
  onToggle: () => void;
}

export const TopLeftMenu: React.FC<TopLeftMenuProps> = ({
  currentTab,
  onTabChange,
  onNewDoc,
  onOpenFile,
  onQuickOpen,
  onImportFile,
  readingBookTitle,
  settings,
  active,
  onToggle,
}) => (
  <>
      {/* =========================================================================
          1. TOP-LEFT CORNER: Navigation & Document Management
      ========================================================================= */}
      <div className="fixed top-3 left-3 pointer-events-auto">
        <button
          onClick={onToggle}
          title="Điều hướng & Quản lý tài liệu"
          className={cornerButtonClass(active)}
        >
          <Compass className="w-4 h-4" />
        </button>

        {/* Top-Left Dropdown Menu */}
        {active && (
          <div className="absolute top-11 left-0 w-64 rounded-2xl bg-bg-dark/95 border border-accent/40 shadow-2xl  p-2.5 animate-in fade-in zoom-in-95 duration-150 text-xs font-mono">
            <div className="px-2 py-1.5 text-[10px] uppercase font-bold text-accent tracking-wider border-b border-accent/20 mb-1 flex items-center justify-between">
              <span>Điều hướng</span>
              <span className="text-muted lowercase">{currentTab}</span>
            </div>

            {/* Mode: Editor */}
            <button
              onClick={() => {
                onTabChange('editor');
                onToggle();
              }}
              className={`w-full flex items-center gap-2.5 px-2.5 py-2 rounded-xl transition-all cursor-pointer ${
                currentTab === 'editor'
                  ? 'bg-accent text-bg-dark font-semibold'
                  : 'text-fg hover:bg-accent/15 hover:text-fg-strong'
              }`}
            >
              <Edit3 className="w-3.5 h-3.5 shrink-0" />
              <div className="text-left flex-1">
                <div>Soạn thảo</div>
                <div className="text-[10px] opacity-75">Kareader Markdown</div>
              </div>
            </button>

            {/* Mode: Reader (if active) */}
            {readingBookTitle && (
              <button
                onClick={() => {
                  onTabChange('reader');
                  onToggle();
                }}
                className={`w-full flex items-center gap-2.5 px-2.5 py-2 rounded-xl transition-all cursor-pointer mt-1 ${
                  currentTab === 'reader'
                    ? 'bg-accent text-bg-dark font-semibold'
                    : 'text-fg hover:bg-accent/15 hover:text-fg-strong'
                }`}
              >
                <BookOpen className="w-3.5 h-3.5 shrink-0" />
                <div className="text-left flex-1 truncate">
                  <div>Đọc sách</div>
                  <div className="text-[10px] opacity-75 truncate">{readingBookTitle}</div>
                </div>
              </button>
            )}

            {/* Mode: Local Library */}
            <button
              onClick={() => {
                onTabChange('local');
                onToggle();
              }}
              className={`w-full flex items-center gap-2.5 px-2.5 py-2 rounded-xl transition-all cursor-pointer mt-1 ${
                currentTab === 'local'
                  ? 'bg-accent text-bg-dark font-semibold'
                  : 'text-fg hover:bg-accent/15 hover:text-fg-strong'
              }`}
            >
              <Monitor className="w-3.5 h-3.5 shrink-0" />
              <div className="text-left flex-1">
                <div>Thư viện Máy tính</div>
                <div className="text-[10px] opacity-75">{settings.local_library_dir}</div>
              </div>
            </button>

            {/* Mode: Kindle KOReader Library */}
            <button
              onClick={() => {
                onTabChange('kindle');
                onToggle();
              }}
              className={`w-full flex items-center gap-2.5 px-2.5 py-2 rounded-xl transition-all cursor-pointer mt-1 ${
                currentTab === 'kindle'
                  ? 'bg-accent text-bg-dark font-semibold'
                  : 'text-fg hover:bg-accent/15 hover:text-fg-strong'
              }`}
            >
              <Tablet className="w-3.5 h-3.5 shrink-0" />
              <div className="text-left flex-1">
                <div>Máy đọc sách Kindle</div>
                <div className="text-[10px] opacity-75">KOReader SFTP</div>
              </div>
            </button>

            <div className="my-1.5 border-t border-accent/20" />

            {/* Actions: Open by path (Ctrl+P) */}
            <button
              onClick={() => {
                onQuickOpen();
                onToggle();
              }}
              className="w-full flex items-center gap-2.5 px-2.5 py-1.5 rounded-lg text-fg-dim hover:text-fg-strong hover:bg-accent/15 transition-all cursor-pointer"
            >
              <Compass className="w-3.5 h-3.5 shrink-0" />
              <span className="flex-1 text-left">Mở theo đường dẫn...</span>
              <span className="text-[10px] text-muted font-mono">Ctrl+P</span>
            </button>

            {/* Actions: New Doc */}
            <button
              onClick={() => {
                onNewDoc();
                onToggle();
              }}
              className="w-full flex items-center gap-2.5 px-2.5 py-1.5 rounded-lg text-fg-dim hover:text-fg-strong hover:bg-accent/15 transition-all cursor-pointer"
            >
              <FilePlus className="w-3.5 h-3.5 shrink-0" />
              <span>Ghi chép mới</span>
            </button>

            {/* Actions: Open File */}
            <button
              onClick={() => {
                onOpenFile();
                onToggle();
              }}
              className="w-full flex items-center gap-2.5 px-2.5 py-1.5 rounded-lg text-fg-dim hover:text-fg-strong hover:bg-accent/15 transition-all cursor-pointer mt-0.5"
            >
              <FileUp className="w-3.5 h-3.5 shrink-0" />
              <span>Mở tệp trên máy...</span>
            </button>

            {/* Actions: Import File to Library */}
            <button
              onClick={() => {
                onImportFile();
                onToggle();
              }}
              className="w-full flex items-center gap-2.5 px-2.5 py-1.5 rounded-lg text-fg-dim hover:text-fg-strong hover:bg-accent/15 transition-all cursor-pointer mt-0.5"
            >
              <FolderOpen className="w-3.5 h-3.5 shrink-0" />
              <span>Nạp sách vào Thư viện...</span>
            </button>
          </div>
        )}
      </div>
  </>
);
