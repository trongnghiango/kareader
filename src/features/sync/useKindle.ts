/**
 * Trạng thái kết nối + các thao tác gửi sang máy đọc sách.
 *
 * Hook này chỉ biết "nói chuyện với Kindle": địa chỉ lấy từ settings, thiết bị
 * đang online hay không, và gửi file. Việc *gửi cái gì* (nội dung editor, sách
 * trong thư viện) do nơi gọi quyết định — nhờ vậy hook không phụ thuộc editor.
 */

import { useCallback, useEffect, useState } from 'react';
import type { AppSettings, BookMetadata } from '../../types';
import { sendBookToKindle, sendMarkdownToKindle, testKindleConnection } from '../../shared/ipc';

type Notify = (msg: string, type?: 'success' | 'error') => void;

export interface SendMarkdownArgs {
  title: string;
  author: string;
  content: string;
  asEpub: boolean;
}

export interface KindleApi {
  kindleConnected: boolean | null;
  checkingConnection: boolean;
  syncingAll: boolean;
  /** Dò kết nối theo settings hiện tại (không throw). */
  check: () => Promise<void>;
  /** Test một cấu hình cụ thể từ form Settings. */
  testConnection: (ip: string, port: number, user: string, password: string) => Promise<string>;
  sendBook: (localPath: string) => Promise<void>;
  sendMarkdown: (args: SendMarkdownArgs) => Promise<void>;
  /** Gửi tối đa 3 sách đầu của thư viện (thao tác "đồng bộ nhanh"). */
  syncAll: () => Promise<void>;
}

export interface UseKindleOptions {
  settings: AppSettings;
  books: BookMetadata[];
  notify: Notify;
}

export function useKindle({ settings, books, notify }: UseKindleOptions): KindleApi {
  const [kindleConnected, setKindleConnected] = useState<boolean | null>(null);
  const [checkingConnection, setCheckingConnection] = useState(false);
  const [syncingAll, setSyncingAll] = useState(false);

  const check = useCallback(async () => {
    setCheckingConnection(true);
    try {
      await testKindleConnection({
        ip: settings.kindle_ip,
        port: settings.kindle_port,
        user: settings.kindle_user,
        password: settings.kindle_password,
      });
      setKindleConnected(true);
    } catch {
      setKindleConnected(false);
    } finally {
      setCheckingConnection(false);
    }
  }, [settings.kindle_ip, settings.kindle_port, settings.kindle_user, settings.kindle_password]);

  // Dò lại mỗi khi cấu hình kết nối đổi.
  useEffect(() => {
    if (settings.kindle_ip) {
      check();
    }
  }, [settings.kindle_ip, settings.kindle_port, settings.kindle_user, settings.kindle_password, check]);

  const testConnection = useCallback(
    (ip: string, port: number, user: string, password: string) =>
      testKindleConnection({ ip, port, user, password }),
    [],
  );

  const sendBook = useCallback(
    async (localPath: string) => {
      const res = await sendBookToKindle({
        ip: settings.kindle_ip,
        port: settings.kindle_port,
        user: settings.kindle_user,
        password: settings.kindle_password,
        remoteDir: settings.remote_books_dir,
        localPath,
      });
      if (!res.success) {
        throw new Error(res.message);
      }
      setKindleConnected(true);
    },
    [settings.kindle_ip, settings.kindle_port, settings.kindle_user, settings.kindle_password, settings.remote_books_dir],
  );

  const sendMarkdown = useCallback(
    async ({ title, author, content, asEpub }: SendMarkdownArgs) => {
      const res = await sendMarkdownToKindle({
        ip: settings.kindle_ip,
        port: settings.kindle_port,
        user: settings.kindle_user,
        password: settings.kindle_password,
        remoteDir: settings.remote_books_dir,
        title,
        author,
        content,
        asEpub,
      });
      if (!res.success) {
        notify(`Lỗi đồng bộ: ${res.message}`, 'error');
        throw new Error(res.message);
      }
      setKindleConnected(true);
    },
    [settings.kindle_ip, settings.kindle_port, settings.kindle_user, settings.kindle_password, settings.remote_books_dir, notify],
  );

  const syncAll = useCallback(async () => {
    if (books.length === 0) {
      notify('Thư viện máy tính chưa có tài liệu nào để đồng bộ', 'error');
      return;
    }
    setSyncingAll(true);
    try {
      notify('Đang đồng bộ tài liệu giữa Máy tính và Máy đọc sách...', 'success');
      for (const book of books.slice(0, 3)) {
        await sendBook(book.path);
      }
      notify('Đã đồng bộ thành công các tài liệu sang KOReader!', 'success');
    } catch (e: any) {
      notify(`Lỗi đồng bộ: ${String(e)}`, 'error');
    } finally {
      setSyncingAll(false);
    }
  }, [books, notify, sendBook]);

  return { kindleConnected, checkingConnection, syncingAll, check, testConnection, sendBook, sendMarkdown, syncAll };
}
