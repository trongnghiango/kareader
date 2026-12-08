import React, { useState, useEffect, useRef, useCallback } from 'react';
import { getBookChapter, getPdfText } from '../../shared/ipc';
import { ChevronLeft, ChevronRight, Minimize2, RefreshCw } from 'lucide-react';
import { ReaderSession, AppSettings, TextWord } from '../../types';
import { ReaderHeader } from './components/ReaderHeader';
import { TocDrawer } from './components/TocDrawer';
import { ReaderCss } from './components/ReaderCss';
import { ComicCanvas } from './components/ComicCanvas';
import { useReaderPrefs } from './useReaderPrefs';
import { READER_THEME_STYLES, READER_WIDTH_CLASS } from './theme';
import { scrollPercent } from './progress';
import { stepPage } from './comicView';
import { activeAnchorFrom } from './toc';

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
  // Heading đang ở đầu khung đọc (chỉ định dạng cuộn dọc có anchor).
  const [activeAnchor, setActiveAnchor] = useState<string | null>(null);

  const prefs = useReaderPrefs();
  const scrollRef = useRef<HTMLDivElement>(null);

  // Định dạng "paged" (cbz/pdf) dùng khung ảnh riêng; còn lại cuộn dọc như cũ.
  // URL trang do Rust trả (`session.page_src` / `chapter.page_src`), KHÔNG đoán
  // từ format + số trang: PDF đếm từ 1, CBZ đếm từ 0.
  const isPaged = session.page_src != null;

  // URL ảnh của trang đang xem. Khởi tạo từ phiên; mỗi lần chuyển trang thì
  // `loadChapter` trả về `page_src` mới và ghi vào state.
  const [pageSrc, setPageSrc] = useState<string>(session.page_src ?? '');
  // Lớp chữ của trang PDF đang xem (rỗng với CBZ hoặc PDF scan).
  const [words, setWords] = useState<TextWord[]>([]);

  // Load a chapter by index
  const loadChapter = useCallback(
    async (idx: number) => {
      if (idx < 0 || idx >= session.total_chapters) return;
      setLoadingChapter(true);
      setActiveAnchor(null);
      try {
        const res = await getBookChapter(session.path, idx);
        setCurrentChapterIndex(res.chapter_index);
        setChapterHtml(res.html);
            if (res.page_src) setPageSrc(res.page_src);

        // Lớp chữ: chỉ PDF. Không chặn hiển thị — trang ảnh đã sẵn sàng trước.
        if (session.format === 'pdf') {
          getPdfText(session.path, res.chapter_index + 1)
            .then(setWords)
            .catch(() => setWords([]));
        }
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

  // Nạp lại vị trí đã lưu.
  //
  // Bản cũ chỉ làm việc này cho `epub`, nhưng con trỏ trang (`currentChapterIndex`)
  // lại khởi tạo từ `savedPos` cho MỌI định dạng. Hệ quả: mở lại một CBZ dài,
  // nhãn ghi "Trang 14/14" trong khi màn hình vẫn hiện trang 1 — đúng thứ vừa
  // thấy khi kiểm tay. Điều kiện đúng là "có nhiều hơn một trang".
  // Lớp chữ của trang PDF mở đầu tiên. `loadChapter` chỉ chạy khi có vị trí đã
  // lưu, nên trang 1 cần nạp riêng ở đây; nếu không, lần mở đầu tiên của một
  // PDF sẽ không chọn/copy được chữ cho tới khi người dùng lật trang.
  useEffect(() => {
    if (session.format !== 'pdf') return;
    getPdfText(session.path, currentChapterIndex + 1)
      .then(setWords)
      .catch(() => setWords([]));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [session.path, session.format]);

  useEffect(() => {
    if (session.total_chapters > 1 && savedPos?.chapterIndex) {
      loadChapter(savedPos.chapterIndex);
    }
    // Chỉ chạy một lần cho mỗi phiên: `loadChapter` đổi theo state khác.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Cuộn tới một heading trong tài liệu đang mở (mục lục của .md).
  //
  // Cuộn thủ công thay vì gọi scrollIntoView để không phụ thuộc hỗ trợ
  // smooth-scroll của webview và để giữ nguyên vị trí của khung đọc.
  const jumpToAnchor = useCallback((anchor: string) => {
    const container = scrollRef.current;
    if (!container) return;
    const el = document.getElementById(anchor);
    if (!el) {
      onNotify(`Không tìm thấy mục "${anchor}" trong tài liệu`, 'error');
      return;
    }
    const top =
      el.getBoundingClientRect().top -
      container.getBoundingClientRect().top +
      container.scrollTop;
    container.scrollTo({ top, behavior: 'smooth' });
    setActiveAnchor(anchor);
  }, [onNotify]);

  // Heading đang ở đầu khung đọc, để mục lục đánh dấu đúng mục.
  //
  // Đọc thẳng DOM khi cuộn thay vì dựng bảng vị trí: tài liệu .md đổi nội dung
  // theo từng tệp và theo cỡ chữ, nên mọi bảng đo sẵn đều phải đo lại.
  const syncActiveAnchor = useCallback(() => {
    const container = scrollRef.current;
    if (!container) return;
    const containerTop = container.getBoundingClientRect().top;
    const positions = Array.from(
      container.querySelectorAll<HTMLElement>('h1[id], h2[id], h3[id], h4[id], h5[id], h6[id]'),
    ).map((el) => ({ id: el.id, top: el.getBoundingClientRect().top - containerTop }));
    const anchor = activeAnchorFrom(positions);
    if (anchor) setActiveAnchor(anchor);
  }, []);

  // Nội dung đổi (mở tệp khác, sang chương khác) thì heading đang đọc cũng đổi.
  useEffect(() => {
    syncActiveAnchor();
  }, [chapterHtml, syncActiveAnchor]);

  // Track scroll progress
  const handleScroll = () => {
    if (!scrollRef.current) return;
    const { scrollTop, scrollHeight, clientHeight } = scrollRef.current;
    setScrollProgress(scrollPercent(scrollTop, scrollHeight, clientHeight));
    syncActiveAnchor();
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
        // Paged: mũi tên trái = lùi theo hướng đọc (truyện Nhật thì là *tiến*).
        const delta: 1 | -1 = isPaged && prefs.comic.rightToLeft ? 1 : -1;
        const next = stepPage(currentChapterIndex, session.total_chapters, delta, false);
        if (next !== currentChapterIndex) loadChapter(next);
      } else if (e.key === 'ArrowRight' || e.key === 'PageDown') {
        const delta: 1 | -1 = isPaged && prefs.comic.rightToLeft ? -1 : 1;
        const next = stepPage(currentChapterIndex, session.total_chapters, delta, false);
        if (next !== currentChapterIndex) loadChapter(next);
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
    isPaged,
    prefs.comic.rightToLeft,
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
          className="h-full bg-accent transition-all duration-150"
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
          activeAnchor={activeAnchor}
          onSelect={loadChapter}
          onJumpToAnchor={jumpToAnchor}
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
          {/* Paged (CBZ/PDF): khung ảnh thật, có zoom/fit/hướng đọc. */}
          {isPaged ? (
            <div className="w-full h-full">
              <ComicCanvas
                src={pageSrc}
                index={currentChapterIndex}
                total={session.total_chapters}
                prefs={prefs.comic}
                onChangePrefs={prefs.setComic}
                onNavigate={loadChapter}
                loading={loadingChapter}
                words={session.format === 'pdf' ? words : undefined}
              />
            </div>
          ) : (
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
                <RefreshCw className="w-6 h-6 animate-spin text-accent" />
                <span>Đang tải nội dung...</span>
              </div>
            ) : (
              <div
                className="kareader-content omawrite-reader-content prose max-w-none focus:outline-none"
                dangerouslySetInnerHTML={{ __html: chapterHtml }}
              />
            )}

            {/* Bottom Multi-chapter navigation (chỉ cho nội dung cuộn dọc —
                paged đã có thanh điều khiển riêng ở ComicCanvas). */}
            {session.total_chapters > 1 && !loadingChapter && !isPaged && (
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
          )}
        </div>
      </div>

      <ReaderCss />
    </div>
  );
};
