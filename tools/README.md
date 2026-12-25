# xingyue-tools：星阅兼容性工具链（Go，仅标准库）

本目录实现 XY-PLAN-002 的工具：**不进入 App 安装包**，只用于 Phase 0/1 的兼容性统计、回归与验证。要求 Go 1.23+（开发时使用 go1.23.0 linux/amd64），无第三方依赖。

```bash
cd tools
go vet ./... && go test ./...
go build -o bin/corpus ./cmd/corpus
go build -o bin/compat-scan ./cmd/compat-scan
```

## T1 `corpus`：语料采集 / 分类 / 抽样 / manifest 校验

```text
corpus fetch    --out <unique.json> (--from-dir <dir> | --from-list <urls.txt>) [--stats <fetch-stats.json>] [--timeout 20s] [--rate 500ms] [--concurrency 4]
corpus classify --in <unique.json> --out <classified.json>
corpus sample   --classified <classified.json> --out <manifest.json> [--size 200] [--seed 20261222] [--quotas STATIC:60,JS:60,JSON:25,ENCODING:25,WEBVIEW:20,LOGIN:10] [--fetched N] [--deduped N]
corpus manifest --manifest <manifest.json>
```

- `fetch`：读取书源 JSON（单个对象或数组），统计原始条数/无效条数/去重条数，按 `bookSourceUrl` 去重后写 `unique.json`。
- `classify`：按静态特征给每条源打主标签（最高依赖层优先：`STATIC < JS < JSON < ENCODING < WEBVIEW < LOGIN`）、重叠标签、特征、规则特征、预计兼容级别（C1/C2/C3）、原因与警告。
- `sample`：按配额分层抽样；某层不足时记录 `shortfalls` 并用剩余语料确定性补齐；同一 `--seed` 结果完全一致。
- `manifest`：校验快照 manifest（条数、分层合计、字段完整性），`valid: true` 即通过，非零退出码表示失败。

## T2 `compat-scan`：书源静态兼容扫描

```text
compat-scan --classified <classified.json> --manifest <manifest.json> --out <dir> \
            [--api-list <api-list.json>] [--emit-api-freq <api-freq.json>] [--top 20]
compat-scan --dump-api-list > api-list.json      # 导出内置 API 清单（XY-COMPAT-001 §3）
```

- 扫描规则文本中的 `java.<method>(` 调用与 Rhino 扩展（`Packages.`、`importClass`、`for each`、`Java.type`、E4X）。
- 输出 `scan.json`、`scan.md`（总览、分层、级别、API TOP N、未列明方法、按档位汇总、Rhino、高风险源、警告、回填建议）与可选 `api-freq.json`。
- 口径：静态正则初筛，只用于归因与优先级排序；是否兼容以 S2 真实执行结果为准。

## 约定

- `corpus/`（仓库根）为本地语料与快照工作区，已 `.gitignore`；**只把 manifest 摘要与统计报告副本提交到 `docs/compat/corpus/<snapshot-id>/`**，不提交书源正文。
- `tools/bin/` 已忽略，不入库。
- 当前版本：corpus v0.1.0、compat-scan v0.1.0（2026-12-22，S0）。
## 引擎切片工具（E1，`XY-PLAN-014` / `XY-ENG-002 v1.1`）

| 工具 | 用途 | 命令 |
|---|---|---|
| `tools/engine_gate.py` | 引擎切片架构门禁：members 白名单（只允许 5 个新引擎 crate）、新 crate 不依赖旧 `xy-*`、内部依赖矩阵、无 `cfg(target_os)`、新文件 ≤400 行、禁万能文件、旧引擎边只限 `xy-reader-platform`/`xy-reader-host` | `python3 tools/engine_gate.py`（`--json` 机器可读；退出码 0/1） |
| `tools/engine_fixture.py` | E1 200 源受控夹具（seed `20261225`）：从本地 `corpus/private/unique.json` 确定性抽样，输出脱敏清单 `docs/compat/engine-slice-200/manifest.json`（不含书源正文） | `python3 tools/engine_fixture.py`；校验 `--check` |
| `tools/engine-bench/` | criterion 基准骨架（独立包，不占 workspace.members）：旧 `xy-rule` 基线 `e1-legacy`，E2 起加 `xy-reader-rule` 对照 | `cargo bench --manifest-path tools/engine-bench/Cargo.toml -- --save-baseline e1-legacy` |

- CI 入口骨架：`.github/workflows/ci.yml`（含 fmt/test/ui_gate/engine_gate/fixture/bench 冒烟；暂无远端，首次启用后以实跑结果回填）。
- 基线证据：`docs/test/evidence/engine-slice/e1/engine_bench_baseline_20261225.md`、`engine_bench_baseline_e1-legacy.json`。
