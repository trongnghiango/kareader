# Learning Map — tổ chức repo để đọc là hiểu Rust ↔ UI

> Trạng thái: **đề xuất cấu trúc đích**, chưa áp dụng vào code.
> Mục tiêu không phải "kiến trúc đẹp" mà là: **mỗi thư mục trả lời đúng 1 câu hỏi**, và mỗi luật kiểm được bằng `grep` chứ không bằng cảm nhận.

Vì sao cần bản đồ này: hiện tại repo *có* tài liệu (`docs/architecture/ADD-INDUSTRIAL-GRADE-EDITOR.md`) nhưng không có **bản đồ đọc**. Người mới mở repo sẽ gặp `App.tsx` 732 dòng và `lib.rs` 1.952 dòng — không có cửa vào. Tệ hơn: cấu trúc hiện tại **dạy điều sai** — đọc `App.tsx` học được "UI gọi thẳng `invoke` với 8 arg rời", đọc `lib.rs` học được "command = hàm khổng lồ tự đọc đĩa, tự spawn subprocess, tự dựng HTML".

---

## 1. Bản đồ 4 cửa (mỗi cửa 1 câu hỏi)

```
        ┌──────────────────────────────────────────────────┐
        │  ui/         "Cái này trông thế nào?"            │  dumb, chỉ props
        │              KHÔNG biết Rust tồn tại             │
        └───────────────────────┬──────────────────────────┘
                                │ props / callback
        ┌───────────────────────▼──────────────────────────┐
        │  features/   "Trạng thái này do ai giữ?"         │  hook + state
        │              biết ipc/, không biết invoke        │
        └───────────────────────┬──────────────────────────┘
                                │ gọi hàm typed
        ┌───────────────────────▼──────────────────────────┐
        │  ipc/        "Rust nói chuyện với tôi thế nào?"  │  ◀── BIÊN GIỚI
        │              nơi DUY NHẤT chứa chữ `invoke`      │
        └───────────────────────┬──────────────────────────┘
                                │  JSON (serde) qua IPC
════════════════════════════════╪═══════════════════════════════ ranh giới process
                                │
        ┌───────────────────────▼──────────────────────────┐
        │  commands/   "Cửa vào của Rust"                  │  mỏng: nhận → gọi → trả
        └───────────────────────┬──────────────────────────┘
                                │ gọi hàm thuần
        ┌───────────────────────▼──────────────────────────┐
        │  domain/     "Luật là gì?"                       │  pure Rust, 0 IO
        │              md→html, toc, sanitize, error       │  test không cần đĩa
        └───────────────────────┬──────────────────────────┘
                                │ gọi khi cần chạm OS
        ┌───────────────────────▼──────────────────────────┐
        │  platform/   "Chạm hệ điều hành ở đâu?"          │  fs, zip, epub,
        │              mọi thứ có side effect              │  pdf, ssh, fonts
        └──────────────────────────────────────────────────┘
```

Mũi tên **chỉ đi xuống**. Không có mũi tên đi ngược, không có mũi tên nhảy cóc (`ui/` → `ipc/` = sai).

---

## 2. Cây thư mục đích — **feature-first, layer bên trong**

Bản đầu của doc này xếp theo layer ngang (`commands/`, `domain/`, `platform/`). Sửa lại: xếp **theo feature dọc**, mỗi feature tự chứa đủ layer của nó.

Lý do: mục tiêu là *thêm tính năng mà không chạm tính năng khác*. Xếp ngang thì thêm 1 đích sync phải sửa 5 file ở 5 folder khác nhau (bảng dưới). Xếp dọc thì thêm 1 đích sync = **1 folder + 1 dòng dữ liệu**, và không mở file nào của feature khác.

### Frontend

```
src/
  shared/                        ← không biết feature nào tồn tại
    ipc.ts                       invoke wrapper: nơi DUY NHẤT gọi invoke
    types.gen.ts                 DTO sinh tự động từ Rust (xem §2c)
    theme.ts                     map màu → CSS var
    primitives/                  Button, Field, Toggle, Toast, Popover
  features/
    library/   api.ts model.ts useLibrary.ts components/{BookCard,BookGrid,Toolbar}
    reader/    api.ts model.ts useReader.ts components/{Header,TocDrawer,StyleMenu,Canvas}
    editor/    api.ts model.ts useEditor.ts components/{Canvas,Stats}
    sync/      api.ts model.ts useSync.ts targets.ts components/{SendMenu,StatusDot}
    kual/      api.ts model.ts useKual.ts components/{InstallModal}
  app/
    App.tsx                      ~120 dòng: tab router + toast + layout
    useSettings.ts               cấu hình dùng chung (thuộc app, không thuộc feature)
```

Mỗi feature có **đúng một cửa ra**: `api.ts`. Không file nào ngoài `features/<x>/` được import `features/<x>/api.ts` trừ `app/`.

### Rust

```
src-tauri/src/
  lib.rs                         ~40 dòng: run() + generate_handler![]
  state.rs                       AppState { settings, cache, sessions }
  error.rs                       enum AppError
  shared/                        fs.rs config.rs html.rs        ← dùng bởi nhiều feature
  features/
    library/   command.rs service.rs meta.rs
    reader/    command.rs service.rs epub.rs pdf.rs cbz.rs markdown.rs
    sync/      command.rs service.rs sftp.rs adapters.rs
    kual/      command.rs service.rs installer.rs
  features/mod.rs                điểm đăng ký duy nhất: 4 dòng, mỗi feature 1 dòng
```

Trong mỗi feature Rust: `command.rs` (mỏng, async + spawn_blocking) → `service.rs` (policy, pure nhất có thể) → `*.rs` (adapter chạm OS). **Adapter chỉ thuộc feature dùng nó** — `pdf.rs` nằm trong `reader/`, không nằm trong `platform/` dùng chung, vì chỉ reader dùng nó.

### 2b. Đo "clean" bằng blast radius

`clean` không đo được bằng cảm nhận. Đo bằng: **một thay đổi điển hình phải sửa bao nhiêu file, ở bao nhiêu folder.** Đếm trên code hôm nay vs cấu trúc trên:

| Thay đổi điển hình | Hôm nay (file / folder) | Feature-first (file / folder) |
|---|:-:|:-:|
| Thêm field `BookMetadata.language` | 3 / 3 | **2 / 1** (+ TS tự sinh, quên là build fail) |
| Đổi tên `size_bytes` → `bytes` | 3 / 3 | **1 / 1** |
| Thêm đích sync WebDAV | 5 / 4 | **3 / 1** |
| Thêm format docx | 5 / 4 (+3 nhánh trong hàm 217 dòng) | **2 / 1** |
| Xoá feature KUAL | 5 / 4, không xoá được file 1.952 dòng | **1 folder + 2 dòng** |
| Mở sách có progress bar | 3 / 3 | **3 / 1** |
| Thêm i18n | ~12 / 5 (string rải khắp JSX) | **6 / 5** (mỗi feature tự chứa strings) |
| **Trung bình** | **4,9 file / 3,6 folder** | **2,7 file / 1,4 folder** |

Chỉ số quan trọng nhất là **folder**: nó đo mức "vướng". 3,6 → 1,4 nghĩa là phần lớn thay đổi chỉ mở 1 thư mục — đọc 5-6 file là hiểu ngữ cảnh, không phải nhảy 4 tầng.

### 2c. Nguồn sự thật duy nhất cho DTO (thay đổi lớn nhất cho scale)

Hôm nay DTO bị khai báo **hai lần bằng tay**: `struct TransferResult` ở `lib.rs:95-100` và `interface TransferResult` ở `types/index.ts:33-38`. Không có gì liên kết chúng. Đổi tên field bên Rust → TS vẫn compile, chạy mới ra `undefined`.

Đây không phải rủi ro lý thuyết: bug **B1** trong báo cáo audit (`App.tsx:593` gửi `outputFile`, Rust chờ `save_path` ở `lib.rs:1017`) là đúng loại lỗi này, và nó đang chạy trên code production — export EPUB ghi sai thư mục mà vẫn báo thành công.

Hai lựa chọn:

| Cách | Sinh ra | Diệt được | Giá |
|---|---|---|---|
| `ts-rs` | `types.gen.ts` từ `#[derive(TS)]` trên struct | DTO lệch (B1) | 1 crate, chạy `cargo test` để export |
| `tauri-specta` | DTO **+ wrapper `invoke` có kiểu** cho 20 command | B1 + sai tên command + sai shape arg | 1 crate, 1 bước codegen, generated code vào git |

Khuyến nghị `tauri-specta`: nó xoá luôn chữ `invoke` khỏi tay người viết, nên `shared/ipc.ts` chỉ còn là re-export. Với 20 command thì mức đánh đổi này rất rẻ, và nó biến "quên sửa 1 trong 2 phía" từ bug runtime thành lỗi build.

> Trạng thái 2026-12: **vẫn hoãn**. `tauri-specta` chỉ có bản RC, và
> `scripts/check-ipc-contract.py` đã bắt được lớp lỗi tên tham số trong gate.

### 2d. Ngưỡng **không** nên vượt (over-engineering cũng là nợ)

| Đừng làm | Khi nào mới làm |
|---|---|
| Cargo workspace nhiều crate | > 20.000 dòng Rust hoặc build > 2 phút |
| DI container / service locator (`AppKernel`) | có ≥3 implementation thật của cùng một seam |
| Tách `platform/` dùng chung cho mọi thứ | có ≥2 feature cùng dùng một adapter (hiện chỉ `fs`, `config`, `html`) |
| Micro-frontend / lazy route theo feature | bundle first-load > 300 KB gzip sau khi đã lazy-load CodeMirror |
| Event bus giữa feature | cần feature A phản ứng với thay đổi của feature B mà không qua `app/` |

---

## 3. Bốn luật — kiểm được bằng grep, không cần "gu"

| # | Luật | Lệnh tự kiểm | Phải ra |
|---|---|---|---|
| L1 | Chỉ `shared/ipc.ts` được chứa `invoke` | `grep -rn "invoke(" src/features src/app src/shared --exclude=ipc.ts` | rỗng |
| L2 | Feature không import feature khác | `grep -rn "features/" src/features \| grep -v "features/$(basename)"` → thủ công, hoặc script so cặp | rỗng |
| L3 | `shared/` không import `features/` | `grep -rn "features/" src/shared` | rỗng |
| L4 | Không IO/OS trong `service.rs` | `grep -rn "std::fs\|Command::new\|tauri::" src-tauri/src/features/*/service.rs` | rỗng |

L1 và L2 là hai luật **quan trọng nhất cho scale**: chúng biến "không vướng" từ lời hứa thành điều kiện build.

Mỗi luật dạy đúng 1 khái niệm:

- **L1** dạy *biên giới IPC là một chỗ*. Hôm nay `invoke` xuất hiện 37 lần rải khắp `App.tsx`, `ReaderView.tsx`, `LibraryView`, `KualInstallModal`, `CornerHUD` → không có chỗ nào để học "Rust được gọi từ đâu".
- **L2** dạy *feature là đơn vị cô lập*. Đây là luật trực tiếp bảo đảm "thêm tính năng không ảnh hưởng tính năng khác". Hôm nay mọi thứ đi qua `App.tsx` nên mọi feature đều phụ thuộc mọi feature.
- **L3** dạy *dependency direction*. Code dùng chung không được biết người dùng nó, nếu không nó sẽ phình thành god-module thứ hai.
- **L4** dạy *service là policy, adapter là cơ chế*. Hôm nay `load_settings()` (`lib.rs:267`) nằm trong đường đọc *và* tự ghi 2 file JSON ở `lib.rs:335`; `open_book_reader` (`lib.rs:1385-1601`, 217 dòng) trộn 5 nhánh format + base64 + HTML → không nhìn ra "đọc EPUB" khác "đọc PDF" ở đâu.

---

## 4. Vòng đời một request — bài học số 0

Trace thật của "Gửi 1 sách sang Kindle" (file:line **hiện tại**, sẽ đổi sau refactor nhưng chuỗi sự kiện thì không):

| Bước | Hiện tại | Học được gì |
|---|---|---|
| 1. UI bấm nút | `LibraryView.tsx:103-114` → `onSync(book)` | component chỉ phát callback, không tự gọi Rust |
| 2. Gọi Rust | `App.tsx:467-480` `invoke<TransferResult>('send_book_to_kindle', {...})` | `invoke` = gọi hàm async qua JSON; tên command là string ⇒ **compiler không bảo vệ** |
| 3. Nhận phía Rust | `lib.rs:518` `async fn send_book_to_kindle(...)` | command `async` chạy trên runtime, **không** chặn UI |
| 4. Đẩy sang thread riêng | `lib.rs:523-527` `spawn_blocking(...)` | IO blocking phải rời runtime async |
| 5. Serialize DTO | `TransferResult` `lib.rs:95-100` ↔ `types/index.ts:33-38` | 2 struct phải khớp **bằng tay**; `snake_case` Rust ↔ `camelCase` JS do Tauri chuyển |
| 6. Việc thật | `lib.rs:430-515` connect → `handshake` → `authenticate_session` (`:162`) → `sftp_mkdir_p` (`:414`) → ghi 16KB/chunk | ownership: `&mut Session` vs `Session`, `Path` vs `PathBuf` |
| 7. Trả về | `Ok(TransferResult)` → serde → JS object | `Result<T, String>` ⇒ UI chỉ nhận được 1 chuỗi lỗi, mất `ErrorKind` |
| 8. UI phản ứng | `App.tsx:479` `setKindleConnected(true)` + toast | state ở `features/`, không ở `ui/` |

Đọc 8 bước này **một lần** rồi tự vẽ lại là hiểu 90 % cách Tauri hoạt động. Đây là lý do vòng đời phải được viết vào doc: một trace đúng dạy nhiều hơn mười sơ đồ kiến trúc.

---

## 5. Sáu bài tập, mỗi bài chạm biên giới đúng một lần

| # | Bài | Chạm gì | Học được | DoD |
|---|---|---|---|---|
| 1 | Vẽ lại vòng đời mục 4 bằng tay, không nhìn doc | 0 dòng code | đọc hiểu | vẽ đủ 8 bước + 8 file:line đúng |
| 2 | Thêm `BookMetadata.language` xuyên biên giới | Rust struct + `ipc/types.ts` + `BookCard` | serde, camelCase↔snake_case, vì sao phải sửa 3 chỗ | `cargo test` pass, UI hiện ngôn ngữ |
| 3 | Thêm command `count_words(path) -> u32`, dùng trong UI | `commands/` + `ipc/` + hook | `generate_handler!`, `Result`, `async` vs sync, `spawn_blocking` | gõ 1 từ → số từ tăng |
| 4 | Tách phần lấy cover EPUB ra `platform/epub.rs` | 1 hàm thuần + 1 platform | `&Path` vs `PathBuf`, borrow checker khi truyền `&mut` | `scan_library` không còn `BASE64.encode` |
| 5 | Viết test đầu tiên cho `domain/markdown.rs` | 1 file, 0 IO | `cargo test`, vì sao pure function test được | `cargo test` xanh, không cần fixture |
| 6 | Thêm 1 phần tử vào `FORMATS` (hoặc `TARGETS`) | đúng 1 dòng dữ liệu | seam thật vs seam giả | build pass, UI tự hiện mục mới |

Bài 2–5 là **cùng một nhát cắt refactor** — không phải bài tập giả. Làm xong 4 bài là đã tách xong `commands/` và `platform/`.

---

## 6. Map nhát cắt ↔ bài học

| Nhát | Việc | Bài học đi kèm | Dừng ở đây vẫn lãi |
|---|---|---|---|
| 1 | Xoá `src/core/**`, `Header`, `FontPicker`, `vietnameseEngine`, 4 npm dep chết + 8 characterization test | Bài 1 | −27 % dòng, có test |
| 2 | 6 fix perf (async command, PDF cache, bỏ rescan) | Bài 3 | mở PDF <1s |
| 3 | `ipc/` + `domain/` (FE) + tách `App`/`ReaderView`/`CornerHUD` | Bài 2 | `App.tsx` ~150 dòng |
| 4 | `commands/` + `platform/` + `state.rs` + `error.rs` (Rust) | Bài 4, 5 | `domain/` test được |
| 5 | Bảng `FORMATS`/`TARGETS` + `PdfRenderer` trait | Bài 6 | A+ hoàn chỉnh |

---

## 7. Cách dùng repo này để học (thứ tự đọc, 90 phút)

1. `src/ipc/types.ts` — 60 giây. Đây là "hợp đồng" giữa 2 thế giới. Mọi thứ khác là implementation của hợp đồng này.
2. `src-tauri/src/commands/library.rs` — 5 phút. Xem một command mỏng trông thế nào.
3. `src-tauri/src/domain/markdown.rs` — 5 phút. Xem code Rust *không* chạm OS trông thế nào, và test của nó.
4. `src-tauri/src/platform/fs.rs` — 3 phút. So sánh với (3): cùng là Rust, khác ở đâu.
5. `src/features/useLibrary.ts` — 5 phút. Xem state sống ở đâu.
6. `src/ui/library/BookCard.tsx` — 2 phút. Xem component *không* biết gì về Rust.
7. Quay lại mục 4, tự vẽ lại vòng đời — 15 phút.
8. Làm bài 2 — 45 phút. Xong bài 2 là đã "sờ" được toàn bộ biên giới.

---

## 8. Chống trôi (quan trọng nhất)

Cấu trúc đẹp mà không có enforcement sẽ trôi về đúng hiện trạng trong 2 commit — đã xảy ra một lần: `src/core/**` được tạo ở `8cc8c6a` và **chưa từng được nối dây**, trong khi chính commit đó làm `App.tsx` tăng 84 dòng.

Ba cơ chế, đủ:

1. **`scripts/check-layers.sh`** — chạy 3 lệnh grep ở mục 3, exit 1 nếu sai. Gắn vào `pnpm build` và CI.
2. **DoD ghi trong PR/commit**: `App.tsx` ≤ 150 dòng, L1/L2/L3 xanh.
3. **Luật "một commit một đường"** — không được tồn tại 2 đường song song cho cùng một việc quá 1 commit. Đây chính là thứ đã giết lần refactor trước.
