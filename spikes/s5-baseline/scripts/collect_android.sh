#!/usr/bin/env bash
# S5 Android 真机采集（需 adb 连接红米 K40；默认 30 次冷启动 + 30 分钟 PSS 采样 + gfxinfo）
# 用法：adb 连接后执行：bash spikes/s5-baseline/scripts/collect_android.sh [输出目录] [内存采样分钟=30]
set -u
OUT="${1:-s5-android-$(date +%Y%m%d-%H%M%S)}"
MIN="${2:-30}"
PKG="com.xingyue.phase0"; ACT="android.app.NativeActivity"
command -v adb >/dev/null || { echo "未找到 adb" >&2; exit 1; }
mkdir -p "$OUT"
adb wait-for-device
{
  echo "model=$(adb shell getprop ro.product.model | tr -d '\r')"
  echo "android=$(adb shell getprop ro.build.version.release | tr -d '\r')"
  echo "sdk=$(adb shell getprop ro.build.version.sdk | tr -d '\r')"
  echo "size=$(adb shell wm size | tr -d '\r')"
  echo "density=$(adb shell wm density | tr -d '\r')"
  adb shell dumpsys package "$PKG" | grep -E "versionName|versionCode|path=" | head -8
} > "$OUT/device.txt"
echo "[1/3] 冷启动 30 次（am start -W TotalTime）..."
: > "$OUT/cold-start-totaltime.txt"
for i in $(seq 1 30); do
  adb shell am force-stop "$PKG"; sleep 1
  adb shell am start -W -n "$PKG/$ACT" | tr -d '\r' | awk -F: '/TotalTime|WaitTime/{gsub(/ /,"",$2); print $2}' | paste -sd, - >> "$OUT/cold-start-totaltime.txt"
  sleep 2
done
echo "[2/3] PSS 采样 ${MIN} 分钟（请先手工打开 App 并进入 20 万字阅读场景；每 10s 一次）..."
: > "$OUT/pss.txt"
N=$((MIN*6))
for i in $(seq 1 $N); do
  PSS=$(adb shell dumpsys meminfo "$PKG" | awk '/TOTAL PSS/{print $3}' | head -1 | tr -d '\r')
  echo "$(date +%H:%M:%S),${PSS:-NA}" >> "$OUT/pss.txt"
  sleep 10
done
echo "[3/3] gfxinfo（先在阅读页翻几次页）..."
adb shell dumpsys gfxinfo "$PKG" framestats > "$OUT/gfxinfo-framestats.txt" 2>&1
python3 - "$OUT" <<'PY'
import sys, statistics, os
out=sys.argv[1]
vals=[]
for line in open(os.path.join(out,'cold-start-totaltime.txt')):
    parts=[p for p in line.strip().split(',') if p.isdigit()]
    if len(parts)>=1: vals.append(int(parts[-1]))
if vals:
    vals.sort(); p=lambda q: vals[min(len(vals)-1,int(round((len(vals)-1)*q)))]
    print(f"cold-start TotalTime: n={len(vals)} P50={p(.5)}ms P90={p(.9)}ms max={max(vals)}ms")
pss=[]
for line in open(os.path.join(out,'pss.txt')):
    v=line.strip().split(',')[-1]
    if v.isdigit(): pss.append(int(v))
if pss: print(f"PSS: samples={len(pss)} peak={max(pss)/1024:.1f}MB avg={statistics.mean(pss)/1024:.1f}MB")
else: print("PSS: 未采到数据（App 可能未运行）")
PY
echo "done: $OUT"
