/** Drawer mục lục. */
import React from 'react';
import { BookOpen, X } from 'lucide-react';
import type { ReaderTocItem } from '../../../types';
import type { ReaderThemeStyles } from '../theme';
import { tocActiveIndex, tocClickTarget } from '../toc';
export interface TocDrawerProps {
  toc: ReaderTocItem[];
  currentChapterIndex: number;
  /** Heading đang ở đầu khung đọc (chỉ định dạng cuộn dọc). */
  activeAnchor: string | null;
  onSelect: (index: number) => void;
  /** Cuộn tới heading có id này (định dạng cuộn dọc có anchor). */
  onJumpToAnchor: (anchor: string) => void;
  onClose: () => void;
  isTocOpen: boolean;
  themeStyles: ReaderThemeStyles;
}

export const TocDrawer: React.FC<TocDrawerProps> = ({
  toc,
  currentChapterIndex,
  activeAnchor,
  onSelect,
  onJumpToAnchor,
  onClose,
  isTocOpen,
  themeStyles,
}) => {
  const activeIndex = tocActiveIndex(toc, currentChapterIndex, activeAnchor);

  return (
    <>
        {/* Table of Contents Drawer */}
        {isTocOpen && (
          <aside
            className={`w-80 h-full border-r shrink-0 flex flex-col z-30 animate-in slide-in-from-left duration-200 ${themeStyles.card} ${themeStyles.border}`}
          >
            <div className="h-12 px-4 border-b flex items-center justify-between opacity-80 font-mono text-xs">
              <span className="font-semibold flex items-center gap-2">
                <BookOpen className="w-4 h-4 text-accent" />
                Mục lục ({toc.length})
              </span>
              <button
                onClick={onClose}
                className="cursor-pointer hover:opacity-100 p-1 rounded"
              >
                <X className="w-4 h-4" />
              </button>
            </div>
            <div className="flex-1 overflow-y-auto p-2 space-y-1 font-mono text-xs">
              {toc.map((item, idx) => {
                const isSelected = idx === activeIndex;
                return (
                  <button
                    key={idx}
                    onClick={() => {
                      const target = tocClickTarget(item);
                      if ('anchor' in target) {
                        onJumpToAnchor(target.anchor);
                      } else {
                        onSelect(target.chapterIndex);
                      }
                      if (window.innerWidth < 768) {
                        onClose();
                      }
                    }}
                    className={`w-full text-left px-3 py-2 rounded-lg transition-all truncate cursor-pointer ${
                      isSelected
                        ? 'bg-accent text-bg-dark font-semibold shadow-sm'
                        : 'opacity-70 hover:opacity-100 hover:bg-black/10'
                    }`}
                  >
                    {item.title}
                  </button>
                );
              })}
            </div>
          </aside>
        )}
    </>
  );
};
