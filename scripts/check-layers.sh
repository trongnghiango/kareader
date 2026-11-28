#!/usr/bin/env bash
# Kiểm 4 luật kiến trúc trong docs/architecture/LEARNING-MAP.md.
# Chạy: pnpm check:layers  (cũng được gọi tự động trong `pnpm build`).
# Exit 1 nếu có vi phạm — để cấu trúc không trôi về hiện trạng cũ.
set -uo pipefail
cd "$(dirname "$0")/.."

fail=0

report() { # $1 = tên luật, $2 = mô tả, $3 = output vi phạm
  if [ -n "$3" ]; then
    printf '✗ %s — %s\n%s\n\n' "$1" "$2" "$3"
    fail=1
  else
    printf '✓ %s — %s\n' "$1" "$2"
  fi
}

# L1: chỉ biên giới IPC được gọi invoke.
viol=$(grep -rn 'invoke[<(]' src --include='*.ts' --include='*.tsx' 2>/dev/null \
  | grep -v '^src/shared/ipc.ts:' || true)
report L1 "chỉ src/shared/ipc.ts được gọi invoke" "$viol"

# L2: feature Rust không import feature khác.
viol=""
for dir in src-tauri/src/features/*/; do
  name=$(basename "$dir")
  hits=$(grep -rn 'features::' "$dir" 2>/dev/null | grep -v "features::$name" || true)
  [ -n "$hits" ] && viol="${viol}${hits}\n"
done
report L2 "feature không import feature khác" "$(printf '%b' "$viol" | sed '/^$/d')"

# L3: shared/ không được biết feature.
viol=$(grep -rn 'features::' src-tauri/src/shared 2>/dev/null || true)
report L3 "shared/ không import feature" "$viol"

# L4: service.rs không spawn subprocess, không biết Tauri.
# (fs được phép: thư viện sách vốn là filesystem.)
viol=$(grep -rln 'Command::new\|tauri::' src-tauri/src/features/*/service.rs 2>/dev/null \
  | while read -r f; do grep -n 'Command::new\|tauri::' "$f"; done || true)
report L4 "service.rs không spawn subprocess / không biết Tauri" "$viol"

if [ "$fail" -ne 0 ]; then
  printf 'LAYERS: FAIL\n'
  exit 1
fi
printf 'LAYERS: OK\n'
