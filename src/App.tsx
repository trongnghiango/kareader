import React, { useState, useEffect, useCallback, useRef, Suspense, lazy } from 'react';
import { isTauri } from '@tauri-apps/api/core';
import {
  exportMarkdownToEpub,
  importFileToLibrary,
  openBookReader,
  readTextFile,
  saveMarkdownFile,
} from './shared/ipc';
import { open, save } from '@tauri-apps/plugin-dialog';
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
import {
  AppSettings,
  BookMetadata,
  EditorDocument,
  ReaderSession,
} from './types';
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
  const [savingDoc, setSavingDoc] = useState(false);
  const [saveStatus, setSaveStatus] = useState<string>('Tài liệu mới');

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
  const [currentDoc, setCurrentDoc] = useState<EditorDocument>({
    path: null,
    filename: 'Ghi chép mới.md',
    content: `# Ghi chép mới

Ứng dụng viết văn bản tối giản kết hợp quản lý tài liệu và đồng bộ không dây sang máy đọc sách Kindle KOReader.

## Tính năng nổi bật
- Soạn thảo và chỉnh sửa trực tiếp các tệp văn bản trên máy tính.
- Giao diện 4 góc Zen HUD tối giản, không chiếm dụng không gian.
- Kháng hoàn toàn lỗi nuốt chữ bộ gõ tiếng Việt Fcitx5.
- Đồng bộ 1-Click sang KOReader qua Wi-Fi SFTP.
`,
    author: 'Ka',
    isDirty: false,
  });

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

  // Global shortcuts + lần nạp đầu của thư viện
  useEffect(() => {
    // Global shortcuts: F2 or Ctrl+L toggles between Editor and Local Library
    const handleGlobalKeyDown = (e: KeyboardEvent) => {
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
                  setCurrentDoc({
                    path: firstImportedPath,
                    filename: fname,
                    author: 'Ka',
                    content,
                    isDirty: false,
                  });
                  setSaveStatus(`Đã mở: ${fname}`);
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
  const handleSaveCurrentDoc = useCallback(async (): Promise<string> => {
    setSavingDoc(true);
    const contentToSave = editorRef.current ? editorRef.current.getCurrentText() : currentDoc.content;

    const wasUnsaved = !currentDoc.path;
    let targetPath = currentDoc.path;
    if (!targetPath) {
      const cleanName = currentDoc.filename.endsWith('.md')
        ? currentDoc.filename
        : `${currentDoc.filename}.md`;
      targetPath = `${settings.local_library_dir}/${cleanName}`;
    }

    try {
      await saveMarkdownFile(targetPath, contentToSave);

      setCurrentDoc((prev) => ({
        ...prev,
        path: targetPath,
        content: contentToSave,
        isDirty: false,
      }));

      const timeStr = new Date().toLocaleTimeString();
      setSaveStatus(`✓ Đã lưu lúc ${timeStr}`);
      notify(`Đã lưu trực tiếp: ${currentDoc.filename}`, 'success');
      // Chỉ quét lại thư viện khi file vừa được tạo (cần xuất hiện trong danh
      // sách). Sửa file đã có thì bỏ: mỗi lần quét là 1 vòng IPC trả toàn bộ
      // metadata + cover của cả thư viện.
      if (wasUnsaved) library.refreshLibrary();
      return targetPath;
    } catch (e: any) {
      notify(`Lỗi lưu file: ${String(e)}`, 'error');
      throw e;
    } finally {
      setSavingDoc(false);
    }
  }, [currentDoc.path, currentDoc.filename, currentDoc.content, settings.local_library_dir, notify, library.refreshLibrary]);

  // Rename Document
  const handleRenameDoc = (filename: string, author: string) => {
    setCurrentDoc((prev) => ({
      ...prev,
      filename,
      author,
      isDirty: true,
    }));
    setSaveStatus('● Chưa lưu (Ctrl+S)');
  };

  // Stable callback for document dirty changes without triggering re-render cascades
  const handleDocChangeDirty = useCallback((dirty: boolean) => {
    setCurrentDoc((prev) => (prev.isDirty === dirty ? prev : { ...prev, isDirty: dirty }));
    if (dirty) setSaveStatus('● Chưa lưu (Ctrl+S)');
  }, []);

  // Create New Document
  const handleNewDoc = () => {
    const defaultName = `Ghi-chep-${new Date().toISOString().slice(0, 10)}.md`;
    setCurrentDoc({
      path: null,
      filename: defaultName,
      content: '# Tiêu đề bài viết\n\nBắt đầu viết ở đây...\n',
      author: 'Ka',
      isDirty: false,
    });
    setSaveStatus('Tài liệu mới');
    setCurrentTab('editor');
    notify('Đã tạo tài liệu mới', 'success');
  };

  // Open file from disk via File Dialog directly into Editor
  const handleOpenFileFromDisk = async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: [{ name: 'Markdown & Text Files', extensions: ['md', 'txt', 'markdown'] }],
      });
      if (selected && typeof selected === 'string') {
        notify(`Đang mở: ${selected}...`, 'success');
        const content = await readTextFile(selected);
        const filename = selected.split('/').pop() || 'tai-lieu.md';

        setCurrentDoc({
          path: selected,
          filename,
          author: 'Ka',
          content,
          isDirty: false,
        });
        setSaveStatus(`Đã mở: ${filename}`);
        setCurrentTab('editor');
        notify(`Đã mở thành công: ${filename}`, 'success');
      }
    } catch (e: any) {
      notify(`Lỗi mở file: ${String(e)}`, 'error');
    }
  };

  // Edit Book directly from Library or Reader
  const handleEditBook = async (book: BookMetadata) => {
    try {
      notify(`Đang nạp "${book.filename}" để chỉnh sửa...`, 'success');
      const content = await readTextFile(book.path);
      setCurrentDoc({
        path: book.path,
        filename: book.filename,
        author: book.author || 'Ka',
        content,
        isDirty: false,
      });
      setSaveStatus(`Đã mở: ${book.filename}`);
      setCurrentTab('editor');
      notify(`Đã mở "${book.filename}" vào trình soạn thảo`, 'success');
    } catch (e: any) {
      notify(`Không thể mở tệp: ${String(e)}`, 'error');
    }
  };

  // Edit Book from Reader with raw text
  const handleEditFromReader = (path: string, filename: string, content: string) => {
    setCurrentDoc({
      path,
      filename,
      author: 'Ka',
      content,
      isDirty: false,
    });
    setSaveStatus(`Đã nạp: ${filename}`);
    setCurrentTab('editor');
    notify(`Đã nạp "${filename}" vào trình soạn thảo`, 'success');
  };

  // Gửi tài liệu đang soạn: hook chỉ lo "nói chuyện Kindle", App quyết định gửi gì.
  const handleSyncMarkdownToKindle = async (asEpub: boolean) => {
    const contentToSend = editorRef.current ? editorRef.current.getCurrentText() : currentDoc.content;
    const modeStr = asEpub ? 'EPUB' : 'Markdown (.md)';

    notify(`Đang đồng bộ dạng ${modeStr} sang KOReader qua Wi-Fi...`, 'success');
    await kindle.sendMarkdown({
      title: currentDoc.filename,
      author: currentDoc.author || 'Ka',
      content: contentToSend,
      asEpub,
    });

    notify(`Đã đồng bộ thành công "${currentDoc.filename}" sang KOReader!`, 'success');
    setSaveStatus(`Đã gửi KOReader (${modeStr})`);
    library.refreshLibrary();
  };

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

  // Export Dialog
  const handleExportCurrent = async () => {
    try {
      const content = editorRef.current ? editorRef.current.getCurrentText() : currentDoc.content;
      const filePath = await save({
        defaultPath: currentDoc.filename,
        filters: [
          { name: 'Markdown', extensions: ['md'] },
          { name: 'EPUB Ebook', extensions: ['epub'] },
        ],
      });
      if (filePath) {
        if (filePath.endsWith('.epub')) {
          await exportMarkdownToEpub({
            title: currentDoc.filename.replace(/\.[^/.]+$/, ''),
            author: currentDoc.author || 'Ka',
            markdownContent: content,
            savePath: filePath,
          });
        } else {
          await saveMarkdownFile(filePath, content);
        }
        notify(`Đã xuất file thành công ra: ${filePath}`, 'success');
      }
    } catch (e: any) {
      notify(`Lỗi xuất file: ${String(e)}`, 'error');
    }
  };

  return (
    <div className="flex flex-col h-screen w-screen overflow-hidden bg-[#111c18] text-[#C1C497] relative select-none">
      {/* 4-Corner HUD: Absolute Minimalist Omarchy Experience */}
      {currentTab !== 'reader' && (
        <CornerHUD
        currentTab={currentTab}
        onTabChange={setCurrentTab}
        doc={currentDoc}
        onNewDoc={handleNewDoc}
        onOpenFile={handleOpenFileFromDisk}
        onImportFile={library.importDialog}
        onSaveDoc={handleSaveCurrentDoc}
        saving={savingDoc}
        saveStatus={saveStatus}
        onRenameDoc={handleRenameDoc}
        settings={settings}
        onOpenSettings={() => setIsSettingsOpen(true)}
        kindleConnected={kindle.kindleConnected}
        checkingConnection={kindle.checkingConnection}
        onCheckConnection={kindle.check}
        onSyncCurrentToKindle={handleSyncMarkdownToKindle}
        onSyncAll={kindle.syncAll}
        syncing={kindle.syncingAll}
        onExportFile={handleExportCurrent}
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
            onEditBook={handleEditFromReader}
            onSyncToKindle={kindle.sendBook}
            onNotify={notify}
          />
        ) : currentTab === 'editor' ? (
          <Suspense
            fallback={<div className="w-full h-full bg-[#111c18]" aria-busy="true" />}
          >
            <EditorView
              key={currentDoc.path || currentDoc.filename}
              doc={currentDoc}
              currentFont={settings.editor_font || 'JetBrainsMono Nerd Font'}
              fontSize={fontSize}
              onDocChangeDirty={handleDocChangeDirty}
              onStatsChange={setDocStats}
              onSaveShortcut={handleSaveCurrentDoc}
              onOpenLibrary={() => setCurrentTab('local')}
              editorRef={editorRef}
            />
          </Suspense>
        ) : (
          <LibraryView
              books={books}
              settings={settings}
              loading={library.loadingBooks}
              mode={currentTab === 'kindle' ? 'kindle' : 'local'}
              onRefresh={library.refreshLibrary}
              onOpenBook={handleOpenBook}
              onEditBook={handleEditBook}
              onSyncBookToKindle={kindle.sendBook}
              onNotify={notify}
          />
        )}
      </main>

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
        <div className="fixed inset-0 z-50 bg-[#0c1512]/90  border-4 border-dashed border-[#509475] flex flex-col items-center justify-center p-8 pointer-events-none animate-in fade-in duration-150">
          <div className="w-20 h-20 rounded-2xl bg-[#509475]/20 flex items-center justify-center text-[#509475] mb-4">
            <Upload className="w-10 h-10 animate-bounce" />
          </div>
          <h3 className="text-xl font-bold text-[#F7E8B2] mb-2 font-mono">
            Thả file để nạp vào Thư viện sách
          </h3>
          <p className="text-sm text-[#81B8A8] font-mono">
            Hỗ trợ: .epub, .pdf, .md, .txt, .cbz, KUAL (.zip)
          </p>
        </div>
      )}

      {/* Toast Notification */}
      {toast && (
        <div className="fixed bottom-14 right-6 z-50 flex items-center gap-3 px-4 py-3 rounded-xl bg-[#0c1512] border border-[#509475] shadow-2xl text-xs font-mono animate-in slide-in-from-bottom duration-200">
          {toast.type === 'success' ? (
            <CheckCircle2 className="w-4 h-4 text-emerald-400 shrink-0" />
          ) : (
            <AlertCircle className="w-4 h-4 text-rose-400 shrink-0" />
          )}
          <span className="text-[#F7E8B2]">{toast.msg}</span>
          <button
            onClick={() => setToast(null)}
            className="text-[#53685B] hover:text-[#C1C497] ml-2 cursor-pointer"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </div>
      )}
    </div>
  );
};