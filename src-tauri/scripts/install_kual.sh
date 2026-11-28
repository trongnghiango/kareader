#!/bin/sh
# Script cài KUAL extension, chạy trên Kindle qua `ssh sh -c '<script>'`.
# __FOLDER__ và __PRESERVE__ được thay ở phía Rust TRƯỚC khi gửi đi;
# __FOLDER__ đã được validate [A-Za-z0-9_-] trước khi thay (xem installer.rs).
# Chạy tay để kiểm tra cú pháp: sh -n src-tauri/scripts/install_kual.sh
set -e
EXTDIR="/mnt/us/extensions/__FOLDER__"
BACKUP_DIR="/tmp/kual_backup_$$"
TEMP_UNPACK="/tmp/kual_unpack_$$"
ZIP_FILE="/tmp/kual_upload.zip"

cleanup() {
    rm -rf "$TEMP_UNPACK" "$BACKUP_DIR" "$ZIP_FILE" 2>/dev/null || true
}
trap cleanup EXIT

if [ "__PRESERVE__" = "1" ] && [ -d "$EXTDIR" ]; then
    mkdir -p "$BACKUP_DIR"
    if [ -d "$EXTDIR/data" ]; then
        mkdir -p "$BACKUP_DIR/data"
        cp -f "$EXTDIR"/data/*.db "$BACKUP_DIR/data/" 2>/dev/null || true
        cp -f "$EXTDIR"/data/*.sqlite* "$BACKUP_DIR/data/" 2>/dev/null || true
    fi
    cp -f "$EXTDIR"/*.db "$BACKUP_DIR/" 2>/dev/null || true
fi

mkdir -p "$TEMP_UNPACK"
unzip -o -q "$ZIP_FILE" -d "$TEMP_UNPACK"

# Clean old extension directory to purge obsolete/orphaned files
rm -rf "$EXTDIR"
mkdir -p "$EXTDIR"
if [ -d "$TEMP_UNPACK/extensions/__FOLDER__" ]; then
    cp -rf "$TEMP_UNPACK/extensions/__FOLDER__/." "$EXTDIR/"
elif [ -d "$TEMP_UNPACK/__FOLDER__" ]; then
    cp -rf "$TEMP_UNPACK/__FOLDER__/." "$EXTDIR/"
else
    cp -rf "$TEMP_UNPACK/." "$EXTDIR/"
fi

if [ "__PRESERVE__" = "1" ] && [ -d "$BACKUP_DIR" ]; then
    cp -rf "$BACKUP_DIR/." "$EXTDIR/" 2>/dev/null || true
fi

chmod -R 755 "$EXTDIR" 2>/dev/null || true
if [ -d "$EXTDIR/bin" ]; then
    chmod +x "$EXTDIR/bin/"* 2>/dev/null || true
fi

sync

echo "KUAL_INSTALL_SUCCESS"
