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

- run `52881756040`（`ci.yml`，job `fmt-test-gates`，commit `358f341`）：
  - success：根 workspace fmt + test、独立桌面壳 fmt/build/test、xy-doctor fmt/build/test、UI 边界门禁；
  - failure：引擎切片架构门禁（4 个既有超线文件，详见 `XY-IMPL-087 §4`）；
  - skipped：200 源夹具校验、引擎基准骨架编译与冒烟。
- 未推送构建标签；本轮无 UI/桌面产物构建需求。
