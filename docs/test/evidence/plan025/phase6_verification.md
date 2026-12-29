# XY-PLAN-025 Phase 6 验证记录

- 日期：2026-12-29
- 环境：Linux x86_64 云主机，3.9 GiB RAM，离线模式，无 GUI 显示
- 对应记录：`XY-IMPL-072`
- 阶段状态：**Phase 6 代码/原型/文档已落地；多断点实测与真机交互证据未完成，Phase 6 未关闭**

## 实际执行

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过 |
| `cargo test -p xy-reader-app --test r_cache_settings --offline` | 1 passed（缓存设置默认值/持久化/重启读取/非法值拒绝） |
| `cargo test --workspace --offline` | 全量通过（含新增 1 项，无失败；本记录未重计总项数） |
| `(cd apps/reader-desktop && CARGO_BUILD_JOBS=1 cargo check --offline)` | 通过（仅既有 7 个 warning） |
| `(cd apps/reader-desktop && CARGO_BUILD_JOBS=1 cargo check --tests --offline)` | 通过（不链接/运行桌面测试二进制） |
| `python3 tools/engine_gate.py` | errors=0 warnings=0 |
| `python3 tools/ui_gate.py` | errors=0 warnings=0（`app.slint=757`） |
| `python3 tools/check_docs.py`（若仓库提供） | 见提交记录；不伪造结果 |

## 已实现（静态/编译/单测证据）

- **6A 缓存设置子页**：新增 `CacheSettingsFeature`（`features/settings/cache.rs`）持久化 `cache.settings`（配额 256–4096、预取 0–5、阈值 50–95、自动缓存、仅 Wi-Fi），失败保留上次值；`ReaderSettingsSheet` `page=6` 子页 + `ReaderCacheSettings.slint`；`ReaderUi` 投影与回调；清理章节缓存走既有二次确认。
- **6B 离线缓存浮层**：`ReaderCacheSheet.slint` 改为底部浮层（已缓存 N/M、进度条、范围三选、起止章、缺正文、等待/下载中/暂停/失败、重试/暂停继续/开始/取消/清理章节缓存）；新增 `preview_chapter_cache_range` 只读 Host 预览；`reader_cache_task.rs` + `reader_cache_task_projection.rs` 负责范围会话状态、真实快照投影、回调与 250ms 轮询；`reader_cache_book_id` 等仅会话态不落库；运行中禁止遮罩关闭。
- **6C 数据与存储子页**：设置页新增分类「设置与维护 / 数据与存储」（Expanded 左侧分类栏，窄屏 tab + 返回先回分类）；`StorageSettingsPanel.slint` 展示当前数据位置、锁定原因、Windows 空目录更改/恢复默认、配额步进、真实缓存占用明细、刷新与清理章节缓存；`composition/storage_location.rs` 包装目录选择与指针写入（仅空目录、非当前目录、重启生效）；`XINGYUE_DATA_DIR` 锁定或非 Windows 时 `storage-location-editable=false`；`storage-message` 为补充投影字段。
- **原型同步**：`docs/design/ui-prototype-paper-ink-integrated-v1.html` 更新离线缓存底部浮层、阅读设置缓存区与设置「数据与存储」说明；`docs/design/ui-prototype-paper-ink-android-v1.html` 增加阅读设置「缓存」子页与数据与存储说明（Android 固定应用私有位置，无更改位置入口）。

## 未完成/边界（不宣称达标）

- 无 GUI 显示环境，未生成多断点截图、未运行桌面交互测试二进制（3.9 GiB 环境测试二进制链接可能 OOM）；Windows 空目录更改/重启生效与 Android 真机交互待真机复核。
- 原型中数值为演示数据，不代表真实缓存统计；真实应用全部取自 Host/Feature 投影。
- 新增 UI 组件未补 Slint 级自动化测试；`storage-message`/`reader-cache-selected-count` 为对 `XY-SPEC-003 §2.13.4` 的补充投影字段，已同步文档。
- Phase 5 双端真机内存/帧时验收、Phase 7 双端验收仍未完成。
