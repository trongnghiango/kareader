import React, { useState, useEffect, useCallback, useRef, Suspense, lazy } from 'react';
import { isTauri } from '@tauri-apps/api/core';
import { importFileToLibrary, initialDocumentPath, openBookReader, openDocument, readTextFile } from './shared/ipc';
import { QuickOpen } from './features/document/QuickOpen';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { CornerHUD } from './features/hud/CornerHUD';
import type { EditorViewRef } from './components/EditorView';
import { LibraryView } from './components/LibraryView';
import { ReaderView } from './features/reader/ReaderView';
import { SettingsModal } from './features/settings/SettingsModal';
import { useSettings } from './features/settings/useSettings';
import { useOmarchyTheme } from './features/settings/useOmarchyTheme';
import { useKindle } from './features/sync/useKindle';
import { KualInstallModal } from './features/kual/KualInstallModal';
import { useKual } from './features/kual/useKual';
import { useLibrary } from './features/library/useLibrary';
import { useDocument } from './features/document/useDocument';
import { AppSettings, BookMetadata, OpenTarget, ReaderSession } from './types';
import { CheckCircle2, AlertCircle, X, Upload } from 'lucide-react';

// CodeMirror 6 + markdown parser ~ nửa bundle. Chỉ tải khi thật sự mở editor
// (tab mặc định), nhờ vậy mở thẳng Thư viện/Reader không phải trả giá đó.
const EditorView = lazy(() =>
  import('./components/EditorView').then((m) => ({ default: m.EditorView }))
);

export const App: React.FC = () => {
  const [currentTab, setCurrentTab] = useState<'editor' | 'local' | 'kindle' | 'reader'>('editor');
  const { settings, fonts, persist, selectFont } = useSettings();
  useOmarchyTheme();

  const [isSettingsOpen, setIsSettingsOpen] = useState(false);
  const [isQuickOpen, setIsQuickOpen] = useState(false);

  // Font size state
  const [fontSize, setFontSize] = useState<number>(() => {
    return (
      Number(
        localStorage.getItem('kareader_font_size') ||
          localStorage.getItem('omawrite_font_size')
      ) || 18
    );
  });

  // Editor document statistics
  const [docStats, setDocStats] = useState({
    wordCount: 0,
    charCount: 0,
    readingTimeMinutes: 1,
  });

  // Active Reader Session
  const [readingSession, setReadingSession] = useState<ReaderSession | null>(null);

  // Active Document in Editor (directly bound to disk file when opened)
  const editorRef = useRef<EditorViewRef | null>(null);
  const [isDragging, setIsDragging] = useState(false);
  const [toast, setToast] = useState<{ msg: string; type: 'success' | 'error' } | null>(null);

  // Notify toast helper
  const notify = useCallback((msg: string, type: 'success' | 'error' = 'success') => {
    setToast({ msg, type });
    setTimeout(() => {
      setToast((prev) => (prev?.msg === msg ? null : prev));
    }, 4500);
  }, []);

  // Feature hooks cần `notify`, nên khởi tạo sau nó.
  const library = useLibrary({ notify });
  const { books } = library;
  const kindle = useKindle({ settings, books, notify });
  const kual = useKual({ settings, notify });
  const doc = useDocument({
    settings,
    editorRef,
    notify,
    refreshLibrary: library.refreshLibrary,
    openEditor: () => setCurrentTab('editor'),
  });

  // Global shortcuts + lần nạp đầu của thư viện
  useEffect(() => {
    // Global shortcuts: F2 or Ctrl+L toggles between Editor and Local Library
    const handleGlobalKeyDown = (e: KeyboardEvent) => {
      // Ctrl/Cmd+P: mở tệp theo đường dẫn — hành vi quen thuộc của editor khác.
      if ((e.ctrlKey || e.metaKey) && (e.key === 'p' || e.key === 'P')) {
        e.preventDefault();
        setIsQuickOpen(true);
        return;
      }
      if (
        (e.key === 'F2') ||
        ((e.ctrlKey || e.metaKey) && (e.key === 'l' || e.key === 'L'))
      ) {
        e.preventDefault();
        setCurrentTab((prev) => (prev === 'local' ? 'editor' : 'local'));
      }
    };
    window.addEventListener('keydown', handleGlobalKeyDown);

    library.refreshLibrary();

  }, [library.refreshLibrary]);

  // Drag and drop file listener
  useEffect(() => {
    if (!isTauri()) return;

    let unlisten: (() => void) | undefined;
    try {
      getCurrentWindow()
        .onDragDropEvent(async (event) => {
          if (event.payload.type === 'enter' || event.payload.type === 'over') {
            setIsDragging(true);
          } else if (event.payload.type === 'leave') {
            setIsDragging(false);
          } else if (event.payload.type === 'drop') {
            setIsDragging(false);
            const paths = event.payload.paths;
            if (paths && paths.length > 0) {
              // Intercept single .zip dropped to check if it's a KUAL extension package
              if (paths.length === 1 && paths[0].toLowerCase().endsWith('.zip')) {
                try {
                  notify(`Đang phân tích gói KUAL: ${paths[0].split('/').pop()}...`, 'success');
                  await kual.openFromPath(paths[0]);
                  return;
                } catch {
                  // Not a KUAL package, fallback to regular library import
                }
              }

              // Kéo-thả MỘT tệp = "mở tệp" (không copy), giống editor khác.
              // Thả nhiều tệp = nạp cả loạt vào thư viện. Payload drag-drop của
              // Tauri không mang thông tin phím bổ trợ, nên số tệp là tín hiệu.
              if (paths.length === 1) {
                try {
                  const target = await openDocument(paths[0]);
                  handleOpenTarget(target);
                  notify(`Đã mở: ${target.filename}`, 'success');
                  return;
                } catch (err: any) {
                  notify(`Không mở được: ${String(err)}`, 'error');
                  return;
                }
              }

              notify(`Đang nạp ${paths.length} file vào thư viện...`, 'success');
              let firstImportedPath = '';
              for (const p of paths) {
                try {
                  const dest = await importFileToLibrary(p);
                  if (!firstImportedPath) firstImportedPath = dest;
                } catch (err: any) {
                  notify(`Lỗi nạp ${p}: ${String(err)}`, 'error');
                }
              }
              notify(`Đã nạp thành công các tệp vào thư viện!`, 'success');
              library.refreshLibrary();

              // Open markdown directly if dropped
              if (
                firstImportedPath &&
                (firstImportedPath.endsWith('.md') || firstImportedPath.endsWith('.txt'))
              ) {
                try {
                  const content = await readTextFile(firstImportedPath);
                  const fname = firstImportedPath.split('/').pop() || 'tai-lieu.md';
                  doc.openContent(firstImportedPath, fname, content);
                  setCurrentTab('editor');
                  notify(`Đã mở trực tiếp "${fname}" vào trình soạn thảo`, 'success');
                } catch {
                  // Ignore
                }
              }
            }
          }
        })
        .then((fn) => {
          unlisten = fn;
        })
        .catch(() => {});
    } catch {
      // Ignore
    }

    return () => {
      if (unlisten) unlisten();
    };
  }, [notify, library.refreshLibrary]);

  // Save Settings
  const handleSaveSettings = async (newSettings: AppSettings) => {
    await persist(newSettings);
    notify('Đã lưu cấu hình KOReader & Thư viện', 'success');
    library.refreshLibrary();
    kindle.check();
  };

  // Font Selection
  const handleSelectFont = async (font: string) => {
    await selectFont(font);
    notify(`Đã chọn font: ${font}`, 'success');
  };

  // Font Size Change
  const handleChangeFontSize = (size: number) => {
    setFontSize(size);
    localStorage.setItem('kareader_font_size', String(size));
  };

  // Save Document DIRECTLY to File
  // Gửi tài liệu đang soạn: hook chỉ lo "nói chuyện Kindle", App quyết định gửi gì.
  const handleSyncMarkdownToKindle = async (asEpub: boolean) => {
    const contentToSend = editorRef.current ? editorRef.current.getCurrentText() : doc.currentDoc.content;
    const modeStr = asEpub ? 'EPUB' : 'Markdown (.md)';

    notify(`Đang đồng bộ dạng ${modeStr} sang KOReader qua Wi-Fi...`, 'success');
    await kindle.sendMarkdown({
      title: doc.currentDoc.filename,
      author: doc.currentDoc.author || 'Ka',
      content: contentToSend,
      asEpub,
    });

    notify(`Đã đồng bộ thành công "${doc.currentDoc.filename}" sang KOReader!`, 'success');
    doc.setSaveStatus(`Đã gửi KOReader (${modeStr})`);
    library.refreshLibrary();
  };

  // Mở tệp theo đường dẫn (palette Ctrl+P, drag-drop, tham số dòng lệnh).
  // Không chép vào thư viện: mở đúng tệp người dùng trỏ tới.
  const handleOpenTarget = useCallback(
    (target: OpenTarget) => {
      if (target.viewer === 'paged' || (target.viewer === 'flow' && !target.can_edit)) {
        openBookReader(target.path)
          .then((session) => {
            setReadingSession(session);
            setCurrentTab('reader');
          })
          .catch((e: any) => notify(`Không thể mở: ${String(e)}`, 'error'));
        return;
      }
      if (target.content == null) {
        notify(`Không đọc được nội dung tệp: ${target.filename}`, 'error');
        return;
      }
      doc.openContent(target.path, target.filename, target.content);
      setCurrentTab('editor');
    },
    [doc, notify],
  );

  // Mở tệp được chỉ định lúc khởi động (`kareader file.md`, "Open with").
  useEffect(() => {
    initialDocumentPath()
      .then((path) => {
        if (!path) return;
        return openDocument(path).then(handleOpenTarget);
      })
      .catch((e: any) => notify(`Không mở được tệp khởi động: ${String(e)}`, 'error'));
  }, [handleOpenTarget, notify]);

  // Open Book in Reader
  const handleOpenBook = async (book: BookMetadata) => {
    try {
      notify(`Đang mở "${book.title}" trong chế độ đọc...`, 'success');
      const session = await openBookReader(book.path);
      setReadingSession(session);
      setCurrentTab('reader');
    } catch (e: any) {
      notify(`Không thể mở sách: ${String(e)}`, 'error');
    }
  };

  return (
    <div className="flex flex-col h-screen w-screen overflow-hidden bg-bg text-fg relative select-none">
      {/* 4-Corner HUD: Absolute Minimalist Omarchy Experience */}
      {currentTab !== 'reader' && (
        <CornerHUD
        currentTab={currentTab}
        onTabChange={setCurrentTab}
        doc={doc.currentDoc}
        onNewDoc={doc.newDoc}
        onOpenFile={doc.openFromDisk}
        onQuickOpen={() => setIsQuickOpen(true)}
        onImportFile={library.importDialog}
        onSaveDoc={doc.save}
        saving={doc.savingDoc}
        saveStatus={doc.saveStatus}
        onRenameDoc={doc.rename}
        settings={settings}
        onOpenSettings={() => setIsSettingsOpen(true)}
        kindleConnected={kindle.kindleConnected}
        checkingConnection={kindle.checkingConnection}
        onCheckConnection={kindle.check}
        onSyncCurrentToKindle={handleSyncMarkdownToKindle}
        onSyncAll={kindle.syncAll}
        syncing={kindle.syncingAll}
        onExportFile={doc.exportCurrent}
        onInstallKualExtension={kual.openDialog}
        readingBookTitle={readingSession?.title}
        fonts={fonts}
        currentFont={settings.editor_font || 'JetBrainsMono Nerd Font'}
        onSelectFont={handleSelectFont}
        fontSize={fontSize}
        onChangeFontSize={handleChangeFontSize}
        stats={docStats}
        />
      )}

      {/* Main Viewport Content Area: 100% Fullscreen Canvas */}
      <main className="flex-1 flex w-full h-full overflow-hidden">
        {currentTab === 'reader' && readingSession ? (
          <ReaderView
            session={readingSession}
            settings={settings}
            onClose={() => setCurrentTab('local')}
            onOpenEditor={() => setCurrentTab('editor')}
            onEditBook={doc.editFromReader}
            onSyncToKindle={kindle.sendBook}
            onNotify={notify}
          />
        ) : currentTab === 'editor' ? (
          <Suspense
            fallback={<div className="w-full h-full bg-bg" aria-busy="true" />}
          >
            <EditorView
              key={doc.currentDoc.path || doc.currentDoc.filename}
              doc={doc.currentDoc}
              currentFont={settings.editor_font || 'JetBrainsMono Nerd Font'}
              fontSize={fontSize}
              onDocChangeDirty={doc.setDirty}
              onStatsChange={setDocStats}
              onSaveShortcut={doc.save}
              onOpenLibrary={() => setCurrentTab('local')}
              editorRef={editorRef}
            />
          </Suspense>
        ) : (
          <LibraryView
              books={books}
              formats={library.formats}
              settings={settings}
              loading={library.loadingBooks}
              mode={currentTab === 'kindle' ? 'kindle' : 'local'}
              onRefresh={library.refreshLibrary}
              onOpenBook={handleOpenBook}
              onEditBook={doc.editBook}
              onSyncBookToKindle={kindle.sendBook}
              onNotify={notify}
          />
        )}
      </main>

      <QuickOpen
        isOpen={isQuickOpen}
        onClose={() => setIsQuickOpen(false)}
        onOpened={handleOpenTarget}
        onNotify={notify}
      />

      {/* Settings Modal */}
      <SettingsModal
        isOpen={isSettingsOpen}
        onClose={() => setIsSettingsOpen(false)}
        settings={settings}
        onSave={handleSaveSettings}
        onTestConnection={kindle.testConnection}
      />

      {/* KUAL Extension Installer Modal */}
      <KualInstallModal
        isOpen={kual.isOpen}
        onClose={kual.close}
        packageInfo={kual.packageInfo}
        settings={settings}
        kindleConnected={kindle.kindleConnected}
        onCheckConnection={kindle.check}
        onInstall={kual.install}
      />

      {/* Drag and Drop Overlay */}
      {isDragging && (
        <div className="fixed inset-0 z-50 bg-bg-dark/90  border-4 border-dashed border-accent flex flex-col items-center justify-center p-8 pointer-events-none animate-in fade-in duration-150">
          <div className="w-20 h-20 rounded-2xl bg-accent/20 flex items-center justify-center text-accent mb-4">
            <Upload className="w-10 h-10 animate-bounce" />
          </div>
          <h3 className="text-xl font-bold text-fg-strong mb-2 font-mono">
            Thả file để nạp vào Thư viện sách
          </h3>
          <p className="text-sm text-fg-dim font-mono">
            Hỗ trợ: .epub, .pdf, .md, .txt, .cbz, KUAL (.zip)
          </p>
        </div>
      )}

      {/* Toast Notification */}
      {toast && (
        <div className="fixed bottom-14 right-6 z-50 flex items-center gap-3 px-4 py-3 rounded-xl bg-bg-dark border border-accent shadow-2xl text-xs font-mono animate-in slide-in-from-bottom duration-200">
          {toast.type === 'success' ? (
            <CheckCircle2 className="w-4 h-4 text-emerald-400 shrink-0" />
          ) : (
            <AlertCircle className="w-4 h-4 text-rose-400 shrink-0" />
          )}
          <span className="text-fg-strong">{toast.msg}</span>
          <button
            onClick={() => setToast(null)}
            className="text-muted hover:text-fg ml-2 cursor-pointer"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </div>
      )}
    </div>
  );
};