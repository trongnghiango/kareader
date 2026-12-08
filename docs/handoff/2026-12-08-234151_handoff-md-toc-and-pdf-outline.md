# Context Handoff — fix the markdown table of contents (every heading points to the top)

## Focus

Tiếp tục mở rộng reader. Việc kế tiếp: **mục lục của tài liệu Markdown đang vô dụng** —
mọi heading đều có `chapter_index: 0`, bấm vào đâu cũng nhảy về đầu tài liệu. Session
mới sửa việc đó, rồi tới các việc còn lại trong danh sách.

## Handoff reason

`user-initiated`

## Repo state

- **Branch**: `main` — ahead `0`, behind `0` vs upstream
- **HEAD**: `42d8a4296a1fe1ed509f73836999880755611d5b` — `chore(ipc): drop the unused editableExtensions export`
- **Tree SHA**: `a89eaed9d1a00ffb343947c885d53dbcbf9614b7`
- **Dirty**: `clean`

## State

Repo đã qua một đợt feature hoá reader (bảng định dạng duy nhất, lớp chữ PDF, comic
viewer, ảnh markdown, mở tệp theo đường dẫn) và một đợt dọn kiến trúc ngay sau đó (tách
file test 460 dòng, rút `App.tsx` 415 → 339, xoá bảng theme trùng lặp). Gate xanh,
106 test Rust + 27 test FE, 0 file nguồn quá 400 dòng, 0 màu hex ngoài
`src/features/reader/theme.ts`. Không có việc dở dang: mọi thay đổi đã commit.

## Contract & Invariants

- **Một bảng định dạng duy nhất**: `src-tauri/src/shared/formats.rs` (`FORMATS`) là nơi
  duy nhất liệt kê đuôi file — thêm định dạng ở chỗ khác thì chips lọc, hộp thoại mở tệp
  và nhánh dispatch lệch nhau (đã từng làm `mobi` bị đọc như txt).
- **Một cửa dispatch**: `src-tauri/src/features/reader/dispatch.rs` là nơi duy nhất quyết
  định đuôi file → adapter — dựng lại chuỗi `if ext == …` trong `lib.rs` thì đuôi lạ rơi
  ngầm về txt.
- **Chỉ `src/shared/ipc.ts` gọi `invoke`** (luật L1, enforced trong `pnpm build`) — vi phạm
  thì `scripts/check-layers.sh` exit 1.
- **Feature không import feature** (L2, cả hai phía) — vi phạm thì gate đỏ.
- **Service Rust không spawn subprocess, không biết Tauri** (L4) — vi phạm thì gate đỏ.
- **URL `book://` không chứa đường dẫn tệp**, chỉ `kind` + chỉ số
  (`book://localhost/cbz/0`, `/pdf/1`, `/rel/0`) — vi phạm thì một EPUB/CBZ/.md độc hại
  đọc được file ngoài sách đang mở.
- **Ảnh tương đối của .md sống trong phiên đọc** (`Session::Md`), không ở bảng toàn cục
  thứ hai — dựng lại bảng thứ hai thì suite flaky (đã xảy ra, 2/10 lần đỏ).
- **PDF đếm trang từ 1 trong `page_src`, CBZ đếm từ 0**; frontend dùng `page_src` do Rust
  trả, không tự suy từ `format` + số trang — vi phạm thì lệch một trang ở đúng một định dạng.
- **`send_book_to_kindle` chỉ nhận tệp trong thư viện** (`path_guard::ensure_inside`) —
  mở rộng quyền đọc không được mở rộng quyền gửi.
- **Build release phải có `--features custom-protocol`** — thiếu thì binary tải
  `localhost:1420` và cửa sổ chỉ hiện `Connection refused`; 106 test Rust không bắt được.

## Verification

- **Last known result**: `PASS` — `bash scripts/verify.sh`
- **Re-verify command**: `bash scripts/verify.sh` (8 bước, ~15 s); thêm release build bằng `bash scripts/verify.sh --full` (~1–2 phút)
- Số liệu lần chạy cuối: `LAYERS: OK`, `IPC CONTRACT: OK (20 command, 42 tham số)`,
  `tsc` OK, `vite build` OK, `ℹ pass 27` (FE), `106 passed` (Rust), clippy 0 warning.
- **Not run this session**: `verify.sh --full` sau commit cuối; 5 bước smoke tay
  (gõ tiếng Việt Fcitx5, tab Thư viện F2, mở EPUB/CBZ/PDF, export ra Desktop, quyền `0600`
  của `~/.config/kareader`) — xem `docs/testing/smoke-test.md`.

## Constraints

- Không đổi hợp đồng IPC mà không chạy `python3 scripts/check-ipc-contract.py` cùng commit.
- Không hardcode màu mới trong TSX; ngoại lệ duy nhất là `src/features/reader/theme.ts` và
  `src/components/editor/extensions/theme.ts`.
- Không để tồn tại 2 đường song song cho cùng một việc quá 1 commit.
- Trong sandbox: `CARGO_HOME=$PWD/.cargo-home` (verify.sh tự làm), không dùng `pnpm add`
  (store read-only), test FE bằng `node --test --experimental-strip-types`.
- Sandbox chặn ghi `~/.config`; chạy app thật phải xin quyền ngoài sandbox.
- Không có công cụ chuột Wayland (`ydotool`/`wlrctl` thiếu); `xdotool` là X11 nên không
  điều khiển được cửa sổ. Muốn chứng minh UI thì dùng probe `win.eval()` như
  `docs/testing/smoke-test.md` mô tả, rồi gỡ probe trước khi commit.
- Cross-reference commit theo commit message, KHÔNG theo hash (hash đã bị viết lại một lần).

## Risk context

- **Current operation**: Tier 1 — cây sạch, mọi thay đổi đã commit, không có migration dữ liệu.
- **Next risky operation**: thêm `anchor` vào `ReaderTocItem` (DTO dùng chung Rust ↔ TS) —
  phải chạy `check-ipc-contract.py` + `verify` trong cùng commit, và kiểm lại mục lục EPUB
  (đang dùng `chapter_index` thật) không bị ảnh hưởng.

## Artifacts

- `docs/architecture/LEARNING-MAP.md` — 4 luật L1–L4 + bản đồ thư mục đích.
- `docs/roadmap.md` — Definition of Done 6 tiêu chí (phần số liệu đã lỗi thời).
- `docs/testing/smoke-test.md` — 14 bước kiểm tay + kỹ thuật probe `win.eval()`.
- `scripts/verify.sh`, `scripts/check-layers.sh`, `scripts/check-ipc-contract.py` — gate.
- `docs/audit/2026-11-29-recheck.md` — audit gần nhất kèm scorecard.

## Decisions

- **Feature-first 2 tầng, không DI container**: bằng chứng lịch sử là `src/core/**` 885 dòng
  chưa từng được nối dây; trừu tượng chỉ tạo khi có ≥2 implementation thật.
- **`ErrorCode` chỉ ở biên giới command**: 40 chữ ký `Result<_, String>` bên trong giữ
  nguyên vì đổi chúng không đem lại lợi ích cho người dùng.
- **Frontend không tự khai báo danh sách định dạng**: đọc `list_formats` từ Rust.
- **PDF render theo bề rộng hiển thị, không theo DPI cố định**: 110 dpi cố định cho ra
  73 dpi hiệu dụng trên cột đọc 720 px.
- **Lớp chữ PDF phủ trong suốt thay vì engine render thật**: `pdftotext` có sẵn, 58 ms/trang;
  pdfium nặng ~20 MB, mupdf là AGPL.
- **`tauri-specta` vẫn hoãn**: chỉ có bản RC, cần ~2h migrate, và `check-ipc-contract.py`
  đã bắt được lớp lỗi tên tham số.
- **Mục lục PDF lấy từ `qpdf --json`**: trả `outlines[].destpageposfrom1` + `title`
  (đã kiểm trên PDF 16 trang trong thư viện), nên không cần thêm crate `lopdf`.

## Dead ends (Do NOT retry)

- Prefetch trang CBZ — zip read đo được 2,35 ms/trang, không phải nút thắt.
- Bảng toàn cục riêng cho ảnh markdown — hai ô `static` hai khoá làm suite flaky 2/10 lần.
- `mutool show <file> outline` — `mutool` không có trên máy, dùng `qpdf --json` thay thế.

## Next steps

1. **Ready-to-Execute**
   - **Target files**: `src-tauri/src/dto.rs`, `src-tauri/src/features/reader/markdown.rs`,
     `src/types/index.ts`, `src/features/reader/components/TocDrawer.tsx`
   - **Action**: thêm trường `anchor: Option<String>` vào `ReaderTocItem` (Rust) và
     `anchor?: string | null` vào interface TS tương ứng; trong `markdown.rs`, sinh slug
     từ nội dung mỗi heading (bỏ dấu tiếng Việt, lowercase, khoảng trắng → `-`, trùng lặp
     thì thêm hậu tố `-1`, `-2`), gán cùng slug đó làm `id` cho thẻ `<h1..h6>` trong HTML;
     trong `TocDrawer`, khi `anchor` có giá trị thì cuộn tới
     `document.getElementById(anchor)` thay vì gọi `onSelect(chapter_index)`.
   - **Verify command**: `python3 scripts/check-ipc-contract.py && bash scripts/verify.sh` —
     kỳ vọng `IPC CONTRACT: OK (20 command, 42 tham số)` và `VERIFY: OK`; test mới phải
     khẳng định hai heading khác nhau cho hai slug khác nhau, và slug trùng lặp có hậu tố.
   - **Risk Tier**: Tier 2 (chạm DTO dùng chung hai phía).
2. Tách hàm slug sang `src/features/reader/slug.ts` và thêm `tests-fe/slug.test.ts` bằng
   `node --test --experimental-strip-types` (bỏ dấu tiếng Việt là chỗ dễ sai nhất).
3. Mục lục PDF thật: parse `qpdf --json <file>` lấy `outlines[].title` +
   `destpageposfrom1`, giữ fallback `Trang 1..N` khi PDF không có outline.
4. Chế độ xem 2 trang cạnh nhau cho CBZ; `src/features/reader/comicView.ts` đã có
   `ComicFit`/`stepPage`/`canStep` để mở rộng.
5. Thêm token `--success`/`--danger` vào `src/index.css` rồi thay 32 class palette
   (`text-emerald-400`, `bg-rose-500`, …) đang rải trong 7 file TSX.
6. Gỡ 4 npm dep chết (`clsx`, `tailwind-merge`, `@tauri-apps/plugin-fs`, `@lezer/markdown`)
   — cần `pnpm remove` **ngoài sandbox**.

## Blockers

- 5 bước smoke tay chưa có kết quả từ người dùng; gate tự động không phủ UI runtime.
- `~/Desktop` không tồn tại trên máy này (`xdg-user-dir DESKTOP` trả `/home/ka/`), nên
  bước smoke "export ra Desktop" phải kiểm bằng một thư mục thật bất kỳ.

## Prior handoff

`docs/handoff/2026-11-29-081518_handoff-refactor-security-closeout.md`

## Suggested skills

- `ka-test` — bước 1 cần thấy test đỏ trước khi sửa slug/anchor; bước 2 tách logic slug.
- `ka-debug` — nếu mục lục EPUB hỏng sau khi thêm `anchor` (dùng chung `ReaderTocItem`).
- `ka-fe` — bước 1 và 4 chạm component React (`TocDrawer`, `ComicCanvas`).
