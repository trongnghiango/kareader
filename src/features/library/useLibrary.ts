/**
 * Danh sách sách trong thư viện + nhập file.
 *
 * Toàn bộ chi phí quét nằm ở Rust (`features/library/service.rs`, có cache theo
 * mtime); hook này chỉ giữ state và phát toast lỗi.
 */

import { useCallback, useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import type { BookMetadata } from '../../types';
import { importFileToLibrary, scanLibrary } from '../../shared/ipc';

type Notify = (msg: string, type?: 'success' | 'error') => void;

export interface LibraryApi {
  books: BookMetadata[];
  loadingBooks: boolean;
  refreshLibrary: () => Promise<void>;
  importDialog: () => Promise<void>;
  importPath: (sourcePath: string) => Promise<string>;
}

export function useLibrary({ notify }: { notify: Notify }): LibraryApi {
  const [books, setBooks] = useState<BookMetadata[]>([]);
  const [loadingBooks, setLoadingBooks] = useState(false);

  const refreshLibrary = useCallback(async () => {
    setLoadingBooks(true);
    try {
      setBooks(await scanLibrary());
    } catch (e: any) {
      notify(`Lỗi quét thư viện: ${String(e)}`, 'error');
    } finally {
      setLoadingBooks(false);
    }
  }, [notify]);

  const importPath = useCallback((sourcePath: string) => importFileToLibrary(sourcePath), []);

  const importDialog = useCallback(async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: [{ name: 'Ebooks & Docs', extensions: ['epub', 'pdf', 'md', 'txt', 'mobi', 'cbz'] }],
      });
      if (selected && typeof selected === 'string') {
        notify('Đang sao chép file vào thư viện...', 'success');
        const imported = await importPath(selected);
        notify(`Đã nạp thành công: ${imported}`, 'success');
        await refreshLibrary();
      }
    } catch (e: any) {
      notify(`Lỗi nhập file: ${String(e)}`, 'error');
    }
  }, [notify, importPath, refreshLibrary]);

  return { books, loadingBooks, refreshLibrary, importDialog, importPath };
}
