/** Một dòng của bảng định dạng do Rust trả về (`list_formats`). */
export interface FormatInfo {
  ext: string;
  /** "flow" (cuộn dọc) | "paged" (từng trang) | "unsupported" (chưa đọc được). */
  viewer: 'flow' | 'paged' | 'unsupported';
  can_edit: boolean;
  in_library: boolean;
}

/** Một từ trong lớp chữ PDF, toạ độ tỉ lệ 0..1 của trang. */
export interface TextWord {
  x: number;
  y: number;
  w: number;
  h: number;
  text: string;
}

/** Kết quả `open_document`: mở tệp theo đường dẫn, không chép vào thư viện. */
export interface OpenTarget {
  path: string;
  filename: string;
  format: string;
  viewer: 'flow' | 'paged' | 'unsupported';
  can_edit: boolean;
  in_library: boolean;
  size_bytes: number;
  content?: string | null;
}

export interface BookMetadata {
  id: string;
  path: string;
  filename: string;
  title: string;
  author: string;
  description: string;
  format: string;
  size_bytes: number;
  cover_data_url?: string | null;
}

export interface AppSettings {
  kindle_ip: string;
  kindle_port: number;
  kindle_user: string;
  kindle_password?: string;
  remote_books_dir: string;
  local_library_dir: string;
  editor_font?: string;
}

export interface OmarchyTheme {
  background: string;
  foreground: string;
  accent: string;
  muted: string;
  dark_background: string;
  lighter_background: string;
  mode: string;
}

export interface TransferResult {
  success: boolean;
  filename: string;
  bytes_sent: number;
  message: string;
}

export interface ReaderTocItem {
  title: string;
  chapter_index: number;
  /** `id` của heading trong `chapter_html` (chỉ định dạng cuộn dọc mới có). */
  anchor?: string | null;
}

export interface ReaderSession {
  path: string;
  filename: string;
  title: string;
  author: string;
  format: string;
  total_chapters: number;
  current_chapter: number;
  toc: ReaderTocItem[];
  /** HTML cho định dạng cuộn dọc (md/txt/epub). Rỗng với định dạng paged. */
  chapter_html: string;
  /** URL ảnh cho định dạng paged (cbz/pdf), ví dụ `book://localhost/cbz/0`. */
  page_src?: string | null;
  raw_text?: string | null;
}

export interface ReaderChapter {
  chapter_index: number;
  title: string;
  /** Rỗng với định dạng paged — dùng `page_src`. */
  html: string;
  /** URL ảnh của trang (paged), do Rust quyết định cách đếm. */
  page_src?: string | null;
}

export interface EditorDocument {
  path?: string | null;
  filename: string;
  content: string;
  author?: string;
  isDirty?: boolean;
}

export interface KualPackageInfo {
  name: string;
  version: string;
  author: string;
  id: string;
  folder_name: string;
  file_count: number;
  total_size_bytes: number;
  has_binary: boolean;
  has_database: boolean;
  zip_path: string;
  description?: string | null;
}

export interface KualInstallResult {
  success: boolean;
  message: string;
  target_dir: string;
  preserved_db: boolean;
  files_extracted: number;
  duration_ms: number;
}
