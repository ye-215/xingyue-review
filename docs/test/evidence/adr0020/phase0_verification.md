# XY-PLAN-030 Phase 0 验证记录（2026-12-31）

- 基线：`task/remove-legacy-text-engine-20261230` / `fb7aadc`；实现分支 `task/adr0020-search-session-20261231`。
- 范围：`xy-reader-model` 会话契约、`SourceFailure` 兼容诊断字段、`BookDiscoveryPort::search_books_session` 默认退化；`xy-reader-source` `policy`/`deadline` 纯函数。

## 本地轻量检查（3.9 GiB 环境，不跑完整 workspace/桌面链接）

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过 |
| `cargo test -p xy-reader-model --lib --offline` | 39 passed / 0 failed（含新增 session 3、SourceFailure 兼容/诊断 2） |
| `cargo test -p xy-reader-source --lib --offline policy::` | 5 passed / 0 failed（7 filtered out） |
| `cargo test -p xy-reader-source --lib --offline deadline::` | 4 passed / 0 failed（8 filtered out） |
| `python3 tools/ui_gate.py` | `app.slint=750`，errors=0 warnings=0 |
| `python3 tools/engine_gate.py` | 4 个既有超线错误（`features/explore/feature.rs` 746>478、`xy-reader-net/src/client.rs` 423>400、`xy-reader-platform/src/browser/assist.rs` 486>400、`bindings/explore.rs` 1010>795），均非本轮新增文件；未改这些文件 |
| `git diff --check` | 通过 |

## GitHub Actions

- 推送分支后由 `.github/workflows/ci.yml` 验证 `fmt-test-gates`（根 workspace fmt/test、桌面壳独立 fmt/build/test、xy-doctor、ui_gate、engine_gate、bench 骨架）；结果待回填至 `XY-IMPL-087 §4`。
- 不推送构建标签；本轮无 UI/桌面产物构建需求。
