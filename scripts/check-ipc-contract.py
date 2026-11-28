#!/usr/bin/env python3
"""Kiểm hợp đồng IPC giữa Rust và frontend.

Vì sao cần: Tauri nhận tham số theo **tên khoá JSON**, không theo vị trí. Gõ sai
một tên (`outputFile` thay vì `savePath`) thì Rust nhận `None`, app vẫn "thành
công" mà ghi sai chỗ — đúng bug B1 trong docs/audit. TypeScript không bắt được
vì phía TS chỉ thấy một object không ràng buộc với Rust.

Script này đọc:
  - `#[tauri::command]` trong src-tauri/src/**.rs  -> tên command + tham số
  - `invoke(...)` trong src/shared/ipc.ts          -> tên command + khoá JSON
rồi so sánh sau khi đổi snake_case <-> camelCase.

Bắt được: command bị đổi tên, tham số thừa/thiếu, sai chính tả khoá.
KHÔNG bắt được: sai kiểu (number vs string). Muốn bắt kiểu thì cần codegen
(tauri-specta) — xem docs/roadmap.md.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Tham số do Tauri tự bơm, không đến từ JS.
INJECTED = ("state", "app", "window", "webview", "app_handle")


def rust_commands() -> dict[str, set[str]]:
    """Tên command -> tập tham số (snake_case)."""
    commands: dict[str, set[str]] = {}
    for path in (ROOT / "src-tauri" / "src").rglob("*.rs"):
        if "/tests/" in str(path) or path.name == "tests.rs":
            continue
        text = path.read_text(encoding="utf-8")
        for m in re.finditer(r"#\[tauri::command[^\]]*\]", text):
            rest = text[m.end():]
            fn = re.search(r"\b(?:async\s+)?fn\s+(\w+)\s*(?:<[^>]*>)?\s*\(", rest)
            if not fn:
                continue
            name = fn.group(1)
            start = m.end() + fn.end()
            depth, i = 1, start
            while i < len(text) and depth:
                if text[i] == "(":
                    depth += 1
                elif text[i] == ")":
                    depth -= 1
                i += 1
            params = text[start:i - 1]
            args: set[str] = set()
            depth = 0
            current = ""
            for ch in params:
                if ch in "<([{":
                    depth += 1
                elif ch in ">)]}":
                    depth -= 1
                if ch == "," and depth == 0:
                    args.add(current)
                    current = ""
                else:
                    current += ch
            args.add(current)
            names: set[str] = set()
            for arg in args:
                arg = arg.strip()
                if not arg:
                    continue
                pm = re.match(r"(\w+)\s*:", arg)
                if not pm:
                    continue
                if pm.group(1) in INJECTED:
                    continue
                names.add(pm.group(1))
            commands[name] = names
    return commands


def ts_calls() -> dict[str, set[str]]:
    """Tên command -> tập khoá JSON trong ipc.ts."""
    text = (ROOT / "src" / "shared" / "ipc.ts").read_text(encoding="utf-8")
    calls: dict[str, set[str]] = {}
    for m in re.finditer(r"invoke(?:<[^>]*>)?\(\s*'([\w]+)'\s*", text):
        name = m.group(1)
        rest = text[m.end():]
        keys: set[str] = set()
        if rest.startswith(","):
            rest = rest[1:].lstrip()
            if rest.startswith("{"):
                depth, i = 0, 0
                while i < len(rest):
                    if rest[i] == "{":
                        depth += 1
                    elif rest[i] == "}":
                        depth -= 1
                        if depth == 0:
                            break
                    i += 1
                body = rest[1:i]
                depth = 0
                current = ""
                parts = []
                for ch in body:
                    if ch in "([{":
                        depth += 1
                    elif ch in ")]}":
                        depth -= 1
                    if ch == "," and depth == 0:
                        parts.append(current)
                        current = ""
                    else:
                        current += ch
                parts.append(current)
                for part in parts:
                    part = part.strip()
                    if not part:
                        continue
                    km = re.match(r"(\w+)", part)
                    if km:
                        keys.add(km.group(1))
        calls[name] = keys
    return calls


def camel(snake: str) -> str:
    head, *tail = snake.split("_")
    return head + "".join(p.capitalize() for p in tail)


def main() -> int:
    rust = rust_commands()
    ts = ts_calls()

    problems: list[str] = []

    missing_in_ts = sorted(set(rust) - set(ts))
    for name in missing_in_ts:
        problems.append(f"Rust có command '{name}' nhưng ipc.ts không gọi tới")

    unknown = sorted(set(ts) - set(rust))
    for name in unknown:
        problems.append(f"ipc.ts gọi '{name}' nhưng Rust không có command đó")

    for name in sorted(set(rust) & set(ts)):
        expected = {camel(a) for a in rust[name]}
        actual = ts[name]
        for key in sorted(expected - actual):
            problems.append(f"'{name}': Rust cần tham số '{key}' nhưng ipc.ts không gửi")
        for key in sorted(actual - expected):
            problems.append(f"'{name}': ipc.ts gửi '{key}' nhưng Rust không có tham số này")

    if problems:
        print("IPC CONTRACT: FAIL")
        for p in problems:
            print(f"  - {p}")
        return 1

    print(f"IPC CONTRACT: OK ({len(rust)} command, {sum(len(v) for v in rust.values())} tham số)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
