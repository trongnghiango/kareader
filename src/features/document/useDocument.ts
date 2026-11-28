/**
 * Tài liệu đang mở trong editor: nội dung, đường dẫn, trạng thái dirty, và các
 * thao tác mở/lưu/xuất.
 *
 * Tách khỏi App vì đây là feature có nhiều ràng buộc riêng: buffer thật nằm
 * trong CodeMirror (`editorRef`), còn `currentDoc.content` chỉ là bản chụp lúc
 * mở/save. Mọi thao tác đọc nội dung phải đi qua `getCurrentText()`.
 */

import { useCallback, useState } from 'react';
import { open, save as saveDialog } from '@tauri-apps/plugin-dialog';
import type { BookMetadata, EditorDocument, AppSettings } from '../../types';
import type { EditorViewRef } from '../../components/EditorView';
import { exportMarkdownToEpub, readTextFile, saveMarkdownFile } from '../../shared/ipc';

type Notify = (msg: string, type?: 'success' | 'error') => void;

const NEW_DOC_CONTENT = `# Ghi chép mới

Ứng dụng viết văn bản tối giản kết hợp quản lý tài liệu và đồng bộ không dây sang máy đọc sách Kindle KOReader.

## Tính năng nổi bật
- Soạn thảo và chỉnh sửa trực tiếp các tệp văn bản trên máy tính.
- Giao diện 4 góc Zen HUD tối giản, không chiếm dụng không gian.
- Kháng hoàn toàn lỗi nuốt chữ bộ gõ tiếng Việt Fcitx5.
- Đồng bộ 1-Click sang KOReader qua Wi-Fi SFTP.
`;

function initialDoc(): EditorDocument {
  return {
    path: null,
    filename: 'Ghi chép mới.md',
    content: NEW_DOC_CONTENT,
    author: 'Ka',
    isDirty: false,
  };
}

export interface DocumentApi {
  currentDoc: EditorDocument;
  savingDoc: boolean;
  saveStatus: string;
  setSaveStatus: (status: string) => void;
  /** Ghi ra đĩa, trả về đường dẫn đã ghi. */
  save: () => Promise<string>;
  rename: (filename: string, author: string) => void;
  setDirty: (dirty: boolean) => void;
  newDoc: () => void;
  openFromDisk: () => Promise<void>;
  editBook: (book: BookMetadata) => Promise<void>;
  editFromReader: (path: string, filename: string, content: string) => void;
  /** Mở nội dung đã có sẵn mà không phát toast (dùng cho kéo-thả). */
  openContent: (path: string, filename: string, content: string) => void;
  exportCurrent: () => Promise<void>;
}

export interface UseDocumentOptions {
  settings: AppSettings;
  editorRef: React.MutableRefObject<EditorViewRef | null>;
  notify: Notify;
  refreshLibrary: () => Promise<void>;
  openEditor: () => void;
}

export function useDocument({
  settings,
  editorRef,
  notify,
  refreshLibrary,
  openEditor,
}: UseDocumentOptions): DocumentApi {
  const [currentDoc, setCurrentDoc] = useState<EditorDocument>(initialDoc);
  const [savingDoc, setSavingDoc] = useState(false);
  const [saveStatus, setSaveStatus] = useState('Tài liệu mới');

  const save = useCallback(async (): Promise<string> => {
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

      setSaveStatus(`✓ Đã lưu lúc ${new Date().toLocaleTimeString()}`);
      notify(`Đã lưu trực tiếp: ${currentDoc.filename}`, 'success');
      // Chỉ quét lại thư viện khi file vừa được tạo. Sửa file đã có thì bỏ: mỗi
      // lần quét là một vòng IPC trả toàn bộ metadata + cover.
      if (wasUnsaved) void refreshLibrary();
      return targetPath;
    } catch (e: any) {
      notify(`Lỗi lưu file: ${String(e)}`, 'error');
      throw e;
    } finally {
      setSavingDoc(false);
    }
  }, [currentDoc.path, currentDoc.filename, currentDoc.content, settings.local_library_dir, editorRef, notify, refreshLibrary]);

  const rename = useCallback((filename: string, author: string) => {
    setCurrentDoc((prev) => ({ ...prev, filename, author, isDirty: true }));
    setSaveStatus('● Chưa lưu (Ctrl+S)');
  }, []);

  const setDirty = useCallback((dirty: boolean) => {
    setCurrentDoc((prev) => (prev.isDirty === dirty ? prev : { ...prev, isDirty: dirty }));
    if (dirty) setSaveStatus('● Chưa lưu (Ctrl+S)');
  }, []);

  const openContent = useCallback((path: string, filename: string, content: string) => {
    setCurrentDoc({ path, filename, author: 'Ka', content, isDirty: false });
    setSaveStatus(`Đã mở: ${filename}`);
  }, []);

  const newDoc = useCallback(() => {
    const defaultName = `Ghi-chep-${new Date().toISOString().slice(0, 10)}.md`;
    setCurrentDoc({
      path: null,
      filename: defaultName,
      content: '# Tiêu đề bài viết\n\nBắt đầu viết ở đây...\n',
      author: 'Ka',
      isDirty: false,
    });
    setSaveStatus('Tài liệu mới');
    openEditor();
    notify('Đã tạo tài liệu mới', 'success');
  }, [openEditor, notify]);

  const openFromDisk = useCallback(async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: [{ name: 'Markdown & Text Files', extensions: ['md', 'txt', 'markdown'] }],
      });
      if (selected && typeof selected === 'string') {
        notify(`Đang mở: ${selected}...`, 'success');
        const content = await readTextFile(selected);
        const filename = selected.split('/').pop() || 'tai-lieu.md';
        openContent(selected, filename, content);
        openEditor();
        notify(`Đã mở thành công: ${filename}`, 'success');
      }
    } catch (e: any) {
      notify(`Lỗi mở file: ${String(e)}`, 'error');
    }
  }, [notify, openContent, openEditor]);

  const editBook = useCallback(
    async (book: BookMetadata) => {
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
        openEditor();
        notify(`Đã mở "${book.filename}" vào trình soạn thảo`, 'success');
      } catch (e: any) {
        notify(`Không thể mở tệp: ${String(e)}`, 'error');
      }
    },
    [notify, openEditor],
  );

  const editFromReader = useCallback(
    (path: string, filename: string, content: string) => {
      setCurrentDoc({ path, filename, author: 'Ka', content, isDirty: false });
      setSaveStatus(`Đã nạp: ${filename}`);
      openEditor();
      notify(`Đã nạp "${filename}" vào trình soạn thảo`, 'success');
    },
    [notify, openEditor],
  );

  const exportCurrent = useCallback(async () => {
    try {
      const content = editorRef.current ? editorRef.current.getCurrentText() : currentDoc.content;
      const filePath = await saveDialog({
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
  }, [currentDoc.filename, currentDoc.author, currentDoc.content, editorRef, notify]);

  return {
    currentDoc,
    savingDoc,
    saveStatus,
    setSaveStatus,
    save,
    rename,
    setDirty,
    newDoc,
    openFromDisk,
    editBook,
    editFromReader,
    openContent,
    exportCurrent,
  };
}
