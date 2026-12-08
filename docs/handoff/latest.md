# Context Handoff — TOC hoàn tất cả markdown và PDF; kiểm UI thật là việc kế tiếp

## Focus

Mục lục đã dùng được ở cả hai định dạng: .md cuộn tới heading và đánh dấu mục đang đọc,
PDF đọc outline thật từ `qpdf --json`. Việc kế tiếp không phải viết thêm tính năng mà là
**kiểm UI thật** — phần này chưa từng được chứng minh bằng mắt, và agent không tự bấm/gõ
được (xem Blockers).

## Handoff reason

`phase-complete`

## Repo state

- **Branch**: `main` — ahead 0, behind 0 vs upstream
- **HEAD**: `2454b34c252b1437bf7a6a7ffad0a9c10977f8e6` — `fix(reader): highlight the section actually being read`
- **Tree SHA**: `41595110ffd260dceb4c3238ee438a00ee254490`
- **Dirty**: `clean` (sau commit handoff này)

> **Đọc kỹ dòng Tree SHA**: giá trị trên là của `2454b34`, tức commit ngay **trước**
> commit chứa chính file handoff này. Commit handoff chỉ thêm/sửa file trong
> `docs/handoff/` nên `git rev-parse HEAD^{tree}` ở HEAD hiện tại **sẽ khác** — đó không
> phải DIVERGED. Muốn kiểm cây thật: `git diff --stat 2454b34 HEAD` phải chỉ có file
> trong `docs/`.

## State

Không còn commit treo. Reader đã có: bảng định dạng duy nhất, lớp chữ PDF, comic viewer,
ảnh markdown, mở tệp theo đường dẫn, mục lục markdown cuộn tới heading và đánh dấu mục
đang đọc, mục lục PDF đọc outline thật từ `qpdf --json`.

Gate xanh: **118 test Rust + 39 test logic FE + 7 test component FE**, clippy 0 warning, release build có
`--features custom-protocol` OK. 0 file nguồn quá 400 dòng (lớn nhất
`src/features/reader/ReaderView.tsx` 362, `src-tauri/src/lib.rs` 346, `src/App.tsx` 339),
0 màu hex ngoài `src/features/reader/theme.ts`.

Test FE có hai tầng: **39 test logic thuần** (`tests-fe/*.test.ts`) và **7 test render
component** (`tests-fe/*.test.tsx`) chạy qua harness esbuild + `react-dom/server` — không
cần `vitest`/`jsdom`/`pnpm add`. Harness **không có DOM**, nên không kiểm được cuộn/bấm.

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
- **Mục lục PDF = outline của tệp, không phải danh sách trang**: `pdf_outline::get` trả
  số trang **1-based**, `pdf::toc_from` đổi sang **0-based**; rỗng thì rơi về `Trang 1..N`.
  Trộn hai hệ đếm là lỗi lệch một trang.
- **Mục lục đang đọc**: .md chọn theo `activeAnchor` (`activeAnchorFrom` = heading cuối cùng
  đã qua mép trên khung), định dạng phân trang chọn theo `chapter_index`. Anchor lạ phải
  rơi về `chapter_index`, không được làm sáng mục đầu.
- **Sanitizer chỉ giữ `id` trên `h1`–`h6`**, không mở `id` cho mọi thẻ — mở rộng thì tài
  liệu độc hại đè được id của phần tử giao diện.
- **`send_book_to_kindle` chỉ nhận tệp trong thư viện** (`path_guard::ensure_inside`) —
  mở rộng quyền đọc không được mở rộng quyền gửi.
- **Build release phải có `--features custom-protocol`** — thiếu thì binary tải
  `localhost:1420` và cửa sổ chỉ hiện `Connection refused`; test Rust không bắt được.

## Verification

- **Last known result**: `PASS` — `bash scripts/verify.sh --full`
- **Re-verify command**: `bash scripts/verify.sh` (8 bước, ~15 s); `bash scripts/verify.sh --full`
  thêm release build (~1–2 phút)
- Số liệu lần chạy cuối: `LAYERS: OK`, `IPC CONTRACT: OK (20 command, 42 tham số)`,
  `tsc` OK, `vite build` OK, `ℹ pass 39` (logic FE) + `ℹ pass 7` (component FE), `118 passed` (Rust), clippy 0 warning,
  release build OK.
- **Chưa chạy**: toàn bộ kiểm UI bằng mắt (14 bước trong `docs/testing/smoke-test.md`).
  Cụ thể chưa ai xác nhận: mục lục .md cuộn đúng tới heading, mục đang đọc được đánh dấu,
  mục lục PDF hiện 12 dòng "Điều 1..Điều 6" thay vì "Trang 1..16".
- **Đã thử và không được**: điều khiển app bằng `wtype` / `hyprctl` từ agent. Chi tiết
  trong `docs/testing/smoke-test.md` mục "Gõ phím / bấm chuột trong agent KHÔNG đáng tin".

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
- `src-tauri/src/features/reader/pdf_outline.rs` — adapter duy nhất biết `qpdf`.
- `tests-fe/_tsx-loader.mjs` + `_tsx-register.mjs` — harness render .tsx (esbuild có sẵn,
  tìm theo glob để không gãy khi vite nâng version).
- `src/features/reader/toc.ts` — `tocClickTarget`, `tocActiveIndex`, `activeAnchorFrom`
  (thuần, test trong `tests-fe/tocAnchor*.test.ts`, `tocActive*.test.ts`).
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
- **Mục lục PDF lấy từ `qpdf --json`**: `outlines[].title` + `destpageposfrom1`, đi cả
  `kids` lồng nhau (đo trên PDF 16 trang: 12 mục), nên không cần crate `lopdf`.
  `qpdf` thiếu/hỏng **không trả lỗi** — rơi về `Trang 1..N`, vì không có mục lục là
  chuyện bình thường và người dùng vẫn phải đọc được sách.
- **Slug heading tự viết bảng bỏ dấu thay vì thêm crate**: `unicode-normalization` không có
  trong registry sandbox, và NFD không tách được `đ`.
- **Gom heading bằng event của pulldown-cmark, không quét dòng**: quét dòng cũ bắt cả
  `# ` trong khối code thành mục lục giả.

## Dead ends (Do NOT retry)

- Prefetch trang CBZ — zip read đo được 2,35 ms/trang, không phải nút thắt.
- Bảng toàn cục riêng cho ảnh markdown — hai ô `static` hai khoá làm suite flaky 2/10 lần.
- `mutool show <file> outline` — `mutool` không có trên máy, dùng `qpdf --json` thay thế.
- Điều khiển UI từ agent bằng `wtype`/`hyprctl`/`gdbus` — `wtype` gõ vào cửa sổ đang focus
  (có thể là app khác), `hyprctl` bản này chạy Lua và `hl.dsp.focus`/`window.focus` không
  nhận selector cửa sổ, không có `/dev/input`, `gdbus` không thấy phiên WebKit.

## Next steps

1. **Ready-to-Execute**
   - **Target files**: không sửa file nguồn. Chạy `docs/testing/smoke-test.md` bằng tay.
   - **Action**: dựng bản release rồi xác nhận 3 luồng mục lục chưa từng được nhìn bằng mắt:
     (a) mở `~/.local/share/kareader/books/Ghi-chep-2026-10-26.md`, bấm `t`, chọn mục thứ 4
     → phải cuộn tới "3. Lỗ hổng số 2", không phải về đầu; (b) cuộn tay trong tài liệu đó →
     mục lục phải đổi mục đang sáng theo heading đi qua mép trên; (c) mở
     `3D LAB_HOP DONG ... .pdf`, bấm `t` → mục lục phải là 12 dòng "Điều 1..Điều 6 /
     ĐẠI DIỆN BÊN A / BÊN B", không phải "Trang 1..16". Chụp màn hình làm bằng chứng.
   - **Verify command**: `bash scripts/verify.sh --full` phải ra `VERIFY: OK` trước khi
     chạy tay; kiểm UI bằng `grim -g "$(hyprctl clients -j | jq -r '.[] | select(.class=="kareader") | "\(.at[0]),\(.at[1]) \(.size[0])x\(.size[1])"' | head -1)" ui.png`
     rồi **mở ảnh xem**, không dựa vào "process còn sống".
   - **Risk Tier**: Tier 1 (không đổi code).
2. Mở rộng harness render cho các component còn lại (`ReaderHeader`, popover style, toast)
   — cùng khuôn `tests-fe/tocDrawer.test.tsx`, không cần cài thêm gì.
3. Chế độ xem 2 trang cạnh nhau cho CBZ; `src/features/reader/comicView.ts` đã có
   `ComicFit`/`stepPage`/`canStep` để mở rộng.
4. Thêm token `--success`/`--danger` vào `src/index.css` rồi thay 32 class palette
   (`text-emerald-400`, `bg-rose-500`, …) đang rải trong 7 file TSX.
5. Gỡ 4 npm dep chết (`clsx`, `tailwind-merge`, `@tauri-apps/plugin-fs`, `@lezer/markdown`)
   — cần `pnpm remove` **ngoài sandbox**.

## Blockers

- **Không có bằng chứng UI runtime** — harness render không có DOM nên không kiểm được
  cuộn/bấm; agent cũng không tự điều khiển được app (wtype, hyprctl Lua, /dev/input,
  gdbus — chi tiết trong `docs/testing/smoke-test.md`). Cần người dùng chạy bước 1 và
  chụp màn hình.
- `~/Desktop` không tồn tại trên máy này (`xdg-user-dir DESKTOP` trả `/home/ka/`), nên
  bước smoke "export ra Desktop" phải kiểm bằng một thư mục thật bất kỳ.

## Prior handoff

`docs/handoff/2026-12-09-002800_handoff-md-toc-anchors-done.md`

## Suggested skills

- `ka-test` — bước 2 cần dựng test component (`vitest`) ngoài sandbox.
- `ka-fe` — nếu bước 1 phát hiện lỗi ở mục lục/`TocDrawer`.
- `ka-debug` — nếu mục lục EPUB hỏng (dùng chung `ReaderTocItem`).