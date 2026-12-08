/**
 * Danh sách sách trong thư viện + nhập file.
 *
 * Toàn bộ chi phí quét nằm ở Rust (`features/library/service.rs`, có cache theo
 * mtime); hook này chỉ giữ state và phát toast lỗi.
 *
 * Danh sách đuôi file **không** khai báo ở đây: lấy từ `list_formats` để
 * thêm định dạng chỉ cần sửa một dòng trong `reader/formats.rs`.
 */

import { useCallback, useEffect, useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import type { BookMetadata, FormatInfo } from '../../types';
import { importFileToLibrary, libraryExtensions, listFormats, scanLibrary } from '../../shared/ipc';

type Notify = (msg: string, type?: 'success' | 'error') => void;

export interface LibraryApi {
  books: BookMetadata[];
  formats: FormatInfo[];
  loadingBooks: boolean;
  refreshLibrary: () => Promise<void>;
  importDialog: () => Promise<void>;
  importPath: (sourcePath: string) => Promise<string>;
}

export function useLibrary({ notify }: { notify: Notify }): LibraryApi {
  const [books, setBooks] = useState<BookMetadata[]>([]);
  const [formats, setFormats] = useState<FormatInfo[]>([]);
  const [loadingBooks, setLoadingBooks] = useState(false);

  // Bảng định dạng là dữ liệu tĩnh của app: nạp một lần.
  useEffect(() => {
    listFormats()
      .then(setFormats)
      .catch(() => setFormats([]));
  }, []);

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
        filters: [{ name: 'Sách & tài liệu', extensions: libraryExtensions(formats) }],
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
  }, [notify, importPath, refreshLibrary, formats]);

  return { books, formats, loadingBooks, refreshLibrary, importDialog, importPath };
}
