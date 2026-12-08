# Roadmap — hoàn thiện Kareader

> Mục đích: biến "clean nhất" thành **điều kiện dừng đo được**. Không có DoD thì refactor là bắt cóc phạm vi vô hạn.
> Cập nhật: 2026-11-29 · nhánh `refactor/cleanup`

## 0. Định nghĩa "hoàn thiện" — 6 tiêu chí, kiểm bằng lệnh

| # | Tiêu chí | Lệnh kiểm | Hiện tại |
|---|---|---|---|
| 1 | Không file nguồn nào > 400 dòng | `find src src-tauri/src \( -name '*.rs' -o -name '*.ts' -o -name '*.tsx' \) \| xargs wc -l \| sort -rn \| head` | ✅ max 362 (`ReaderView.tsx`; `lib.rs` 346) |
| 2 | 4 luật L1–L4 xanh | `bash scripts/check-layers.sh` | ✅ chạy trong `pnpm build` và trong `verify.sh` |
| 3 | 0 warning | `cargo clippy --lib`, `tsc -b` | ✅ 0 clippy (`-D warnings`) / 0 tsc |
| 4 | `cargo test` ≥ 30 + smoke 5 bước xanh | `cargo test --lib` | ✅ **118 test** Rust + **39 test FE**; 5 bước UI vẫn cần mắt |
| 5 | 4 command nóng trả `AppError`, không `Result<_, String>` | `grep -n "Result<.*, String>" src-tauri/src/features` | ✅ 15 command ở biên giới trả `AppError`; 31 chữ ký `String` bên trong giữ có chủ ý |
| 6 | `invoke` chỉ tồn tại trong `src/shared/ipc.ts` | `bash scripts/check-layers.sh` | ✅ 0 chỗ ngoài `ipc.ts` |

Đạt 6/6 = xong. Mỗi nhát cắt phải làm xanh thêm ít nhất 1 tiêu chí, không được làm đỏ tiêu chí đã xanh.

## 1. Trạng thái hiện tại

| Khu vực | Dòng | Nhận xét |
|---|--:|---|
| `src-tauri/src/lib.rs` | **346** | 20 command + `run()` |
| `features/reader/` | ~1.700 | epub, cbz, pdf, pdf_outline, txt, markdown, assets — xong |
| `features/library/` | 241 | scan, import, meta, cover — xong |
| `features/sync/` | 121 | service |
| `shared/` | 290 | cache, pdf, sftp, html, formats |
| Frontend `src/**` | ~4.400 | tất cả file < 400, IPC có lớp, 9 feature hook |
| — `ReaderView.tsx` | 362 | mục lục cuộn tới anchor + đánh dấu mục đang đọc |
| — `App.tsx` | 339 | 0 `invoke` |
| — `KualInstallModal.tsx` | 317 | 3 màn hình trong 1 return |

**Kết luận:** cả hai phía đã qua refactor; không file nào quá 400 dòng, `invoke` chỉ nằm
trong `ipc.ts`. Khoản nợ còn lại là **test component**: 39 test FE đều là logic thuần,
chưa có test render nào, nên các luồng UI (mục lục cuộn, popover, toast) chỉ kiểm được
bằng mắt.

## 2. Việc còn lại — 4 nhóm

### Nhóm A — Đóng Rust (4 nhát)

| # | Việc | Giá trị | Rủi ro | Công | DoD riêng |
|---|---|---|---|--:|---|
| A1 | `features/kual/` + shell script 54 dòng ra `scripts/install_kual.sh` (dùng `include_str!`) | script review/soát được, hết template inline | thấp (có test zip) | 2h | `lib.rs` < 1.150 |
| A2 | `state.rs`: settings vào `tauri::State` | bỏ `load_settings()` khỏi 5 command → hết ghi config ẩn, test được, **mở khoá 3 perf item** | trung bình (chạm mọi command) | 3h | 0 warning clippy |
| A3 | ✅ `error.rs`: `AppError { code, message }` ở biên giới command | lỗi có kiểu; service bên trong vẫn dùng `String` (có chủ ý) | thấp | 1,5h | tiêu chí 5 |
| A4 | `settings.rs` + `fonts.rs` + dọn phần còn lại | `lib.rs` < 200 | thấp | 2h | tiêu chí 1 |

### Nhóm B — Frontend (6 nhát)

| # | Việc | Giá trị | Rủi ro | Công |
|---|---|---|---|--:|
| B1 | `shared/ipc.ts` (23 wrapper typed) + migrate `App.tsx` | **tiêu chí 6**, hợp đồng Rust↔UI nằm 1 chỗ | thấp (build bắt sai kiểu) | 3h |
| B2 | `features/settings/` (hook + modal) | tách khỏi App | thấp | 1,5h |
| B3 | `features/kual/` | tách khỏi App | thấp | 1h |
| B4 | `features/sync/` | tách khỏi App | thấp | 2h |
| B5 | `features/library/` | tách khỏi App | trung bình | 2h |
| B6 | `features/reader/` + `editor/` + `App` shell ≤150 | **tiêu chí 1** | trung bình | 3h |

### Nhóm C — Hiệu năng còn lại (cần A2 xong)

| # | Việc | Delta dự kiến | Rủi ro |
|---|---|---|---|
| C1 | Session cache EPUB/CBZ | ✅ 08/2026 — EPUB 2,8→1,3 ms (đo được; zip parse không phải nút thắt) | — |
| C2 | Custom protocol cho ảnh (`book://`) | ✅ 08/2026 — lật trang CBZ 21,8→0,26 ms; HTML 884 KB→248 B | ⚠️ cần 1 lần kiểm tay: ảnh có vẽ trong WebKitGTK |
| C3 | Disk index thư viện | cold start 59 ms → < 10 ms với 100 sách | thấp |

### Nhóm D — Hạ tầng (làm song song khi B bắt đầu)

| # | Việc | Chặn được |
|---|---|---|
| D1 | `scripts/check-layers.sh` (4 lệnh grep) gắn vào `pnpm build` | cấu trúc trôi |
| D2 | ✅ `scripts/verify.sh` + `.github/workflows/ci.yml` (gọi cùng một script) | hồi quy + lỗi nhúng frontend |
| D3 | ✅ `scripts/check-ipc-contract.py` (so tên command + tham số Rust ↔ `ipc.ts`) | lớp bug B1. `tauri-specta` hoãn: chỉ có bản RC 2.0.0-rc.29, cần ~2h migrate, và chỉ thêm kiểm tra **kiểu** so với linter này |
| D4 | Test FE thuần bằng `node --test --experimental-strip-types` | logic stats/toc/rescan |

## 3. Thứ tự và lý do

```
A1 → A2 → A3 → A4 → D1 → B1 → B2..B6 → C1 → C2 → D3 → D2 → C3
```

| Vì sao thứ tự này | |
|---|---|
| Rust trước | compiler + 23 test bắt lỗi → rủi ro thấp nhất, mỗi nhát là move-only |
| A2 trước C | 3 perf item đều cần `state.rs`; làm C trước = phải sửa 2 lần |
| B1 trước B2–B6 | `ipc.ts` là xương sống: tách feature mà vẫn để `invoke` rải rác thì feature vẫn dính nhau |
| D1 ngay khi B bắt đầu | thiếu nó thì FE trôi về hiện trạng trong 2 commit (tiền lệ: `src/core/**`) |
| D3 sau B | tauri-specta thay thế một phần `ipc.ts`; làm trước sẽ phải viết 2 lần |
| C cuối | sau A3 lỗi đã có kiểu, sửa perf không phải đoán lỗi |

## 4. Cái **không** làm (YAGNI — đã cân nhắc và loại)

| Không làm | Lý do |
|---|---|
| Cargo workspace nhiều crate | 2.700 dòng Rust; crate hoá chỉ thêm thời gian build |
| `AppKernel` / DI container / service locator | đã thử ở `8cc8c6a`, chưa từng được nối dây |
| Registry cho 1 implementation | seam giả; bảng dữ liệu khai báo rẻ hơn |
| Event bus giữa feature | chưa có nhu cầu; `app/` đủ |
| i18n | 1 người dùng; đổi thành `strings.ts` khi cần |
| Mobile build | shellout Linux (`pdftoppm`, `pdfinfo`, `fc-list`) chặn trước — xem audit mục 6 |
| Viết lại từ đầu | không có one-way door nào |

## 5. Điểm dừng

| Mốc | Trạng thái đạt được |
|---|---|
| Sau A | Rust sạch: `lib.rs` < 200, mọi file < 400, `AppError`, state, 0 warning |
| Sau B | 6/6 tiêu chí, ~4.500 dòng, FE có lớp, test được |
| Sau C1+C2 | Hiệu năng ở mức "không còn nút thắt rõ ràng" |
| C3, D4 | Tuỳ chọn — chỉ làm khi thấy đau |

**Khuyến nghị dừng ở sau B + C1 + C2.** Phần còn lại là tối ưu biên, không phải nợ.
