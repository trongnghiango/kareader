import React, { useState, useEffect, useRef, useCallback } from 'react';
import { getBookChapter } from '../../shared/ipc';
import { ChevronLeft, ChevronRight, Minimize2, RefreshCw } from 'lucide-react';
import { ReaderSession, AppSettings } from '../../types';
import { ReaderHeader } from './components/ReaderHeader';
import { TocDrawer } from './components/TocDrawer';
import { ReaderCss } from './components/ReaderCss';
import { useReaderPrefs } from './useReaderPrefs';
import { READER_THEME_STYLES, READER_WIDTH_CLASS } from './theme';

interface ReaderViewProps {
  session: ReaderSession;
  settings: AppSettings;
  onClose: () => void;
  onOpenEditor?: () => void;
  onEditBook?: (path: string, filename: string, content: string) => void;
  onSyncToKindle: (path: string) => Promise<void>;
  onNotify: (msg: string, type?: 'success' | 'error') => void;
}


export const ReaderView: React.FC<ReaderViewProps> = ({
  session,
  settings: _settings,
  onClose,
  onOpenEditor,
  onEditBook,
  onSyncToKindle,
  onNotify,
}) => {
  // Saved reading position in localStorage
  const storageKey = `kareader_pos_${session.path}`;
  const savedPos = (() => {
    try {
      const raw = localStorage.getItem(storageKey);
      return raw ? JSON.parse(raw) : null;
    } catch {
      return null;
    }
  })();

  const [currentChapterIndex, setCurrentChapterIndex] = useState<number>(
    savedPos?.chapterIndex ?? session.current_chapter ?? 0
  );
  const [chapterHtml, setChapterHtml] = useState<string>(session.chapter_html);
  const [loadingChapter, setLoadingChapter] = useState(false);
  const [isTocOpen, setIsTocOpen] = useState(false);
  const [isStyleMenuOpen, setIsStyleMenuOpen] = useState(false);
  const [syncing, setSyncing] = useState(false);
  const [isZenMode, setIsZenMode] = useState(false);
  const [scrollProgress, setScrollProgress] = useState(0);

  const prefs = useReaderPrefs();
  const scrollRef = useRef<HTMLDivElement>(null);

  // Load a chapter by index
  const loadChapter = useCallback(
    async (idx: number) => {
      if (idx < 0 || idx >= session.total_chapters) return;
      setLoadingChapter(true);
      try {
        const res = await getBookChapter(session.path, idx);
        setCurrentChapterIndex(res.chapter_index);
        setChapterHtml(res.html);
        if (scrollRef.current) {
          scrollRef.current.scrollTop = 0;
        }
        localStorage.setItem(storageKey, JSON.stringify({ chapterIndex: res.chapter_index }));
      } catch (e: any) {
        onNotify(`Lỗi tải chương: ${String(e)}`, 'error');
      } finally {
        setLoadingChapter(false);
      }
    },
    [session.path, session.total_chapters, storageKey, onNotify]
  );

  // If saved chapter index was different from initial chapter 0, load it
  useEffect(() => {
    if (savedPos?.chapterIndex && savedPos.chapterIndex !== 0 && session.format === 'epub') {
      loadChapter(savedPos.chapterIndex);
    }
  }, []);

  // Track scroll progress
  const handleScroll = () => {
    if (!scrollRef.current) return;
    const { scrollTop, scrollHeight, clientHeight } = scrollRef.current;
    const maxScroll = scrollHeight - clientHeight;
    if (maxScroll <= 0) {
      setScrollProgress(100);
    } else {
      const pct = Math.min(100, Math.max(0, Math.round((scrollTop / maxScroll) * 100)));
      setScrollProgress(pct);
    }
  };

  // Keyboard navigation
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;

      if (e.key === 'Escape') {
        if (isTocOpen) setIsTocOpen(false);
        else if (isStyleMenuOpen) setIsStyleMenuOpen(false);
        else if (isZenMode) setIsZenMode(false);
        else onClose();
      } else if (e.key === 'ArrowLeft' || e.key === 'PageUp') {
        if (session.total_chapters > 1 && currentChapterIndex > 0) {
          loadChapter(currentChapterIndex - 1);
        }
      } else if (e.key === 'ArrowRight' || e.key === 'PageDown') {
        if (session.total_chapters > 1 && currentChapterIndex < session.total_chapters - 1) {
          loadChapter(currentChapterIndex + 1);
        }
      } else if (e.key === 't' || e.key === 'T') {
        setIsTocOpen((prev) => !prev);
      } else if (e.key === 'z' || e.key === 'Z') {
        setIsZenMode((prev) => !prev);
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [
    isTocOpen,
    isStyleMenuOpen,
    isZenMode,
    session.total_chapters,
    currentChapterIndex,
    loadChapter,
    onClose,
  ]);

  // Sync to Kindle
  const handleSync = async () => {
    setSyncing(true);
    try {
      onNotify(`Đang bắn "${session.title}" sang Kindle KOReader...`, 'success');
      await onSyncToKindle(session.path);
      onNotify(`Đã đồng bộ thành công sang KOReader!`, 'success');
    } catch (e: any) {
      onNotify(`Lỗi đồng bộ: ${String(e)}`, 'error');
    } finally {
      setSyncing(false);
    }
  };

  const themeStyles = READER_THEME_STYLES[prefs.theme];
  const widthClass = READER_WIDTH_CLASS[prefs.maxWidth];

  return (
    <div className={`flex flex-col h-full w-full select-text ${themeStyles.bg} ${themeStyles.text} transition-colors duration-200 relative overflow-hidden`}>
      <ReaderHeader
        session={session}
        themeStyles={themeStyles}
        currentChapterIndex={currentChapterIndex}
        isTocOpen={isTocOpen}
        setIsTocOpen={setIsTocOpen}
        isStyleMenuOpen={isStyleMenuOpen}
        setIsStyleMenuOpen={setIsStyleMenuOpen}
        setIsZenMode={setIsZenMode}
        onClose={onClose}
        onOpenEditor={onOpenEditor}
        onEditBook={onEditBook}
        onSync={handleSync}
        syncing={syncing}
        isZenMode={isZenMode}
        prefs={prefs}
      />

      {/* Reading Progress Bar (Top) */}
      <div className="h-0.5 w-full bg-black/10 shrink-0 relative overflow-hidden">
        <div
          className="h-full bg-[#509475] transition-all duration-150"
          style={{ width: `${scrollProgress}%` }}
        />
      </div>

      {/* Zen Mode Exit Button Overlay */}
      {isZenMode && (
        <button
          onClick={() => setIsZenMode(false)}
          className="fixed top-3 right-4 z-50 p-2 rounded-full bg-black/60 text-white/80 hover:text-white  border border-white/20 transition-all cursor-pointer shadow-xl hover:scale-110"
          title="Thoát chế độ Zen (Esc hoặc Z)"
        >
          <Minimize2 className="w-4 h-4" />
        </button>
      )}

      {/* Main Content Area */}
      <div className="flex-1 flex overflow-hidden relative">
        <TocDrawer
          toc={session.toc}
          currentChapterIndex={currentChapterIndex}
          onSelect={loadChapter}
          onClose={() => setIsTocOpen(false)}
          isTocOpen={isTocOpen}
          themeStyles={themeStyles}
        />

        {/* Reader Canvas / Document Scroll View */}
        <div
          ref={scrollRef}
          onScroll={handleScroll}
          className="flex-1 h-full overflow-y-auto overflow-x-hidden flex flex-col items-center p-6 md:p-12 relative"
        >
          {/* Universal Reader Canvas: EPUB / PDF / CBZ / Markdown / TXT */}
          <article
            className={`w-full ${widthClass} transition-all duration-150`}
            style={{
              fontFamily: prefs.fontFamily,
              fontSize: `${prefs.fontSize}px`,
              lineHeight: prefs.lineHeight,
            }}
          >
            {loadingChapter ? (
              <div className="py-20 flex flex-col items-center justify-center opacity-60 font-mono text-xs gap-3">
                <RefreshCw className="w-6 h-6 animate-spin text-[#509475]" />
                <span>Đang tải nội dung...</span>
              </div>
            ) : (
              <div
                className="kareader-content omawrite-reader-content prose max-w-none focus:outline-none"
                dangerouslySetInnerHTML={{ __html: chapterHtml }}
              />
            )}

            {/* Bottom Multi-chapter / Multi-page Navigation */}
            {session.total_chapters > 1 && !loadingChapter && (
              <div className="mt-16 pt-8 border-t border-current opacity-30 flex items-center justify-between text-xs font-mono select-none">
                <button
                  onClick={() => loadChapter(currentChapterIndex - 1)}
                  disabled={currentChapterIndex <= 0}
                  className="flex items-center gap-1.5 px-3 py-2 rounded-lg border border-current disabled:opacity-20 hover:opacity-100 cursor-pointer disabled:cursor-not-allowed"
                >
                  <ChevronLeft className="w-4 h-4" />
                  <span>{session.format === 'pdf' || session.format === 'cbz' ? 'Trang trước' : 'Chương trước'}</span>
                </button>

                <span className="opacity-80">
                  {session.format === 'pdf' || session.format === 'cbz' ? 'Trang' : 'Chương'} {currentChapterIndex + 1} / {session.total_chapters}
                </span>

                <button
                  onClick={() => loadChapter(currentChapterIndex + 1)}
                  disabled={currentChapterIndex >= session.total_chapters - 1}
                  className="flex items-center gap-1.5 px-3 py-2 rounded-lg border border-current disabled:opacity-20 hover:opacity-100 cursor-pointer disabled:cursor-not-allowed"
                >
                  <span>{session.format === 'pdf' || session.format === 'cbz' ? 'Trang kế' : 'Chương sau'}</span>
                  <ChevronRight className="w-4 h-4" />
                </button>
              </div>
            )}
          </article>
        </div>
      </div>

      <ReaderCss />
    </div>
  );
};
