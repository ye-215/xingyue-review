# XY-PLAN-030 Phase 1 验证记录（2026-12-31）

- 基线：`task/remove-legacy-text-engine-20261230` / `fb7aadc`；实现分支 `task/adr0020-search-session-20261231`（前序 `41cdaa5`）。
- 范围：`xy-reader-model` 可注销取消监听/`ScopedCancel`/`EngineConfig.low_memory`（实际落 `source_request.rs`）；`xy-reader-source` 会话调度、软截止/暂停/停止、有界结果队列与原子计数、请求类别 host gate、超时诊断映射、旧 `search_batch` 兼容 shim。

## 本地轻量检查（3.9 GiB 环境，不跑完整 workspace/桌面链接）

| 命令 | 结果 |
|---|---|
| `cargo check -p xy-reader-model -p xy-reader-source --lib --offline` | 通过、0 warning |
| `cargo test -p xy-reader-model --lib --offline` | 41 passed / 0 failed |
| `cargo test -p xy-reader-source --lib --offline` | 17 passed / 0 failed（含 event_queue 5 项） |
| `cargo test -p xy-reader-source --test search_session_phase1 --offline` | 7 passed / 0 failed |
| `cargo test -p xy-reader-source --offline` | 39 passed / 0 failed（lib 17、phase1 7、content 5、core 6、failures 4） |
| `cargo fmt --all` | 已执行 |
| `python3 tools/engine_gate.py` | `v1.6 errors=0 warnings=0` |
| `python3 tools/ui_gate.py` | `app.slint=750`，errors=0 / warnings=0 |
| `git diff --check` | 通过 |

集成测试覆盖要点（`crates/xy-reader-source/tests/search_session_phase1.rs`）：

1. 首结果在总完成前即时上报、最终结果按输入序去重、并发峰值不超过 `C_eff`，含 `Completed`/`Final` 事件；
2. 80ms 软截止下仅有在途源完成、暂停后不再派发，`resume` 继续完成剩余源；
3. 用户停止快速返回 `Stopped`、pending 计入 `cancelled`、不记源健康失败；
4. 单源预算/Connect 超时诊断与 `elapsed_ms` 正确，结果队列容量为 1 时 5 源进度计数与最终结果不丢失；
5. 旧 `search_batch_with_updates` 在 60ms 硬总超时下快速返回 `Ok` 部分结果与至少一个批次；
6. 规则 JS 超时映射 `Js` 阶段与 `rule_fragment`；
7. `SchedulerConfig` 请求类别 host gate 为 Search 5 / Check 2 / Download 1。

## GitHub Actions

- 待本轮提交推送后回填 run 号、commit 与各步骤结论。
