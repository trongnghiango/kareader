# Smoke test tay — Kareader

> Chạy **sau mỗi nhát cắt chạm frontend / IPC**, trước khi commit.
> Lý do tồn tại: 5.000 dòng TS/TSX hiện **không có test tự động**. `tsc -b` bắt được sai kiểu, nhưng **không** bắt được sai tên tham số IPC (đã có tiền lệ: bug B1, export EPUB ghi sai thư mục mà vẫn báo thành công), không bắt được màn hình trắng, không bắt được luồng state.
>
> Chạy hết: ~3 phút. Nếu bỏ qua, mọi thay đổi FE tiếp theo là sửa mù.

## Gate tự động trước khi tin bất cứ điều gì

```bash
pnpm verify          # ~10 s: L1-L4, Cargo feature, hợp đồng IPC, tsc, vite build, cargo test, clippy
pnpm verify:full     # thêm release build (~1-2 phút) - bắt được lỗi nhúng frontend
```

`scripts/verify.sh` là **một định nghĩa duy nhất** của "đạt"; `.github/workflows/ci.yml`
gọi đúng script đó nên CI và máy không lệch lệnh. Gate này được kiểm ngược cả hai
chiều (cố tình vi phạm L1 -> đỏ; cố tình gỡ feature `custom-protocol` -> đỏ).

## Chuẩn bị

```bash
cd /home/ka/Repos/github.com/trongnghiango/omawrite-reader
pnpm build                                   # frontend vào dist/
cargo build --release --features custom-protocol --manifest-path src-tauri/Cargo.toml
./src-tauri/target/release/kareader
```

> **`--features custom-protocol` là bắt buộc.** Thiếu nó, `cargo build --release`
> tạo binary **không nhúng frontend**: app tải `devUrl` (`localhost:1420`) và cửa
> sổ chỉ hiện `Could not connect to localhost: Connection refused`. Đây là lỗi có
> thật đã xảy ra (sửa 2026-11-29); `pnpm tauri:build` cũng truyền feature này.

> **"Process còn sống" KHÔNG phải là kiểm tra UI.** Webview hiện trang lỗi vẫn
> giữ process sống bình thường. Muốn biết UI có hiện không thì phải chụp màn hình:
> `grim -g "$(hyprctl clients -j | jq -r '.[] | select(.class=="kareader") | "\(.at[0]),\(.at[1]) \(.size[0])x\(.size[1])"')" ui.png`
> rồi mở ảnh xem. Đã có lần tôi báo "app chạy OK" chỉ vì process sống, trong khi
> cửa sổ là trang lỗi trắng.

Reset trạng thái sạch (tuỳ chọn, khi cần kiểm tra đường cold-start):

```bash
rm -f  ~/.local/share/kareader/books/.smoke.md
rm -rf ~/.cache/kareader/thumbs            # xoá cache cover + trang PDF
```

## Bảng kiểm

| # | Thao tác | Kỳ vọng | Bắt được regression gì |
|---|---|---|---|
| 1 | Mở app | Cửa sổ hiện, **editor hiện trong < 1 giây**, không màn hình trắng, không lỗi console | Chunk lazy `EditorView` hỏng / `Suspense` thiếu fallback |
| 2 | Gõ 2-3 câu tiếng Việt có dấu (Fcitx5/Telex) | Chữ hiện đúng, không mất dấu, không nhảy con trỏ | `CodeMirrorEditor` / composition listener bị đổi |
| 3 | Bấm HUD góc dưới-trái → kéo cỡ chữ → đổi font | Chữ đổi ngay, không mất nội dung đang gõ, không reset undo | `Compartment` reconfigure bị đổi |
| 4 | Thư viện → mở 1 **EPUB** → chuyển chương 2 → 3 | Nội dung đổi, TOC highlight đúng, không có ảnh vỡ (`src` tương đối) | `features/reader/epub.rs`, `char_md_*` test không phủ EPUB |
| 5 | Mở 1 **PDF** → sang trang 3 (< 1s) → quay lại trang 1 (**tức thì**) | Trang hiện rõ chữ; lần 2 không có độ trễ | Cache trang PDF (`features/reader/pdf.rs`), `pdfinfo` cache |
| 6 | Mở 1 **CBZ** → trang 2 → trang 1 | Ảnh hiện, không vỡ, tiêu đề "Trang x/y" | `features/reader/cbz.rs` |
| 7 | Ctrl+S trên doc **đã có file** | Toast "Đã lưu", **danh sách thư viện không nháy / không quay lại**, không có IPC `scan_library` | Logic `wasUnsaved` trong `App.tsx::handleSaveCurrentDoc` |
| 8 | Ctrl+S trên doc **mới** → quay ra Thư viện | File mới xuất hiện trong danh sách | Nhánh `refreshLibrary()` khi file mới |
| 9 | Export → chọn `.epub` → lưu ra `~/Desktop` | File nằm **đúng ở Desktop** (không phải `~/.local/share/kareader/books/`) | Bug B1: tên khoá IPC (`savePath` vs `outputFile`) |
| 10 | Export → chọn `.md` | File `.md` đúng đường dẫn, nội dung khớp editor | `save_markdown_file` |
| 11 | Settings → Test connection (Kindle offline) | Báo lỗi rõ ràng trong ~4s, **không treo UI**, không có spinner quay mãi | `Timeouts::PROBE`, `ConnectFail` mapping |
| 12 | Settings → Lưu → khởi động lại app | Cấu hình còn nguyên (IP, font, thư mục) | `save_settings` / `load_settings` |
| 13 | Bấm "Gửi sang Kindle" khi Kindle online | Toast thành công, file có trong `/mnt/us/documents/Books/` | `features/sync/service.rs` + `shared/sftp.rs` |
| 14 | Cài KUAL extension (.zip) | Preview đúng metadata, cài xong có file trong `/mnt/us/extensions/` | `install_kual_extension` dùng `shared/sftp` |

Bước 13/14 bỏ qua được khi không có Kindle trong mạng.

## Khi nào đánh dấu fail

Fail = **thấy khác kỳ vọng**, không cần crash. Đặc biệt:

- UI đứng > 0,5s ở bất kỳ bước nào → có command quay lại main thread.
- Toast "thành công" nhưng side effect sai chỗ → sai tên khoá IPC.
- Màn hình trắng > 1s → lazy chunk/lỗi runtime.

## Cách kiểm ảnh `book://` mà không cần bấm chuột

Đã dùng một lần để xác nhận C2 hoạt động (ảnh render đúng `2480x1750` trong
WebKitGTK). Kỹ thuật: thêm tạm một nhánh trong `setup` đọc env
`KAREADER_SMOKE_CBZ`, mở sách để nạp phiên đọc, rồi `win.eval()` chèn vào DOM:

```js
document.body.innerHTML =
  '<div style="position:fixed;inset:0;background:#111;display:flex;align-items:center;justify-content:center;z-index:99999">' +
  '<img id="smokeimg" src="book://localhost/cbz/0" style="max-width:92%;max-height:92%">' +
  '<div id="smoketext" style="position:fixed;top:10px;left:10px;font:bold 22px monospace;color:#0f0;background:#000;padding:6px">LOADING</div>' +
  '</div>';
img.onload = () => txt.textContent = 'OK ' + img.naturalWidth + 'x' + img.naturalHeight;
img.onerror = () => txt.textContent = 'FAIL';
```

Rồi chụp đúng cửa sổ app:

```bash
GEOM=$(hyprctl clients -j | jq -r '.[] | select(.class=="kareader") | "\(.at[0]),\(.at[1]) \(.size[0])x\(.size[1])"' | head -1)
grim -g "$GEOM" smoke.png
```

Ghi chú: `win.eval()` gọi `window.__TAURI__.core.invoke` **không** tới được Rust
dù `withGlobalTauri: true`, nên đừng dùng invoke làm kênh báo kết quả — dùng DOM
+ ảnh chụp. Nhớ gỡ nhánh smoke trước khi commit (`git show HEAD:src-tauri/src/lib.rs`
là cách sạch nhất để phục hồi).

**Gõ phím / bấm chuột trong agent KHÔNG đáng tin.** Đã thử và thất bại: `wtype` gõ vào
cửa sổ đang focus (có thể là app khác), `hyprctl` bản này chạy Lua nên
`hyprctl dispatch focuswindow class:kareader` trả lỗi cú pháp, `hl.dsp.window.focus`
và `hl.dsp.focus` không nhận selector cửa sổ, không có `/dev/input`, `gdbus` không
thấy phiên WebKit. Kết luận: các bước cần bấm/gõ phải do người dùng chạy, hoặc phải
dựng một nhánh smoke trong `setup` gọi thẳng logic (như mục `win.eval()` ở trên).

## Phần **không** test được bằng tay — cần đầu tư sau

| Thiếu | Cách xử lý |
|---|---|
| Tên tham số IPC (loại bug B1) | ✅ đã có `scripts/check-ipc-contract.py` trong gate; sai tên thành lỗi build |
| Sai **kiểu** tham số (number vs string) | chưa có; cần `tauri-specta` (RC) — xem roadmap |
| Logic thuần trong FE (stats, toc, điều kiện rescan) | ✅ đã tách ra `features/*/*.ts` + test bằng `node --test --experimental-strip-types` (Node 26, không cần cài gì) — 39 test |
| Render component (markup, không phải hành vi) | ✅ `tests-fe/tocDrawer.test.tsx` qua `react-dom/server` + esbuild có sẵn — 7 test, chạy trong gate (bước 4c). **Không** cần `vitest`/`jsdom`/`pnpm add`. |
| Hành vi cần DOM thật (cuộn, bấm, focus) | Vẫn phải kiểm tay trong webview: harness render không có DOM. `jsdom` sẽ chỉ kiểm lại jsdom, không kiểm WebKitGTK. |
| Reader với sách lớn thật (100 MB, 500 chương) | Đo bằng release build + `Instant::now()` trong bench test |

## Trạng thái tự động hiện tại

`cargo test --lib`: **118 test**, 0,5s, không cần mạng / không cần đọc `~/.config`.
Thêm **39 test logic frontend** (`node --test --experimental-strip-types tests-fe/*.test.ts`)
và **7 test render component** (`tests-fe/*.test.tsx`, chạy qua `tests-fe/_tsx-register.mjs`).

- `tests/reader_md.rs`: hợp đồng md/txt — ảnh tương đối, sanitize, mục lục + anchor.
- `tests/reader_paged.rs`: epub/cbz/pdf, mục lục PDF thật và fallback `Trang 1..N`.
- `tests/pdf_text_layer.rs`: lớp chữ PDF, cache, render song song.
- `tests/platform.rs`: config, known_hosts, KUAL, SSH — có 2 fixture trong thư viện thật nên
  có thể tự skip trên máy khác.
- Unit test trong module: `markdown.rs` (slug), `shared/pdf.rs` (DPI), `shared/html.rs`
  (sanitize), `shared/formats.rs`, `pdf_outline.rs` (parse `qpdf --json`).
- 1 bench `test_bench_scan_library`: in cold/warm, assert cache trả dữ liệu giống hệt.

`cargo clippy --lib`: **0 warning** (`-D warnings` trong gate).

`tests-fe/`: font, format, progress, filter, comicView, tocAnchor, tocActive,
tocActiveAnchor — toàn logic thuần, không cần bundler hay DOM.
