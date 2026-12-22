#!/usr/bin/env bash
# Phase 0 真机自动采集（可选）：冷启动 / PSS / 帧信息。需 adb 已连接。
# 用法：./scripts/phase0_metrics.sh [输出目录]
set -u
OUT="${1:-phase0-metrics-$(date +%Y%m%d-%H%M%S)}"
PKG="com.xingyue.phase0"
ACT="android.app.NativeActivity"
mkdir -p "$OUT"

if ! command -v adb >/dev/null 2>&1; then
  echo "未找到 adb，请把 Android platform-tools 加入 PATH；没有 adb 可跳过本脚本，直接按清单截图验收。" >&2
  exit 1
fi
adb wait-for-device
{
  echo "== device =="; adb shell getprop ro.product.model; adb shell getprop ro.build.version.release; adb shell getprop ro.build.version.sdk; adb shell wm size; adb shell wm density
  echo "== package =="; adb shell dumpsys package "$PKG" | grep -E "versionName|versionCode|path=" | head -8
} > "$OUT/device.txt" 2>&1

echo "[1/3] 冷启动（3 次，到首帧）..."
: > "$OUT/cold-start.txt"
for i in 1 2 3; do
  adb shell am force-stop "$PKG"
  sleep 1
  adb shell am start -W -n "$PKG/$ACT" >> "$OUT/cold-start.txt" 2>&1
  sleep 2
done

echo "[2/3] 内存 PSS（请先在手机上停留在测试页）..."
{
  echo "== dumpsys meminfo =="
  adb shell dumpsys meminfo "$PKG" | grep -E "TOTAL PSS|TOTAL RSS|Native Heap|Graphics" | head -10
  PID="$(adb shell pidof "$PKG" | tr -d '\r')"
  if [ -n "$PID" ]; then
    echo "== /proc/$PID/status =="
    adb shell cat "/proc/$PID/status" | grep -E "VmRSS|VmHWM|Threads"
  fi
} > "$OUT/meminfo.txt" 2>&1

echo "[3/3] 帧信息与日志（可先在阅读页翻几次页）..."
adb shell dumpsys gfxinfo "$PKG" > "$OUT/gfxinfo.txt" 2>&1
adb logcat -d -t 800 > "$OUT/logcat-tail.txt" 2>&1
echo "完成，输出在 $OUT/（把整个目录打包发回即可）"
