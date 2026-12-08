#!/usr/bin/env bash
# Một định nghĩa duy nhất của "đạt" cho repo này.
# Dùng ở máy:   ./scripts/verify.sh          (nhanh, ~10 s)
#               ./scripts/verify.sh --full   (thêm release build, ~1-2 phút)
# CI gọi đúng script này để CI và máy không bao giờ lệch lệnh.
set -uo pipefail
cd "$(dirname "$0")/.."

# Trong sandbox, registry cargo thật là read-only nên cargo không cập nhật được
# index (ammonia). Nếu workspace có bản sao registry riêng (gitignored) thì dùng.
# CI không có thư mục này nên hành vi ở CI không đổi.
# Ưu tiên bản sao trong workspace nếu có: môi trường này set CARGO_HOME mặc định
# vào một đường dẫn read-only, nên chỉ kiểm tra "có .cargo-home" là đủ.
if [ -d "$PWD/.cargo-home" ]; then
  export CARGO_HOME="$PWD/.cargo-home"
fi

FULL=0
[ "${1:-}" = "--full" ] && FULL=1

fail=0
run() { # $1 = tên bước, phần còn lại = lệnh
  local name="$1"; shift
  printf '\n=== %s ===\n' "$name"
  if "$@"; then
    printf -- '--- OK: %s\n' "$name"
  else
    printf -- '--- FAIL: %s\n' "$name"
    fail=1
  fi
}

# 1. Bốn luật kiến trúc (L1-L4) — docs/architecture/LEARNING-MAP.md
run "Luật kiến trúc L1-L4" bash scripts/check-layers.sh

# 2. Bản build release phải nhúng frontend. Thiếu feature này thì binary tải
#    devUrl (localhost:1420) và cửa sổ chỉ hiện "Connection refused" — đã xảy ra
#    thật, và 31 test Rust không phát hiện được vì chúng không mở webview.
printf '\n=== Cấu hình build release ===\n'
if grep -q 'custom-protocol = \["tauri/custom-protocol"\]' src-tauri/Cargo.toml; then
  printf -- '--- OK: Cargo.toml có feature custom-protocol\n'
else
  printf -- '--- FAIL: thiếu [features] custom-protocol trong src-tauri/Cargo.toml\n'
  fail=1
fi

# 3. Hợp đồng IPC: tên command + tên tham số giữa Rust và ipc.ts.
#    Bắt lớp bug B1 (outputFile vs savePath) mà tsc không thấy.
run "Hợp đồng IPC Rust <-> TS" python3 scripts/check-ipc-contract.py

# 4. Frontend
run "TypeScript" npx tsc -b --force
run "Frontend build" npx vite build

# 4b. Logic frontend thuần (không cần bundler/DOM).
#     .tsx bị loại khỏi lượt này: node không đọc được JSX (lượt 4c lo).
run "Frontend logic tests" node --test --experimental-strip-types tests-fe/*.test.ts

# 4c. Component render (react-dom/server + esbuild có sẵn, không cần cài thêm).
#     Bắt được lớp lỗi mà test logic không thấy: hàm chọn đúng nhưng component
#     không dùng kết quả đó.
run "Frontend component tests" \
  node --test --experimental-strip-types --import ./tests-fe/_tsx-register.mjs tests-fe/*.test.tsx

# 5. Rust
run "Rust tests" cargo test --manifest-path src-tauri/Cargo.toml --lib
run "Clippy (-D warnings)" cargo clippy --manifest-path src-tauri/Cargo.toml --lib -- -D warnings

# 6. Bản release thật (tuỳ chọn) — chậm nhưng bắt được lỗi nhúng frontend
if [ "$FULL" -eq 1 ]; then
  run "Release build (nhúng frontend)" \
    cargo build --release --features custom-protocol --manifest-path src-tauri/Cargo.toml
fi

if [ "$fail" -ne 0 ]; then
  printf '\nVERIFY: FAIL\n'
  exit 1
fi
printf '\nVERIFY: OK\n'
