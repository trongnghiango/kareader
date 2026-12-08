# Context Handoff — markdown TOC anchors done; PDF outline is next

## Focus

Mục lục của tài liệu Markdown đã cuộn đúng tới heading. Việc kế tiếp: **mục lục PDF
thật** — hiện mọi PDF đều hiện `Trang 1..N` thay vì mục lục trong tệp.

## Handoff reason

`phase-complete`

## Repo state

- **Branch**: `main` — ahead 2, behind 0 vs upstream
- **HEAD**: `618720ee694ad0f2e05c2f833c50bad29332bd59` — `fix(reader): make the markdown table of contents scroll to the heading`
- **Tree SHA**: `fecb67c3d081fe236f7538496fe71467a0ec9721`
- **Dirty**: `clean` (sau commit handoff này)

## State

Hai commit chưa push (ahead 2). Reader đã có: bảng định dạng duy nhất, lớp chữ PDF,
comic viewer, ảnh markdown, mở tệp theo đường dẫn, và mục lục markdown cuộn tới
heading. Gate xanh: 113 test Rust + 31 test FE, clippy 0 warning, release build có
`--features custom-protocol` OK. 0 file nguồn quá 400 dòng (lớn nhất
`src-tauri/src/lib.rs` 346, `src/App.tsx` 339, `markdown.rs` 322), 0 màu hex ngoài
`src/features/reader/theme.ts`.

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
- **`ReaderTocItem.anchor` là `Option<String>`**: chỉ markdown điền, và giá trị phải trùng
  `id` của heading trong `chapter_html`. `chapter_index` của .md giữ nguyên 0 — đừng đổi
  nghĩa trường dùng chung này, EPUB/CBZ/PDF dùng nó làm chỉ số thật.
- **Slug heading cấp cho MỌI heading kể cả h4–h6** (chúng vẫn có `id` trong HTML); chỉ
  h1–h3 lên mục lục. Slug bỏ dấu tiếng Việt, lowercase, ký tự lạ → `-`, trùng thì
  `-1`/`-2`.
- **Sanitizer chỉ giữ `id` trên `h1`–`h6`**, không mở `id` cho mọi thẻ — mở rộng thì tài
  liệu độc hại đè được id của phần tử giao diện.
- **`send_book_to_kindle` chỉ nhận tệp trong thư viện** (`path_guard::ensure_inside`) —
  mở rộng quyền đọc không được mở rộng quyền gửi.
- **Build release phải có `--features custom-protocol`** — thiếu thì binary tải
  `localhost:1420` và cửa sổ chỉ hiện `Connection refused`; test Rust không bắt được.

## Verification

- **Last known result**: `PASS` — `bash scripts/verify.sh --full` trên HEAD
- **Re-verify command**: `bash scripts/verify.sh` (8 bước, ~15 s); `bash scripts/verify.sh --full`
  thêm release build (~1–2 phút)
- Số liệu lần chạy cuối: `LAYERS: OK`, `IPC CONTRACT: OK (20 command, 42 tham số)`,
  `tsc` OK, `vite build` OK, `ℹ pass 31` (FE), `113 passed` (Rust), clippy 0 warning,
  release build OK.
- **Not run this session**: probe UI thật cho mục lục markdown. `wtype` gõ vào editor
  thay vì kích hoạt shortcut, `hyprctl dispatch` bản này dùng cú pháp Lua, không có
  `/dev/input`, `gdbus` không thấy WebKit — xem `docs/testing/smoke-test.md`.
  5 bước smoke tay khác cũng chưa có kết quả.

## Constraints

- Không đổi hợp đồng IPC mà không chạy `python3 scripts/check-ipc-contract.py` cùng commit.
- Không hardcode màu mới trong TSX; ngoại lệ duy nhất là `src/features/reader/theme.ts` và
  `src/components/editor/extensions/theme.ts`.
- Không để tồn tại 2 đường song song cho cùng một việc quá 1 commit.
- Trong sandbox: `CARGO_HOME=$PWD/.cargo-home` (verify.sh tự làm), không dùng `pnpm add`
  (store read-only), test FE bằng `node --test --experimental-strip-types`.
- Sandbox chặn ghi `~/.config` và `~/.local/share/kareader/books` (read-only); muốn nạp
  sách vào thư viện hay chạy app thật phải xin quyền ngoài sandbox.
- Cross-reference commit theo commit message, KHÔNG theo hash (hash đã bị viết lại một lần).

## Risk context

- **Current operation**: Tier 1 — cây sạch, mọi thay đổi đã commit, không có migration dữ liệu.
- **Next risky operation**: parse `qpdf --json` cho mục lục PDF — `outlines[]` có thể rỗng,
  lồng nhau, hoặc trỏ `destpageposfrom1` ngoài biên; phải giữ fallback `Trang 1..N` và
  không để một PDF lỗi làm hỏng việc mở sách.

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
- **Slug heading tự viết bảng bỏ dấu thay vì thêm crate**: `unicode-normalization` không có
  trong registry sandbox, và NFD không tách được `đ`.
- **Gom heading bằng event của pulldown-cmark, không quét dòng**: quét dòng cũ bắt cả
  `# ` trong khối code thành mục lục giả.

## Dead ends (Do NOT retry)

- Prefetch trang CBZ — zip read đo được 2,35 ms/trang, không phải nút thắt.
- Bảng toàn cục riêng cho ảnh markdown — hai ô `static` hai khoá làm suite flaky 2/10 lần.
- `mutool show <file> outline` — `mutool` không có trên máy, dùng `qpdf --json` thay thế.
- Probe UI bằng `wtype`/`hyprctl dispatch` — `wtype` chèn ký tự vào editor thay vì kích hoạt
  shortcut, `hyprctl` bản này dùng cú pháp Lua khác, không có `/dev/input`, `gdbus` không
  thấy WebKit.

## Next steps

1. **Ready-to-Execute**
   - **Target files**: `src-tauri/src/features/reader/pdf.rs`, `src-tauri/src/shared/pdf.rs`
   - **Action**: đọc `qpdf --json <file>` lấy `outlines[]` (`title` + `destpageposfrom1`),
     dựng `ReaderTocItem` với `chapter_index = destpageposfrom1 - 1` và `anchor: None`;
     giữ nguyên fallback `Trang 1..N` khi PDF không có outline, hoặc khi `qpdf` lỗi/thiếu.
     Bỏ qua mục có `destpageposfrom1` ngoài `1..=total_pages`.
   - **Verify command**: `bash scripts/verify.sh` — kỳ vọng `IPC CONTRACT: OK (20 command,
     42 tham số)` và `VERIFY: OK`; thêm test khẳng định PDF có outline trả đúng tiêu đề và
     chỉ số trang, PDF không outline vẫn trả `Trang 1..N`.
   - **Risk Tier**: Tier 2 (gọi subprocess + ảnh hưởng định dạng đang chạy được).
2. Chế độ xem 2 trang cạnh nhau cho CBZ; `src/features/reader/comicView.ts` đã có
   `ComicFit`/`stepPage`/`canStep` để mở rộng.
3. Thêm token `--success`/`--danger` vào `src/index.css` rồi thay 32 class palette
   (`text-emerald-400`, `bg-rose-500`, …) đang rải trong 7 file TSX.
4. Gỡ 4 npm dep chết (`clsx`, `tailwind-merge`, `@tauri-apps/plugin-fs`, `@lezer/markdown`)
   — cần `pnpm remove` **ngoài sandbox**.

## Blockers

- 2 commit (`feat(reader): give markdown headings stable anchor ids`,
  `fix(reader): make the markdown table of contents scroll to the heading`) chưa push;
  chờ người dùng xác nhận trước khi `git push origin main`.
- 5 bước smoke tay chưa có kết quả từ người dùng; gate tự động không phủ UI runtime. Cụ thể
  mục lục markdown mới chỉ có test tự động, chưa có bằng chứng chụp màn hình sau khi bấm.
- `~/Desktop` không tồn tại trên máy này (`xdg-user-dir DESKTOP` trả `/home/ka/`), nên
  bước smoke "export ra Desktop" phải kiểm bằng một thư mục thật bất kỳ.

## Prior handoff

`docs/handoff/2026-12-08-234151_handoff-md-toc-and-pdf-outline.md`

## Suggested skills

- `ka-be` — bước 1 chạm Rust (`pdf.rs`, subprocess `qpdf`).
- `ka-test` — bước 1 cần test cho cả nhánh có outline và nhánh fallback.
