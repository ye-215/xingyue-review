#!/usr/bin/env bash
# S5 桌面/Linux 代理基线采集（2026-12-22）
# 用法：在仓库根目录执行：bash spikes/s5-baseline/scripts/collect_desktop.sh
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
OUT="$ROOT/spikes/s5-baseline/out"
mkdir -p "$OUT"
cd "$ROOT"
echo "== env =="
{ echo "commit=$(git rev-parse --short HEAD)"; echo "rustc=$(rustc --version)"; echo "uname=$(uname -srm)"; echo "nproc=$(nproc)"; free -m | sed -n 2p; } > "$OUT/env.txt"
echo "== s3-render =="
cargo build -p s3-render --release >/dev/null 2>&1
python3 - "$ROOT" "$OUT/s3-render-linux.json" <<'PY'
import subprocess, resource, time, json, sys, os
root, out = sys.argv[1], sys.argv[2]
t0=time.time()
r=subprocess.run([os.path.join(root,'target/release/s3-render'),'--out','/tmp/s3-s5'],capture_output=True,text=True,cwd=root,check=True)
el=time.time()-t0
ru=resource.getrusage(resource.RUSAGE_CHILDREN)
bench=json.load(open('/tmp/s3-s5/s3-bench.json'))
bench['proc_elapsed_s']=el; bench['proc_peak_rss_kb']=ru.ru_maxrss
json.dump(bench, open(out,'w'), indent=2)
print(json.dumps({k:bench[k] for k in ['layout_3000_chars_ms_median','vello_cpu_render_ms_median','layout_200k_chars_ms','scenes_json_200k_mb','proc_peak_rss_kb']}, indent=2))
PY
echo "== s4-local-books =="
cargo build -p s4-local-books --release >/dev/null 2>&1
./target/release/s4-local-books "$ROOT" > "$OUT/s4-run.log" 2>&1
cp "$ROOT/spikes/s4-local-books/out/s4-report.json" "$OUT/s4-report.json"
echo "== apk =="
stat -c '%s' spikes/s1-slint-android/dist/星阅Phase0.apk > "$OUT/apk-size.txt"
sha256sum spikes/s1-slint-android/dist/星阅Phase0.apk > "$OUT/apk-sha256.txt"
echo "done: $OUT"
