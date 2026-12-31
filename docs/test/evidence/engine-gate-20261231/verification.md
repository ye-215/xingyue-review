# engine_gate 超线文件治理验证证据（2026-12-31）

- 方案：`docs/plan/XY-PLAN-031_engine_gate超线文件治理方案_v1.0.md`
- 实现记录：`docs/engineering/XY-IMPL-088_engine_gate四个超线文件拆分与基线清理实施记录_v1.0.md`
- 分支：`task/adr0020-search-session-20261231`
- 代码提交：`c771d17`（refactor: 拆分 engine_gate 四个超线文件至 400 行内）

## 1. 拆分后行数

| 文件 | 行数 | 门禁 |
|---|---:|---|
| `crates/xy-reader-net/src/client.rs` | 377 | ≤400 |
| `crates/xy-reader-net/src/client/proxy_cache.rs` | 57 | ≤400 |
| `crates/xy-reader-platform/src/browser/assist.rs` | 369 | ≤400 |
| `crates/xy-reader-platform/src/browser/assist/tests.rs` | 116 | ≤400 |
| `crates/xy-reader-app/src/features/explore/feature.rs` | 127 | ≤400（基线已删除） |
| `crates/xy-reader-app/src/features/explore/feature/books.rs` | 365 | ≤400 |
| `crates/xy-reader-app/src/features/explore/feature/selection.rs` | 177 | ≤400 |
| `crates/xy-reader-app/src/features/explore/feature/entries.rs` | 93 | ≤400 |
| `crates/xy-reader-app/src/features/explore/feature/refresh.rs` | 78 | 既有文件，≤400 |
| `apps/reader-desktop/src/bindings/explore.rs` | 242 | ≤400（基线已删除） |
| `apps/reader-desktop/src/bindings/explore/callbacks.rs` | 344 | ≤400 |
| `apps/reader-desktop/src/bindings/explore/models.rs` | 188 | ≤400 |
| `apps/reader-desktop/src/bindings/explore/spawn.rs` | 140 | ≤400 |
| `apps/reader-desktop/src/bindings/explore/editor.rs` | 120 | ≤400 |

## 2. 本地检查（2026-12-31）

```text
$ python3 tools/engine_gate.py
[engine_gate] v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']
[engine_gate] errors=0 warnings=0

$ python3 tools/ui_gate.py
ui_gate: app.slint=750 行；errors=0 warnings=0

$ cargo fmt --all -- --check                  # 根 workspace：通过
$ (cd apps/reader-desktop && cargo fmt --all -- --check)  # 桌面独立 workspace：通过
$ git diff --check                            # 通过

$ cargo check -p xy-reader-net -p xy-reader-platform -p xy-reader-app --lib --offline  # 通过
$ (cd apps/reader-desktop && cargo check --offline)  # 通过（仅既有 2 条 dead_code 告警）

$ cargo test -p xy-reader-app --lib --offline --no-fail-fast      # 42 passed / 0 failed
$ cargo test -p xy-reader-net --lib --offline --no-fail-fast      # 2 passed / 0 failed
$ cargo test -p xy-reader-platform --lib --offline --no-fail-fast # 24 passed / 0 failed
```

说明：首次将 `xy-reader-app`/`xy-reader-net`/`xy-reader-platform` 合跑时，`xy-reader-platform` 出现 1 项 `browser::assist_control::tests::enabled_component_maps_sidecar_page` 失败；该文件本次未改，单 crate 复跑 24/24 通过（并行测试环境竞争），完整结果以 GitHub CI 为准。桌面完整 `cargo test` 因本机 3.9 GiB 链接内存不足未完成，改由 GitHub CI 验证。

## 3. GitHub Actions

- run：`52892511489`（`ci.yml` #99，job `fmt-test-gates`，commit `c771d17`）
- - 结果：**success**（`ci.yml` #99，job `fmt-test-gates` 11m 6s）：根 workspace fmt/test、独立桌面壳 fmt/build/test、`xy-doctor`、`ui_gate`、`engine_gate` 全部通过；200 源夹具按 workflow 在无私有 corpus 时 echo skip，`tools/engine-bench` criterion `--test` 冒烟通过。
- 详情：https://github.com/ye-215/xingyue-review/actions/runs/52892511489
