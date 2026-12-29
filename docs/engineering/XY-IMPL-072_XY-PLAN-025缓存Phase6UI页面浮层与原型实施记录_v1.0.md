# XY-IMPL-072：XY-PLAN-025 缓存 Phase 6 UI 页面、浮层与原型实施记录 v1.0

- 日期：2026-12-29
- 依据：`XY-PLAN-025 v1.1`、`XY-DESIGN-005`、`XY-DESIGN-006`、`XY-SPEC-003 v1.5 §2.13.4`、`XY-ARCH-008/009/010`
- 状态：代码/原型/文档已落地；多断点真机实测未完成，Phase 6 未关闭

## 改动清单

1. 共享/App：新增 `CacheSettingsFeature`（设置读写与校验）、Host `cache_settings()/cache_settings_mut()`（方法移至 `features/settings/cache.rs` 以守 `host.rs ≤400`）、`ChapterCacheRangePreview` 与 `preview_chapter_cache_range` 只读范围预览；`r_cache_settings` 集成测试 1 项。
2. Slint：`ReaderCacheSettings.slint`（阅读设置缓存子页）、`ReaderCacheSheet.slint`（底部离线缓存浮层）、`StorageSettingsPanel.slint`（数据与存储）；`ReaderSettingsSheet`、`ReaderPage`、`MaintenancePage`、`page_ui`、`app.slint` 装配；`app.slint=757 ≤760`，无新增 Route/页面 ID/global，字体全用 `Theme.font-*` token。
3. 桌面 Binder：`reader_cache_settings.rs`、`reader_cache_task.rs` + `reader_cache_task_projection.rs`、`storage_settings.rs`、`composition/storage_location.rs`；`startup.rs` 记录 `env_locked/is_default_location`；`AppState` 增会话字段（不落库）；`shell/window.rs` 返回键在数据与存储分类先回设置分类。
4. 新增投影补充字段：`storage-message`、`reader-cache-selected-count`（真实预览/快照派生，不估算）。
5. 原型：Windows 整合原型与 Android 纸墨原型同步缓存设置、数据与存储及离线缓存浮层态（演示数值明确标注）。

## 约束核对

- 不新增主导航/Route/页面 ID/global；业务状态归 App/Feature，Slint 不估算计数、不做 IO。
- 数据位置仅在 Windows 且未被 `XINGYUE_DATA_DIR` 锁定时可改，只接受新的空目录，写指针后重启生效；不迁移/覆盖已有数据。
- 配额复用 `cache.settings`；占用来自真实 `CacheOverview`，无概览显示「缓存统计暂不可用」。
- `engine_gate`/`ui_gate` 0/0；`cargo fmt --all -- --check` 通过；workspace 测试通过；桌面 `cargo check`/`check --tests` 通过。

## 未完成/边界

- 无 GUI 云主机未生成多断点截图与桌面交互测试运行；Windows/Android 真机复核待补。
- 原型为静态演示态，不等同于真实应用数据。
- Phase 5 真机性能验收与 Phase 7 双端验收仍未完成。
