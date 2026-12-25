#!/usr/bin/env bash
# 星阅 Linux 桌面端构建脚本：编译原生 release 并打包到 dist/
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
REPO_DIR="$(cd "$APP_DIR/../.." && pwd)"
cd "$APP_DIR"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
VERSION="$(grep -m1 '^version' Cargo.toml | sed -E 's/^version *= *"([^"]+)".*/\1/')"
cargo build --release --bin xingyue
OUT="$REPO_DIR/dist"
mkdir -p "$OUT"
STAGE="$OUT/starread-linux-x64"
rm -rf "$STAGE" && mkdir -p "$STAGE"
cp -f target/release/xingyue "$STAGE/xingyue"
cp -f WINDOWS.md "$STAGE/使用说明.md"
TAR="$OUT/星阅Desktop-v${VERSION}-linux-x64.tar.gz"
tar -C "$OUT" -czf "$TAR" starread-linux-x64
sha256sum "$TAR" | sed "s#  $OUT/#  #" > "$TAR.sha256"
ls -lh "$TAR" "$TAR.sha256"
