/**
 * Biên giới duy nhất giữa UI và Rust.
 *
 * Luật L1 (docs/architecture/LEARNING-MAP.md): ngoài file này, không chỗ nào
 * được gọi `invoke`. Lý do:
 *  - Tauri nhận tham số theo **tên khoá JSON**, không theo vị trí. Gõ sai tên
 *    (`outputFile` thay vì `savePath`) thì `tsc` không bắt được, chỉ chạy mới
 *    thấy — đây đúng là bug B1 trong audit.
 *  - Gom một chỗ thì đọc 1 file là biết app gọi Rust những gì, tham số nào.
 *
 * Quy ước camelCase ở đây ↔ snake_case bên Rust do Tauri tự chuyển.
 */

import { invoke } from '@tauri-apps/api/core';
import type {
  AppSettings,
  BookMetadata,
  FormatInfo,
  KualInstallResult,
  KualPackageInfo,
  OmarchyTheme,
  ReaderChapter,
  ReaderSession,
  TransferResult,
} from '../types';

/** Địa chỉ + thông tin đăng nhập SSH tới KOReader trên Kindle. */
export interface KindleLink {
  ip: string;
  port: number;
  /** Mặc định `root` (KOReader không đặt user khác). */
  user?: string;
  /** Để trống nếu KOReader không đặt mật khẩu. */
  password?: string;
}

export interface SendBookInput extends KindleLink {
  remoteDir: string;
  localPath: string;
}

export interface SendMarkdownInput extends KindleLink {
  remoteDir: string;
  title: string;
  author: string;
  content: string;
  asEpub: boolean;
}

export interface ExportEpubInput {
  title: string;
  author: string;
  markdownContent: string;
  savePath: string;
}

export interface InstallKualInput extends KindleLink {
  zipPath: string;
  preserveDb: boolean;
}

// --- Bảng định dạng (nguồn duy nhất) ---

/**
 * Danh sách đuôi file app hiểu. Frontend KHÔNG tự khai báo lại: chips lọc,
 * filter hộp thoại và nhãn "sửa được" đều đọc từ đây, nên thêm định dạng chỉ
 * cần sửa `src-tauri/src/features/reader/formats.rs`.
 */
export const listFormats = () => invoke<FormatInfo[]>('list_formats');

/** Đuôi file mở được trong editor (md/markdown/txt). */
export const editableExtensions = (formats: FormatInfo[]) =>
  formats.filter((f) => f.can_edit).map((f) => f.ext);

/** Đuôi file quét vào thư viện. */
export const libraryExtensions = (formats: FormatInfo[]) =>
  formats.filter((f) => f.in_library).map((f) => f.ext);

// --- Theme & font ---

export const loadOmarchyTheme = () => invoke<OmarchyTheme>('load_omarchy_theme');

export const getSystemFonts = () => invoke<string[]>('get_system_fonts');

// --- Settings ---

export const loadSettings = () => invoke<AppSettings>('load_settings');

export const saveSettings = (settings: AppSettings) =>
  invoke<string>('save_settings', { settings });

// --- Đồng bộ Kindle ---

export const testKindleConnection = (target: KindleLink) =>
  invoke<string>('test_kindle_connection', {
    ip: target.ip,
    port: target.port,
    user: target.user || 'root',
    password: target.password || '',
  });

export const sendBookToKindle = (input: SendBookInput) =>
  invoke<TransferResult>('send_book_to_kindle', {
    ip: input.ip,
    port: input.port,
    user: input.user || 'root',
    password: input.password || '',
    remoteDir: input.remoteDir,
    localPath: input.localPath,
  });

export const sendMarkdownToKindle = (input: SendMarkdownInput) =>
  invoke<TransferResult>('send_markdown_to_kindle', {
    ip: input.ip,
    port: input.port,
    user: input.user || 'root',
    password: input.password || '',
    remoteDir: input.remoteDir,
    title: input.title,
    author: input.author,
    content: input.content,
    asEpub: input.asEpub,
  });

export const installKualExtension = (input: InstallKualInput) =>
  invoke<KualInstallResult>('install_kual_extension', {
    ip: input.ip,
    port: input.port,
    user: input.user || 'root',
    password: input.password || '',
    zipPath: input.zipPath,
    preserveDb: input.preserveDb,
  });

// --- Tài liệu trên đĩa ---

export const readTextFile = (path: string) => invoke<string>('read_text_file', { path });

export const saveMarkdownFile = (path: string, content: string) =>
  invoke<string>('save_markdown_file', { path, content });

export const exportMarkdownToEpub = (input: ExportEpubInput) =>
  invoke<string>('export_markdown_to_epub', {
    title: input.title,
    author: input.author,
    markdownContent: input.markdownContent,
    savePath: input.savePath,
  });

// --- Thư viện ---

export const scanLibrary = (customDir: string | null = null) =>
  invoke<BookMetadata[]>('scan_library', { customDir });

export const importFileToLibrary = (sourcePath: string) =>
  invoke<string>('import_file_to_library', { sourcePath });

// --- Reader ---

export const openBookReader = (path: string) => invoke<ReaderSession>('open_book_reader', { path });

export const getBookChapter = (path: string, chapterIndex: number) =>
  invoke<ReaderChapter>('get_book_chapter', { path, chapterIndex });

// --- KUAL ---

export const inspectKualZip = (zipPath: string) =>
  invoke<KualPackageInfo>('inspect_kual_zip', { zipPath });
