# Audit codebase — Kareader / Omawrite Reader

Ngày: 2026-11-26 · Phạm vi: toàn bộ repo tại commit `f897ca4` (main, working tree sạch)
Quy mô: **6.851 dòng** — frontend TS/TSX ≈ 4.900 dòng (30 file), Rust 1.952 dòng (1 file), CSS 60 dòng.

## 0. Phương pháp & số đo thực tế

| Đo | Cách đo | Kết quả |
|---|---|---|
| Type-check | `npx tsc -b --force` | PASS, 0 lỗi (`strict: true`, `noUnusedLocals`) |
| Bundle JS | `dist/assets/index-*.js` build production hiện tại | **818,4 KB raw / 263,3 KB gzip** — vượt ngân sách 250 KB |
| Bundle CSS | `dist/assets/index-*.css` | 34 KB raw / 6,8 KB gzip |
| `scan_library` | `cargo test --lib test_bench_scan_library -- --nocapture` (profile dev) | **67,5 ms cho 11 sách**; cover CBZ **662.919 byte base64** trong 1 phần tử JSON |
| `open_book_reader` + trang 1 PDF | subprocess timing | **5,09 s** (PDF 440 KB, 16 trang) |
| `pdftoppm -png -r 150` 1 trang | subprocess timing | 3,349 s → PNG 262.784 B → base64 350.380 B |
| `pdftoppm -jpeg -r 96` 1 trang | subprocess timing | 0,468 s → JPEG 105.635 B (−86 % thời gian, −70 % payload) |
| `pdfinfo` | subprocess timing | 0,029 s |
| Quyền file config | `stat ~/.config/kareader/config.json` | `0644` (world-readable), chứa `kindle_password` plaintext |
| Hardcoded color | `grep -oE "#[0-9a-f]{6}"` trên `src/` | **520 lần / 12 giá trị**; `var(--…)` trong TSX: **0 lần** |
| Dead code | import graph thủ công | **≈ 1.319 / 4.900 dòng frontend (27 %) không được import ở đâu** |

---

## 1. Kết luận

| Hạng mục | Điểm | Nhận xét 1 dòng |
|---|---|---|
| Tổ chức code | 3/10 | Có 2 kiến trúc song song: một "industrial-grade microkernel" **chết hoàn toàn**, và một tầng UI thực tế là god-component + hardcode. |
| Clean code | 3/10 | Vi phạm nặng Single Screen, magic value, duplication, dead code, hidden side effect. Type-safety tốt nhưng không bù được. |
| Hiệu năng | 3/10 | 11/16 command Rust chặn main thread; PDF 5 s/lần mở; base64 nhị phân qua JSON; rescan toàn thư viện sau mỗi lần lưu. |
| Bảo mật | 2/10 | XSS từ EPUB/Markdown + `csp: null` + fs scope `**` + command nhận path/host từ JS → leo thang thành đọc/ghi file tuỳ ý. |
| Test | 1/10 | 0 test frontend; 10 test Rust phụ thuộc đường dẫn tuyệt đối của máy dev, 1 test gọi mạng thật, 1 "bench" không assert. |
| **Tổng** | **2,5/10** | Prototype chạy được, đã qua giai đoạn "industrial-grade" về mặt *đặt tên* nhưng chưa về mặt *cấu trúc*. |

**Câu chốt:** repo này **không clean**. Vấn đề không phải là thiếu kiến trúc — mà là **đã xây kiến trúc rồi không dùng**, trong khi code thật nằm ở các file khổng lồ với style hardcode.

---

## 2. Tổ chức code — Frontend

### 2.1 Kiến trúc "microkernel" là dead code 100 %

`src/core/**` (885 dòng) không được import ở bất kỳ đâu trong app:

```
grep -rn "core/kernel\|core/contracts" src --include=*.tsx --include=*.ts | grep -v "^src/core"
→ (rỗng)
```

| File | Dòng | Trạng thái |
|---|---|---|
| `src/core/kernel/Kernel.ts` (`AppKernel`) | 102 | Không ai `new AppKernel(...)` |
| `src/core/contracts/*` (editor, reader, sync, theme) | 166 | Chỉ `core/` tự import lẫn nhau |
| `src/core/drivers/ReaderDriverRegistry.ts` | 212 | Không dùng; `App.tsx:524` gọi `invoke('open_book_reader')` trực tiếp |
| `src/core/adapters/SyncAdapterRegistry.ts` | 152 | Không dùng; `App.tsx:443,468` gọi `invoke` trực tiếp |
| `src/core/plugins/{Stats,AutoSave,Shortcut}*` | 123 | Không dùng; logic nằm inline trong `CodeMirrorEditor` và `App` |
| `src/core/theme/ThemeManager.ts` | 71 | Không dùng; `App.tsx:99-112` tự viết lại y hệt |
| `src/core/kernel/DisposableStore.ts` | 59 | Không dùng |
| `src/components/Header.tsx` | 178 | Không import ở đâu (đã bị `CornerHUD` thay) |
| `src/components/FontPicker.tsx` | 103 | Không import ở đâu (đã bị popover trong `CornerHUD` thay) |
| `src/utils/vietnameseEngine.ts` | 153 | Không import ở đâu (`processTelexKey` 0 reference) |

Hệ quả không chỉ là rác: **logic bị nhân đôi và lệch nhau**.

| Logic | Bản "kiến trúc" (chết) | Bản đang chạy |
|---|---|---|
| Apply theme | `ThemeManager.loadSystemTheme()` `ThemeManager.ts:43` | `App.tsx:99-112` |
| Test kết nối Kindle | `KOReaderSftpAdapter.testConnection()` `SyncAdapterRegistry.ts:24` | `App.tsx:115-130` |
| Gửi markdown | `KOReaderSftpAdapter.pushMarkdown()` `SyncAdapterRegistry.ts:49` | `App.tsx:438-464` |
| Gửi file | `KOReaderSftpAdapter.pushFile()` `SyncAdapterRegistry.ts:38` | `App.tsx:467-480` |
| Mở sách | `ReaderDriverRegistry.openBook()` `ReaderDriverRegistry.ts:185` | `App.tsx:521-530` |
| Thống kê từ/ký tự | `StatsCalculatorPlugin.calculate()` `StatsCalculatorPlugin.ts:33` | `CodeMirrorEditor.tsx:51-60` |
| Ctrl+S | `ShortcutRegistryPlugin` `ShortcutRegistryPlugin.ts:16` | `keymaps.ts:12-20` **và** `CornerHUD` **và** `CodeMirrorEditor.handleSave:63` |

Bản chết còn *tệ hơn* bản đang chạy ở vài chỗ (ví dụ `ReaderDriverRegistry` có 5 class copy-paste y hệt nhau, chỉ khác `id` và mảng extension: dòng 9-152).

### 2.2 God components

| File | Dòng | Vấn đề |
|---|---|---|
| `src/App.tsx` | **732** (component `App` từ 33→733 ≈ 570 dòng) | 22 `useState` + 9 `useEffect` + toàn bộ business logic của app: theme, font, settings, SSH connect, library, drag-drop, save, rename, sync, KUAL, export. Không có hook/domain layer nào. |
| `src/components/ReaderView.tsx` | **673** | 12 `useState`, 6 `useEffect` chỉ để đọc/ghi `localStorage`, 4 theme × 7 class map, popover 115 dòng JSX, 62 dòng CSS inline trong `<style>{'…'}</style>` (`:608-670`, dùng `\` nối dòng để né template string). |
| `src/components/CornerHUD.tsx` | **626** | 4 popover lớn (mỗi cái 60-125 dòng JSX) trong 1 component, ternary className lồng 3 cấp lặp lại ~12 lần. |
| `src/components/KualInstallModal.tsx` | 317 | 3 màn hình (success/error/preview) là 3 nhánh ternary lồng nhau trong 1 return. |

Không có file nào ≤ 50 dòng cho phần logic phức tạp. `LibraryView` (304) là file **tổ chức tốt nhất**: `BookCard` tách riêng + `React.memo` + `useDeferredValue` + `useMemo` (`LibraryView.tsx:31,172,175`) — đây là mẫu nên nhân rộng.

### 2.3 Hệ theme bị vô hiệu

`App.tsx:103-108` set `--bg`, `--fg`, `--accent` … lên `:root`, `index.css:4-10` khai báo biến. Nhưng **TSX dùng 0 lần `var(--…)`** và hardcode **520** hex color (`#509475` × 60 chỉ riêng `CornerHUD`).

→ Đổi theme Omarchy **chỉ đổi màu `body`**, còn toàn bộ panel/nút/border giữ nguyên màu cũ. Thiết kế "Zero-Reflow theme switch" (`contracts/theme.ts:3`) không hoạt động trên thực tế.

### 2.4 Thiếu dependency → class CSS chết

- `prose`, `prose-invert`, `prose-sepia` (`ReaderView.tsx:223,232,241,250`) cần `@tailwindcss/typography` — **không có** trong `package.json`, không có `@plugin` trong `src/index.css`.
- `animate-in`, `fade-in`, `zoom-in-95`, `slide-in-from-bottom` (`CornerHUD.tsx:170,328,461,550`, `App.tsx:701,716`) cần `tailwindcss-animate` — **không có**.
- `index.html:7-9` tải Google Fonts (IBM Plex Mono + Inter) qua mạng ở app desktop offline; `Inter` không dùng ở đâu; `font-mono` của Tailwind không map tới 2 font đó. Không có CSP thì request này vẫn chạy, nhưng offline sẽ FOUT/fallback.

---

## 3. Tổ chức code — Backend

`src-tauri/src/lib.rs` là **god-file 1.952 dòng, 0 module**. 16 `#[tauri::command]` + 18 helper + 10 test trong crate root.

| Nhóm | Dòng |
|---|---|
| DTO / Default impls | 16-152 |
| Config / theme / font | 154-370 |
| SSH / Kindle transfer | 372-581 |
| KUAL package | 583-881 |
| Library filesystem | 883-1010 |
| EPUB export / read | 1012-1205 |
| PDF / CBZ helpers | 1207-1382 |
| Reader commands | 1384-1695 |
| Bootstrap + tests | 1697-1952 |

Hàm > 50 dòng (ngưỡng Single Screen):

| Hàm | Dòng | Dài |
|---|---|---|
| `open_book_reader` | 1385-1601 | **217** |
| `install_kual_extension_blocking` | 702-865 | **164** |
| `export_markdown_to_epub` | 1013-1153 | **141** |
| `inspect_kual_zip_blocking` | 599-693 | 95 |
| `get_book_chapter` | 1604-1695 | 92 |
| `scan_library` | 921-1010 | 90 |
| `send_book_to_kindle_blocking` | 430-515 | 86 |
| `load_settings` | 267-338 | 72 |

Nesting sâu: `load_settings` **8 cấp** `if let` (276→285), `scan_library` 6 cấp (934→961), `load_omarchy_theme` 6 cấp.

Template inline trong code: **85 dòng CSS+XHTML** trong `format!` (`1057-1141`), **54 dòng shell script** trong `format!` rồi `sh -c` (`778-831`), HTML `<img>` ~250 ký tự lặp **3 lần** (`1375-1381`, `1529-1532`, `1665-1668`).

Copy-paste 3×/5×: connect+handshake+auth (378-395, 448-466, 724-741), SFTP upload loop (484-507, 757-773), `spawn_blocking` wrapper (407,526,576,697,876), danh sách ảnh CBZ (1320-1328, 1492-1500, 1635-1643), MIME detect (1334,1519,1655), render markdown (1042-1055, 1465-1475).

Dependency chết: `walkdir = "2.5"` (`Cargo.toml:26`) — 0 reference; `tauri-plugin-fs` + 3 permission `"**"` — frontend không import; `tauri = features=["protocol-asset"]` + `assetProtocol.scope: ["**"]` — không dùng `convertFileSrc`.

---

## 4. Hiệu năng

### P0 — 11/16 command chạy trên main thread

Tauri 2: command **không** `async` chạy trên main thread. Chỉ 5 command mạng là `async` + `spawn_blocking` đúng (`lib.rs:400,517,564,695,867`). 11 command sync còn lại — gồm toàn bộ IO/subprocess nặng:

`get_system_fonts:207`, `load_omarchy_theme:236`, `load_settings:266`, `save_settings:340`, `read_text_file:883`, `save_markdown_file:892`, `import_file_to_library:902`, `scan_library:920`, `export_markdown_to_epub:1012`, `open_book_reader:1384`, `get_book_chapter:1603`.

→ Mở 1 PDF: **UI đứng 5,09 s**, spinner React cũng không quay (main thread bị chiếm). Lật 1 trang PDF: 3,35 s + 29 ms.

### P0 — Rescan toàn thư viện sau mỗi lần Ctrl+S

`App.tsx:333` gọi `refreshLibrary()` trong `handleSaveCurrentDoc`; `refreshLibrary` → `invoke('scan_library')` (`App.tsx:136`). Mỗi lần lưu 1 file `.md` kéo theo: đọc lại metadata **mọi** sách, parse **mọi** EPUB, base64 lại **mọi** cover, `pdfinfo`+`pdftoppm` cho **mọi** PDF. Đo 67,5 ms / 11 sách / 1 CBZ; 100 sách CBZ ⇒ ~66 MB JSON về React state.

Thêm: `id: format!("{}:{}", filename, file_size)` (`lib.rs:994`) — id đổi khi file đổi dung lượng ⇒ sau mỗi lần lưu, key React đổi, `BookCard` remount.

### P1 — base64 nhị phân qua JSON (9 chỗ)

`BASE64.encode` tại `lib.rs:962,1172,1271,1298,1313,1341,1372,1528,1664`. Mỗi ảnh: +33 % size, encode CPU, JSON escape, decode trong webview, rồi `dangerouslySetInnerHTML` thay toàn bộ nội dung (`ReaderView.tsx:573`). Không downscale: trang CBZ full-size, EPUB cover full-size. Tauri khuyến nghị `tauri::ipc::Response` hoặc custom protocol cho binary.

### P1 — PDF render lại từ đầu mỗi trang

`get_book_chapter` → `get_pdf_info` (`pdfinfo`, 29 ms) + `render_pdf_page_to_html` (`pdftoppm -png -r 150`) mỗi lần lật trang, **không cache trang**. Chỉ cover PDF/CBZ có cache (`get_file_cache_key` 1249, dùng ở 1266/1297). EPUB cover **không cache** dù đã có sẵn hàm key.

Tên file tạm `/tmp/oma_pdf_pg_{pid}_{page}` (`1348`) cố định ⇒ 2 invoke đồng thời ghi đè nhau.

### P1 — Re-parse từ đầu mỗi thao tác

- EPUB: `EpubDoc::new` lại toàn bộ ở `1396` (open) và **`1612` (mỗi lần chuyển chương)**.
- CBZ: mở zip + build + sort danh sách ảnh lại mỗi lần lật trang (`1490-1500`, `1633-1643`).
- MD/TXT: **mọi** TOC item có `chapter_index: 0` (`1440-1456`) ⇒ click heading nào cũng gọi `get_book_chapter(…, 0)` → nhánh `else` → `open_book_reader` lại → đọc + parse lại toàn file (`1689`).
- MD trả cả `chapter_html` và `raw_text` (`1474-1487`) ⇒ nội dung nằm 2 lần trong payload.

### P1 — `inline_epub_resources` O(k·n) và… sai regex

`lib.rs:1181-1185`: với mỗi ảnh, `result.replace()` trên **toàn bộ** HTML 2 lần (double + single quote), cộng `format!` cho từng pattern.

Nghiêm trọng hơn: regex `r#"(?i)<imgs+[^>]*src=…"#` (`lib.rs:1156`) — `s+` là literal `s`, không phải `\s+`. Kiểm chứng:

```
'<img src="a.png">'           -> false
'<img alt="x" src="a.png" />' -> false
'<IMG SRC="a.png">'           -> false
'<imgs src="a.png">'          -> true   ← chỉ match chuỗi sai
```

⇒ **Ảnh trong EPUB không bao giờ được inline**, `src` tương đối vỡ trong webview. Toàn bộ code base64 cho EPUB là công vô ích, và không test nào phát hiện vì EPUB mẫu không có ảnh.

### P1 — `load_settings()` là getter có side effect, gọi trong 4 command

`lib.rs:267-338` mỗi lần gọi: `create_dir_all` ×2, `read_dir` + `count()`, **có thể copy toàn bộ `~/Books` sang data dir** (282-290), đọc config, rồi **ghi 2 file JSON** (`335` → `save_settings` 363/367).

Gọi từ `544` (send markdown), `904` (import), `922` (scan), `1019` (export), `1703` (`setup`, chạy trước khi cửa sổ hiện). Một lệnh "gửi sách" ghi settings 2 lần (544 + 1019).

### P2 — Frontend

- `App.tsx:265-269`: `useEffect` gọi `checkConnection()` (SSH thật) ngay khi mount và mỗi lần 4 field settings đổi — network call lúc khởi động.
- `ReaderView.tsx:152-162` `handleScroll` → `setScrollProgress` mỗi scroll event, trên component 673 dòng; không throttle/rAF, không `passive`.
- 6 `useEffect` riêng ghi `localStorage` (`ReaderView.tsx:103-117`) kể cả khi giá trị không đổi.
- `App.tsx:91-96` `setTimeout` trong `notify` không cleanup.
- `updateStats` (`CodeMirrorEditor.tsx:51-60`): `text.split(/\s+/)` tạo mảng toàn bộ từ mỗi 500 ms trên file lớn.
- Không code-splitting: 1 chunk **818 KB** — CodeMirror + lucide tải hết kể cả khi chỉ mở thư viện.
- `ReaderView.tsx:43-50`: đọc + `JSON.parse` localStorage ngay trong render body.

---

## 5. Bug thật (không chỉ là style)

| # | Bug | Vị trí | Chứng cứ |
|---|---|---|---|
| B1 | **Export EPUB ghi sai chỗ**: JS gửi `outputFile`, Rust chờ `save_path` ⇒ `None` ⇒ ghi vào `~/…/kareader/books/<title>.epub` và vẫn báo "Đã xuất file thành công ra: <path người dùng chọn>" | `App.tsx:593` vs `lib.rs:1017,1026` | Tauri map camelCase→snake_case: `outputFile` → `output_file` ≠ `save_path`; field lạ bị serde bỏ qua, `Option` = `None` |
| B2 | Ảnh EPUB không hiển thị (regex sai) | `lib.rs:1156` | xem 4.P1 |
| B3 | TXT CRLF không tách đoạn: `split("\n\n")` không match `\r\n\r\n` ⇒ cả file thành 1 `<p>` | `lib.rs:1578` | file Windows |
| B4 | Payload MD/TXT chứa nội dung **2 lần** (`chapter_html` + `raw_text`), và `raw_text!` ở UI là non-null assertion trên field optional | `lib.rs:1474-1487,1583-1598`; `ReaderView.tsx:456` | 1 file 5 MB ⇒ IPC 10 MB; guard `session.raw_text &&` hiện đang che lỗi |
| B5 | Config JSON hỏng ⇒ `unwrap_or_default()` ⇒ ghi đè config bằng default, mất IP/user/password/font, không cảnh báo | `lib.rs:319` + `335` | |
| B6 | CBZ cover cache ghi `.jpg` + trả `image/jpeg` cả khi ảnh là PNG/WebP | `lib.rs:1267,1272` | |
| B7 | Chapter index vượt biên âm thầm về 0 thay vì báo lỗi | `lib.rs:1614-1618,1645-1649` | |

---

## 6. Bảo mật (liên quan trực tiếp tới kiến trúc)

| Mức | Vấn đề | Vị trí |
|---|---|---|
| Critical | EPUB/Markdown HTML trả nguyên bản (không sanitize) + `dangerouslySetInnerHTML` + `csp: null` + `withGlobalTauri: true` + fs scope `**` ⇒ script trong sách đọc/ghi file tuỳ ý | `lib.rs:1417,1621,1470`; `ReaderView.tsx:573`; `tauri.conf.json:13,26`; `default.json:10-21` |
| Critical | `send_book_to_kindle(ip, port, user, password, remote_dir, local_path)` nhận **tất cả** từ JS ⇒ upload file bất kỳ (vd `~/.ssh/id_ed25519`) tới host bất kỳ | `lib.rs:517-525` |
| High | SSH password plaintext trong `config.json` + `settings.json`, mode **0644**, và trả về frontend qua IPC | `lib.rs:46,359-367,267` |
| High | Không verify host key: `sess.handshake()` trần | `lib.rs:391,462,737` |
| Medium | Zip bomb: `read_to_end`/`read_to_string` không cap `entry.size()` | `lib.rs:633,1332,1518,1654` |
| Medium | Ghi file ngượng không atomic (`fs::write`) cho config và tài liệu người dùng | `lib.rs:363,898` |
| Medium | Option injection: `pdftoppm`/`pdfinfo` nhận path trực tiếp, file tên `-scale-to` sẽ thành option | `lib.rs:1212,1277,1349` |
| OK | Shell injection ở `install_kual_extension`: `folder_name` được lọc `[A-Za-z0-9_-]` **2 lần** trước khi nội suy | `lib.rs:664-672,717-719` |

---

## 7. Những gì đã tốt (giữ lại)

- `tsc` strict + `noUnusedLocals` PASS; type contract `src/types/index.ts` rõ ràng, khớp Rust DTO.
- 5 command mạng dùng `spawn_blocking` đúng; SFTP upload đọc 16 KB/chunk có xử lý `written == 0` (`lib.rs:485-505`).
- `LibraryView`: `React.memo` + `useDeferredValue` + `useMemo` + `contain: content` + `loading="lazy"` (`:31,172,175,36,45`) — đúng bài.
- `CodeMirrorEditor`: `Compartment` để reconfigure font/keymap không reset state (`:43-44,199-221`), init 1 lần với `[]` deps.
- `lineDecorations.ts`: `ViewPlugin` + `visibleRanges` ⇒ không phụ thuộc kích thước doc.
- `DisposableStore` là pattern tốt (nếu được dùng).
- `Cargo.toml`: `zip` với `default-features = false` — không kéo bzip2/zstd.
- Không có `unwrap()` trên đường người dùng chạm tới trong Rust (chỉ 1 ở `lib.rs:1156` và `.expect` khởi động 1727).

---

## 8. Kế hoạch sửa, theo thứ tự

**Đợt 1 — chặn leo thang + hết treo UI (≈2 ngày)**
1. Sanitize HTML trả về (`ammonia`), bật CSP thật, bỏ `withGlobalTauri`, bỏ `tauri-plugin-fs` + asset scope `**`, allowlist path trong mọi command (`ensure_inside(base, p)`).
2. `send_book_to_kindle`/`install_kual_extension`: chỉ nhận `path`/`id`; host + credential đọc từ `State` phía Rust.
3. Đổi 11 command sync → `async` + `spawn_blocking`.
4. Bỏ `refreshLibrary()` khỏi `handleSaveCurrentDoc` (`App.tsx:333`).
5. Sửa `App.tsx:593` `outputFile` → `savePath`.

**Đợt 2 — kiến trúc (≈3 ngày)**
6. **Xoá** `src/core/**`, `Header.tsx`, `FontPicker.tsx`, `vietnameseEngine.ts` (−27 % frontend) **hoặc** chuyển hẳn `App.tsx` sang dùng chúng. Không được để cả hai.
7. Tách `App.tsx` thành hook: `useSettings`, `useLibrary`, `useKindleSync`, `useDocument` + `AppShell`.
8. Tách `ReaderView` thành `ReaderHeader`, `TocDrawer`, `ReaderStylePopover`, `useReaderPrefs`, `ReaderCss`.
9. Map hardcoded hex → CSS var (`--accent`, `--bg`…) hoặc tailwind theme tokens; thêm `@tailwindcss/typography`/`tailwindcss-animate` **hoặc** xoá class chết.

**Đợt 3 — backend (≈3 ngày)**
10. Tách `lib.rs` thành `settings.rs`, `library.rs`, `reader/{epub,pdf,cbz,md}.rs`, `kindle/{ssh,sftp}.rs`, `kual.rs`, `error.rs`, `templates/`; mục tiêu `lib.rs` < 80 dòng.
11. `enum AppError` + `Serialize` thay `Result<_, String>`; bỏ `unwrap_or_default` ở `319`; ghi config atomic.
12. PDF: JPEG 110 dpi + cache trang theo `(path, mtime, page)`; cache `total_pages`; `tempfile` thay `/tmp`.
13. `scan_library`: cache index theo `(path, mtime, size)`, `sort_by_cached_key`, cover lazy + resize 240 px, trả `has_cover` thay base64.
14. Session cache server-side (`tauri::State<Mutex<…>>`) để không re-parse EPUB/CBZ mỗi chương.

**Đợt 4 — hạ tầng chất lượng**
15. Thêm ESLint + Prettier + `vitest` (0 test frontend hiện tại), `cargo clippy -D warnings` trong CI.
16. Sửa test Rust: fixture trong `tests/fixtures/`, bỏ đường dẫn `/home/ka/...`, đánh `#[ignore]` test gọi mạng.
17. Lazy-load CodeMirror (`React.lazy`) để cắt bundle khỏi đường mở thư viện.
