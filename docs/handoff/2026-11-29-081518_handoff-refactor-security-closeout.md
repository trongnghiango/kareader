# Handoff: Kareader — after the feature-first refactor + security hardening

## Focus

Bàn giao trạng thái repo sau một đợt refactor lớn (29 nhát cắt): tách kiến trúc
feature-first cả hai phía, bỏ dead code, tối ưu hiệu năng đo được, vá nhóm bảo mật,
thêm gate tự động. Session mới tiếp nhận để (a) chạy kiểm thủ công phần UI mà máy
không kiểm được, (b) chọn việc tiếp theo trong danh sách tuỳ chọn.

## Handoff reason

`phase-complete` — toàn bộ 6 tiêu chí Definition of Done đã xanh, gate xanh, `main`
đã push và đồng bộ với `origin/main`. Việc còn lại là kiểm thủ công và các mở rộng
tuỳ chọn, không phải nợ kỹ thuật.

## Repo state

- **Branch**: `main`
- **HEAD**: `f7ec08c` — `refactor(tauri): shrink lib.rs back under 400 with a run_blocking helper`
- **origin/main**: `f7ec08c` (đã push, không còn commit treo)
- **Working tree**: sạch (`git status --short` rỗng)
- **Lưu ý lịch sử**: hash của các commit trong đợt refactor khác với hash mà session
  trước đã tạo (ví dụ `021442d` → nay là `f7ec08c`). Nội dung không đổi
  (`git diff 021442d..HEAD` rỗng). Nếu thấy tài liệu cũ nhắc hash khác, đối chiếu theo
  commit message chứ không theo hash.

## State

Repo đã ở trạng thái "clean" theo định nghĩa đo được: không file nguồn nào quá 400
dòng (lớn nhất `src-tauri/src/lib.rs` 382), 4 luật kiến trúc L1–L4 được enforce trong
`pnpm build`, 46 test Rust + 12 test logic frontend, clippy `-D warnings` sạch, và
một gate 9 bước (`scripts/verify.sh`) mà CI gọi đúng script đó. Nhóm bảo mật của
audit đã đóng: sanitize HTML + CSP chặt + bỏ `tauri-plugin-fs` + host key TOFU +
mật khẩu tách `secrets.json` 0600 + chặn gửi file ngoài thư viện. Điều **chưa** làm:
kiểm thủ công UI (IME tiếng Việt, tab Thư viện, reader, export) — xem Next steps.

## Verification

Lần chạy cuối (2026-11-29 08:15, trên `main`): **PASS toàn bộ**.

```bash
cd /home/ka/Repos/github.com/trongnghiango/omawrite-reader
pnpm verify          # ~15 s: L1-L4, Cargo feature, hợp đồng IPC, tsc, vite, 12 test FE, 46 test Rust, clippy
pnpm verify:full     # thêm release build (~1-2 phút) — bắt lỗi "binary không nhúng frontend"
```

Kết quả: `VERIFY: OK`, `IPC CONTRACT: OK (16 command, 39 tham số)`, `46 passed`,
`ℹ pass 12`, clippy 0 warning.

Một điều bắt buộc khi build tay:
`cargo build --release --features custom-protocol`. Thiếu feature này binary tải
`devUrl` (`localhost:1420`) và cửa sổ chỉ hiện `Connection refused` — lỗi này đã xảy
ra thật và 46 test Rust **không** bắt được (chúng không mở webview).

## Constraints

- **Không** đổi hợp đồng IPC mà không chạy `pnpm verify` (script `check-ipc-contract.py`
  so tên command + tham số Rust ↔ `src/shared/ipc.ts`).
- **Không** để tồn tại 2 đường song song cho cùng một việc quá 1 commit — đây chính là
  thứ đã giết lần refactor trước (`src/core/**` sống song song 5 ngày rồi mục).
- **Không** hardcode màu mới trong TSX: dùng token (`bg-bg`, `text-fg`, `border-accent/30`).
  Ngoại lệ có chủ ý: `src/features/reader/theme.ts` (4 palette đọc sách) và
  `src/components/editor/extensions/theme.ts` (màu syntax CodeMirror).
- **Không** thêm dependency frontend qua `pnpm add` trong môi trường sandbox
  (store read-only); test FE dùng `node --test --experimental-strip-types`.
- `CARGO_HOME` trong sandbox phải trỏ `./.cargo-home` (registry thật read-only).
  `verify.sh` tự làm việc này nếu thư mục tồn tại; CI không có nó nên không ảnh hưởng.

## Risk context

Risk tier: **Tier 2** — đã refactor toàn diện tầng Editor/Reader và tầng IPC; thay đổi
không thể revert từng phần nhỏ nếu không dùng `git revert -m 1 20ed88f` (merge commit)
hoặc revert theo commit đơn lẻ. Không có schema DB, không có dữ liệu người dùng bị
di trú ngoài việc tách mật khẩu SSH sang `secrets.json`.

## Artifacts

| Loại | Đường dẫn |
|---|---|
| Audit gốc (26/11) | `docs/audit/2026-11-26-codebase-audit.md` |
| Audit lại + scorecard (29/11) | `docs/audit/2026-11-29-recheck.md` |
| Spec kiến trúc + 4 luật + 6 bài tập | `docs/architecture/LEARNING-MAP.md` |
| Roadmap + Definition of Done | `docs/roadmap.md` |
| Checklist smoke test tay (14 bước) | `docs/testing/smoke-test.md` |
| Gate | `scripts/verify.sh`, `scripts/check-layers.sh`, `scripts/check-ipc-contract.py` |
| CI | `.github/workflows/ci.yml` |
| Merge commit của đợt refactor | `20ed88f` |

## Decisions

Không có `.agents/memory/decisions.json` trong repo; các quyết định dưới đây được
ghi lại trong commit message + tài liệu:

1. **Không dùng "full clean architecture"** (DI container, microkernel, registry cho 1
   impl). Bằng chứng: `src/core/**` 885 dòng từng được dựng ở `8cc8c6a` và không bao
   giờ được nối dây; chính commit đó làm `App.tsx` tăng 84 dòng. Chọn feature-first
   2 tầng (command → service → adapter) + `shared/`.
2. **`tauri-specta` bị hoãn**: chỉ có bản `2.0.0-rc.29`, cần ~2h migrate, và chỉ thêm
   kiểm tra *kiểu* so với linter hiện có. Thay bằng `scripts/check-ipc-contract.py`.
3. **A3 (`AppError`) chỉ làm ở biên giới command.** 42 chữ ký `Result<_, String>` bên
   trong service giữ nguyên — đổi chúng chỉ thay đổi nội bộ, không ai thấy lợi ích.
4. **Theme**: 3 tông Omarchy không cấp (`fg-strong`, `fg-dim`, `accent-hover`) suy ra
   bằng `color-mix` ⇒ giá trị mặc định lệch vài % so với hex cũ, đổi lấy việc chúng
   đi theo theme.
5. **Index thư viện** (C3) có giới hạn 8 MB: vượt thì không ghi và log, vì entry chứa
   cover data URL. Bỏ giới hạn cần cache cover ra file riêng.

## Next steps

1. **Kiểm thủ công 5 bước** trong `docs/testing/smoke-test.md` (máy không làm được):
   gõ tiếng Việt Fcitx5 trong editor · mở tab Thư viện (F2) · mở EPUB/CBZ/PDF trong
   reader (ảnh `book://`, chuyển chương) · Export EPUB ra Desktop (bug B1 cũ) ·
   `ls -l ~/.config/kareader/` phải là `-rw-------` sau khi chạy app ngoài sandbox.
2. Nếu có bước đỏ: sửa trước mọi việc khác. Gate hiện **không** phủ UI runtime.
3. Tuỳ chọn, xếp theo giá trị/công:
   - Theme cho CodeMirror (markdown highlight vẫn dùng palette riêng) — ~1h.
   - `i18n`: string tiếng Việt đang rải trong JSX — ~4h.
   - Mobile build: hiện bị chặn bởi shellout Linux (`pdftoppm`, `pdfinfo`, `fc-list`).
   - 4 npm dep không dùng (`clsx`, `tailwind-merge`, `@tauri-apps/plugin-fs`,
     `@lezer/markdown`): cần `pnpm remove` ngoài sandbox.

## Blockers

- **Không có blocker kỹ thuật.**
- Lỗi SSH config của máy (`/etc/ssh/ssh_config.d/20-omarchy-keepalive.conf` thuộc
  `nobody:nobody`) đã được xử lý trong lúc session trước kết thúc — `main` đã push
  thành công. Nếu push lại fail với `Bad owner or permissions`, chạy
  `sudo chown root:root /etc/ssh/ssh_config.d/*.conf` rồi `sudo chmod 644` các file đó.
- Chưa xác nhận được `~/.config/kareader/*` đã về `0600` trên máy thật (home read-only
  trong sandbox). Unit test đã chứng minh hàm `restrict_permissions` cho ra `0600`.

## Prior handoff

`docs/handoff/2026-10-28-141600_handoff-kual-extension-installer.md`
(đang là nội dung của `latest.md` trước khi ghi file này).

## Suggested skills

| Skill | Vì sao |
|---|---|
| `ka-test` | Bước 1 là kiểm thủ công; skill này giúp biến các bước tay thành test có thể chạy lại (nếu muốn đi xa hơn) |
| `ka-debug` | Nếu một bước smoke đỏ, cần tái hiện trước khi sửa thay vì đoán |
| `ka-fe` | Nếu tiếp tục các mục tuỳ chọn phía frontend (theme CodeMirror, i18n) |
