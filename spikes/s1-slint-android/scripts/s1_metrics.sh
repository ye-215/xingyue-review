#!/usr/bin/env bash
# S1 真机自动采集：冷启动 / PSS / 帧耗时（可选，需 adb 已连接）
# 用法：./s1_metrics.sh [输出目录]
set -u
OUT="${1:-s1-metrics-$(date +%Y%m%d-%H%M%S)}"
PKG="com.xingyue.s1"
ACT="android.app.NativeActivity"
mkdir -p "$OUT"

if ! command -v adb >/dev/null 2>&1; then
  echo "未找到 adb，请把 Android platform-tools 加入 PATH" >&2
  exit 1
fi
adb wait-for-device
{
  echo "== device =="; adb shell getprop ro.product.model; adb shell getprop ro.build.version.release; adb shell getprop ro.build.version.sdk; adb shell wm size; adb shell wm density
  echo "== package =="; adb shell dumpsys package "$PKG" | grep -E "versionName|versionCode|path=" | head -8
} > "$OUT/device.txt" 2>&1

echo "[1/4] 冷启动（3 次）..."
: > "$OUT/cold-start.txt"
for i in 1 2 3; do
  adb shell am force-stop "$PKG"
  sleep 1
  adb shell am start -W -n "$PKG/$ACT" >> "$OUT/cold-start.txt" 2>&1
  sleep 2
done

echo "[2/4] 内存 PSS..."
{
  echo "== dumpsys meminfo =="
  adb shell dumpsys meminfo "$PKG" | grep -E "TOTAL PSS|TOTAL RSS|Native Heap|Graphics" | head -10
  PID="$(adb shell pidof "$PKG" | tr -d '\r')"
  if [ -n "$PID" ]; then
    echo "== /proc/$PID/status =="
    adb shell cat "/proc/$PID/status" | grep -E "VmRSS|VmHWM|Threads"
  fi
} > "$OUT/meminfo.txt" 2>&1

echo "[3/4] 帧耗时（gfxinfo，需先在阅读页手动翻 50 次）..."
adb shell dumpsys gfxinfo "$PKG" reset >/dev/null 2>&1 || true
echo "请在手机上翻页 50 次，完成后按回车继续..."
read -r _
adb shell dumpsys gfxinfo "$PKG" framestats > "$OUT/framestats.txt" 2>&1
adb shell dumpsys gfxinfo "$PKG" > "$OUT/gfxinfo.txt" 2>&1

echo "[4/4] 日志..."
adb logcat -d -t 500 > "$OUT/logcat-tail.txt" 2>&1
echo "完成，输出在 $OUT/（请把整个目录打包发回）"
