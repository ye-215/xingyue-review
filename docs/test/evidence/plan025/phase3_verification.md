# XY-PLAN-025 Phase 3 验证记录

- 日期：2026-12-29
- 环境：Linux x86_64 云主机，3.9 GiB RAM，离线模式
- 对应记录：`XY-IMPL-069`（基于 Phase 2 提交 `bd3cb97` 之后的工作区改动）

## 实际执行

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过 |
| `python3 tools/engine_gate.py` | errors=0 warnings=0（members=15、target_crates=11/11、shells=2） |
| `python3 tools/ui_gate.py` | errors=0 warnings=0（`app.slint=759`，未改 Slint） |
| `cargo test --workspace --offline` | 全部通过；`--list` 可执行测试 502 项（Phase 2 为 493 项） |
| `cargo check -p xy-doctor --offline` | 通过 |
| `(cd apps/reader-desktop && cargo check --offline)` | 通过（仅既有未使用/dead_code 警告） |

## 新增测试覆盖

- `xy-reader-model::cache::cache_task`：按 `CacheRangeMode`/`chapter_index` 选择章节、跳过卷条并排序。
- `xy-reader-platform::background`：自动缓存平台路由（Android 仅前台、Windows/Other 进程内工作池）与手动批量通知权限拒绝降级（Android 仅前台）。
- `xy-reader-app::cache::chapter_cache_service_tests`（6 项）：
  - 手动批次按范围选择可读章节、跳过卷条并全部缓存；
  - 重复批次不重复抓取已缓存章节；
  - 可重试错误最多 2 次自动重试，耗尽后失败，`retry_failed_batch` 可恢复；
  - 暂停完成在途任务后进入 `Paused`，恢复后清空队列；
  - 取消丢弃等待任务，保留在途任务结果且不再继续；
  - 自动预取遵守进度阈值、下一章优先于前文预取、同书/章触发去重，以及 `wifi_only` 非明确 Wi-Fi 时跳过且拒绝手动批次。

## 未覆盖/边界

- 未在 Windows 真机验证工作线程退出回收、实际站点吞吐/CPU/内存；没有 GUI 显示环境。
- Android 实际 ForegroundService/通知渠道/权限请求未实现（仅策略函数与单测），归 `XY-PLAN-010`。
- 桌面 UI 未接缓存批次门面/状态投影（留 Phase 6）；本阶段未改 Slint、schema 或新依赖。
- 默认 `UnknownConnectivity` 下开启 `wifi_only` 会保守跳过；真实 Wi-Fi 端口注入留壳层后续。
