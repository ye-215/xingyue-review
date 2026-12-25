#!/usr/bin/env bash
# 星阅 Android Alpha 构建脚本（Phase 1a T20）
# 用法：bash apps/android/scripts/build-alpha.sh
# 产物：dist/星阅Alpha-v<版本>-arm64.apk + .sha256 + .info.txt
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
REPO_DIR="$(cd "$APP_DIR/../.." && pwd)"
cd "$APP_DIR"

# ---- 环境（可用外部变量覆盖）----
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export JAVA_HOME="${JAVA_HOME:-/home/user/android-build/jdk/jdk-17.0.12+7}"
export ANDROID_HOME="${ANDROID_HOME:-/home/user/android-build/sdk}"
export ANDROID_NDK_ROOT="${ANDROID_NDK_ROOT:-$ANDROID_HOME/ndk/android-ndk-r30}"
TRIPLE="$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64"
export LIBCLANG_PATH="$TRIPLE/lib"
export CC_aarch64_linux_android="$TRIPLE/bin/aarch64-linux-android26-clang"
export AR_aarch64_linux_android="$TRIPLE/bin/llvm-ar"
export BINDGEN_EXTRA_CLANG_ARGS="--target=aarch64-linux-android26 --sysroot=$TRIPLE/sysroot -isystem $TRIPLE/lib/clang/21/include"
export CARGO_APK_RELEASE_KEYSTORE="${CARGO_APK_RELEASE_KEYSTORE:-$HOME/.android/debug.keystore}"
export CARGO_APK_RELEASE_KEYSTORE_PASSWORD="${CARGO_APK_RELEASE_KEYSTORE_PASSWORD:-android}"
unset CARGO_NET_OFFLINE || true

for p in "$JAVA_HOME/bin/java" "$ANDROID_HOME" "$ANDROID_NDK_ROOT" "$TRIPLE/bin/llvm-ar" "$CARGO_APK_RELEASE_KEYSTORE"; do
  [ -e "$p" ] || { echo "缺少构建依赖：$p" >&2; exit 1; }
done

BUILD_TOOLS_DIR="$ANDROID_HOME/build-tools/$(ls "$ANDROID_HOME/build-tools" | sort -V | tail -1)"
APKSIGNER="$BUILD_TOOLS_DIR/apksigner"
AAPT2="$BUILD_TOOLS_DIR/aapt2"
[ -x "$APKSIGNER" ] || { echo "缺少 apksigner：$APKSIGNER" >&2; exit 1; }
[ -x "$AAPT2" ] || { echo "缺少 aapt2：$AAPT2" >&2; exit 1; }

VERSION="$(grep -m1 '^version' Cargo.toml | sed -E 's/^version *= *"([^"]+)".*/\1/')"
[ -n "$VERSION" ] || { echo "无法读取版本号" >&2; exit 1; }

echo "==> 构建 星阅 Android Alpha v$VERSION (aarch64-linux-android, release)"
cargo apk2 build --target aarch64-linux-android --lib --release

RAW_APK="$APP_DIR/target/release/apk/xingyue_android.apk"
[ -f "$RAW_APK" ] || { echo "未找到构建产物：$RAW_APK" >&2; exit 1; }

OUT_DIR="$REPO_DIR/dist"
mkdir -p "$OUT_DIR"
ARTIFACT="$OUT_DIR/星阅Alpha-v${VERSION}-arm64.apk"
cp -f "$RAW_APK" "$ARTIFACT"

"$APKSIGNER" verify --verbose --print-certs "$ARTIFACT" > /tmp/xingyue-apksigner.txt
grep -q "Verifies" /tmp/xingyue-apksigner.txt || { echo "APK 签名校验失败" >&2; cat /tmp/xingyue-apksigner.txt; exit 1; }

SIZE=$(stat -c%s "$ARTIFACT")
LIMIT=$((25 * 1024 * 1024))
if [ "$SIZE" -gt "$LIMIT" ]; then
  echo "APK 体积 $SIZE 字节超过 25MiB 目标（$LIMIT）" >&2
  exit 1
fi

SHA=$(sha256sum "$ARTIFACT" | awk '{print $1}')
printf '%s  %s\n' "$SHA" "$(basename "$ARTIFACT")" > "$ARTIFACT.sha256"
"$AAPT2" dump badging "$ARTIFACT" > /tmp/xingyue-badging.txt
PKG_LINE=$(grep -m1 '^package:' /tmp/xingyue-badging.txt || true)
SDK_LINE=$(grep -m1 '^sdkVersion:' /tmp/xingyue-badging.txt || true)
TARGET_LINE=$(grep -m1 '^targetSdkVersion:' /tmp/xingyue-badging.txt || true)
APP_LINE=$(grep -m1 '^application:' /tmp/xingyue-badging.txt || true)
LAUNCH_LINE=$(grep -m1 '^launchable-activity:' /tmp/xingyue-badging.txt || true)
NATIVE_LINES=$(grep '^native-code:' /tmp/xingyue-badging.txt || true)
CERT_LINE=$(grep -m1 'Signer #1 certificate DN:' /tmp/xingyue-apksigner.txt || true)

cat > "$ARTIFACT.info.txt" <<INFO
星阅 Android Alpha 构建信息
artifact: $(basename "$ARTIFACT")
version: $VERSION
built_at_utc: $(date -u +%Y-%m-%dT%H:%M:%SZ)
size_bytes: $SIZE
size_mib: $(awk -v s="$SIZE" 'BEGIN{printf "%.2f", s/1048576}')
sha256: $SHA
$PKG_LINE
$SDK_LINE
$TARGET_LINE
$APP_LINE
$LAUNCH_LINE
$NATIVE_LINES
$CERT_LINE
INFO

echo "==> 产物：$ARTIFACT"
echo "    大小：$SIZE 字节（$(awk -v s="$SIZE" 'BEGIN{printf "%.2f", s/1048576}') MiB，上限 25 MiB）"
echo "    sha256：$SHA"
cat "$ARTIFACT.info.txt"
