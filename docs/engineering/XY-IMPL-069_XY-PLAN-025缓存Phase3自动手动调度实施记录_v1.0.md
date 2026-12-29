# XY-IMPL-069：XY-PLAN-025 Phase 3 自动/手动缓存与平台后台策略实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-069 |
| 日期 | 2026-12-29 |
| 关联 | `XY-PLAN-025 v1.1` §6/§10 Phase 3、`XY-ADR-0019`、`XY-ARCH-009/010/011`、`XY-SPEC-003 §2.5` |
| 状态 | Phase 3 共享层策略与调度已实施并通过 Linux 离线测试；Android 前台服务/通知实机能力与 Windows 真机验证未实施；Phase 4–7 未开始 |

## 改动

- **模型/端口（`xy-reader-model`）**：
  - 新增 `cache/cache_task.rs`：`CacheTaskState`（`Idle/Running/Pausing/Paused/Cancelling`）、`CacheRangeMode`（`AfterCurrent/FromCurrent/WholeBook`）、`CacheJobPriority`（`Current=0/Next=1/Manual=2/Prefetch=3`）、`CacheTaskSnapshot`、`select_cache_chapters()`；范围选择按章节序号过滤、跳过 `is_volume`、结果按章节序号升序，并带范围选择单测。
  - 新增 `cache/ports/cache_connectivity_port.rs`：`CacheConnectivityPort::is_wifi() -> Option<bool>` 与 `UnknownConnectivity`（返回 `None`）；`wifi_only` 在未知/非 Wi-Fi 时保守跳过。
  - `ChapterContentPort` 增加默认 `is_cached(book, chapter) -> Result<bool, ReadingError>`，默认返回 `Ok(false)`，不破坏既有实现。
- **存储读取辅助（`xy-reader-store`）**：`ChapterContentService::has_cached_content()` 只读检查当前源 v3 条目或同书旧源只读回退，不发起网络；`ChapterContentPort::is_cached` 委托该检查。
- **平台后台策略（`xy-reader-platform`）**：
  - 新增 `background.rs`：`BackgroundPlatform`（Windows/Android/Other）、`NotificationPermission`（Granted/Denied/NotRequired）、`CacheExecutionRoute`（InProcessWorkerPool/ForegroundServiceWithNotification/ForegroundOnly）。
  - `resolve_auto_cache_route`：Android 返回 `ForegroundOnly`，Windows/Other 返回 `InProcessWorkerPool`；`resolve_manual_cache_route`：Android 且通知已授权返回 `ForegroundServiceWithNotification`，否则 `ForegroundOnly`；2 项单测覆盖。该模块是**平台策略契约**，不包含 Android 实际 `startForeground`/通知渠道实现，Android 真实服务仍归 `XY-PLAN-010`。
- **App 调度服务（`xy-reader-app`）**：
  - 拆分 `cache/chapter_cache_queue.rs`、`cache/chapter_cache_worker.rs`、`cache/chapter_cache_service.rs`（均低于 400 行门禁）。
  - `ChapterCacheService` 提供阅读进度触发 `on_reading_progress`、手动批次 `start_manual_batch`/`pause_manual_batch`/`resume_manual_batch`/`cancel_manual_batch`/`retry_failed_batch`、快照 `snapshot` 与测试等待 `wait_until_manual_idle`。
  - 队列按 `book_id:chapter_index` 同键去重；优先级 `Current < Next < Manual < Prefetch`；默认 2 个进程内工作线程（`ChapterCacheOptions::worker_count` 可配，至少 1 个），退出时通知并回收；手动队列不跨进程持久化，进程退出仅停止未完成任务，已写入 `chapters/` 的正文保留。
  - 自动预取：仅在 `auto_enabled` 且进度百分比达到 `threshold_percent` 时触发；按 `prefetch_next`/`prefetch_prev` 入队 `Next`/`Prefetch`，跳过卷条；同一书/章触发键去重；`wifi_only` 且连接状态非明确 Wi-Fi 时跳过。
  - 手动批次：按 `CacheRangeMode` 选择可读章节；已在 `in_flight` 标 `Downloading`、已在 `done_keys` 直接标 `Cached`、其余入队；重复批次不重复抓取已缓存章节；`wifi_only` 条件不满足时返回错误不启动。
  - Worker 先以 `is_cached` 判断，已缓存直接成功；仅在 `ReadingError::SourceFailed { failure.retryable == true }` 时自动重试，`MAX_RETRIES = 2`（共最多 3 次调用），退避后再入队；耗尽后进入失败集合并可由 `retry_failed_batch` 重新排队。
  - 暂停完成在途任务后进入 `Paused`，恢复后继续；取消清空等待/手动状态并忽略在途任务的手动计数，不关闭自动缓存服务。
- **阅读页接线**：`ReaderFeature` 新增 `cache_service: Option<Arc<ChapterCacheService>>` 与 `with_cache_scheduler`，在章节打开/加载完成、偏移保存、翻页后调用 `trigger_auto_cache`（`features/reader/cache_hook.rs`）；阈值按 `offset*100/total_chars >= threshold_percent` 判断。
- **组合根与 Host 门面**：`assemble.rs` 注入共享 `ChapterCacheService`（默认 `UnknownConnectivity`）；Host 新增 `start_chapter_cache_batch`、`pause_chapter_cache_batch`、`resume_chapter_cache_batch`、`cancel_chapter_cache_batch`、`retry_failed_chapter_cache`、`chapter_cache_task_snapshot`、`wait_chapter_cache_idle`（`host_cache.rs`）。当前只提供 App/Host 能力，不新增/修改任何 Slint UI 投影，UI 展示留 Phase 6。
- **测试**：新增 `chapter_cache_service_tests.rs` 与 `chapter_cache_service_test_support.rs`（6 项服务测试），覆盖范围选择/跳过卷条、重复批次去重、重试上限与失败重试、暂停完成在途后恢复、取消丢弃等待任务、自动阈值/优先级/去重/仅 Wi-Fi 保守跳过；另含 `cache_task` 范围测试与 `platform::background` 2 项测试。
- **文档**：新增本记录与 `docs/test/evidence/plan025/phase3_verification.md`；更新 `XY-PLAN-025` 状态/变更记录、`XY-SPEC-003 §2.5`、`XY-ARCH-009` 后台任务行与变更记录、总索引 v5.65。

## 验证（真实执行）

- `cargo fmt --all -- --check`：通过。
- `python3 tools/engine_gate.py`：errors=0 warnings=0（members=15、target_crates=11/11、shells=2）。
- `python3 tools/ui_gate.py`：errors=0 warnings=0（`app.slint=759`，未改 Slint）。
- `cargo test --workspace --offline`：全部通过；`--list` 共 502 项可执行测试（Phase 2 为 493 项）。
- `cargo check -p xy-doctor --offline`：通过。
- `(cd apps/reader-desktop && cargo check --offline)`：通过（仅既有未使用/dead_code 警告）。

## 未完成/边界

- Android 真实前台服务、通知渠道、通知权限请求与壳层生命周期接线尚未实现，归 `XY-PLAN-010`；当前仅完成平台策略函数与单测，Android 平台矩阵保持未完成口径。
- Windows 进程内工作池由共享 `ChapterCacheService` 线程池实现，未做 Windows 真机性能/退出回收验证；桌面 UI 尚未接 Host 缓存批次门面与状态投影，留 Phase 6。
- `UnknownConnectivity` 默认返回未知：开启 `wifi_only` 时自动/手动缓存均保守跳过；后续需由桌面/Android 壳注入真实 Wi-Fi 状态端口。
- 自动预取当前只在阅读页可见时随进度触发，粘滞/前后台暂停恢复与进程被杀恢复策略仍按计划边界：进程退出不恢复手动队列，已缓存正文保留。
- 换源/删书/目录刷新级联、`ChapterCacheExists` 跨源联动、几何/位图/UI/双端验收分别留 Phase 4–7。
