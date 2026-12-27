# 03 缺口与观察项登记（阶段 0 + VS-01/VS-02 校准）

- 排查阶段只登记、不修改业务代码/UI/schema；修复优先级与批次由用户确认。
- 判定：`D` 后端缺口/假闭环；`E` 文档/证据偏差；`C` 已知能力边界（不是缺陷）。本轮无 P0/P1；已登记 1 个 P2 行为缺口、2 个 P2 文档/UI 卫生项。

## GAP-001（D/E，P2，待确认）：阅读设置保存成功后重排失败，持久化/current/字体 active 未回滚，与提示“已回滚阅读设置”不一致

**关联切片/UI**：VS-02 基础阅读设置；`ReaderSettingsSheet` 所有设置回调与字体切换入口。

**文档声明**：
- `XY-IMPL-002 §3.1`：设置「若重排失败，回滚此前设置并记录错误，原章节/偏移/排版保持不变」。
- 当前 UI 错误文案（`apps/reader-desktop/src/bindings/settings.rs:56-58`）：`排版失败，已回滚阅读设置`。

**实际链路（当前基线）**：
1. `ReaderSettingsFeature::update`（`crates/xy-reader-app/src/features/settings/mod.rs:52-67`）先 `self.save.execute(candidate)` 持久化；成功即 `self.current = saved` 并清空 `last_error`，随后才通知重排。
2. `ReaderSliceHost::sync_reader_settings`（`crates/xy-reader-app/src/host.rs:210-212`）调用 `ReaderFeature::apply_settings`（`features/reader/feature.rs:353`）；失败时只回滚 `ReaderFeature.settings`，`ReaderSettingsFeature.current` 与 `app_settings("reader.settings")` 保持新值。
3. `bindings/settings.rs:48 commit_settings` 在 `sync_reader_settings()` 返回 false 时仍用 `host.settings().current()`（新值）投影到窗口，并用其重建页面，最后提示「已回滚阅读设置」。
4. `run_settings_action`（`settings.rs:90-111`）只要设置保存成功就返回 `true`，不返回布局是否应用成功；`bindings/fonts.rs:96-112 apply_font_by_id` 因此不会在重排失败时回滚 `font_provider` 的 active 字体。
5. 重启后仓储重新加载新设置，可能再次进入失败态；用户看到提示“已回滚”但设置控件/数据库并非旧值。

**影响**：仅当设置持久化成功、随后阅读排版失败时触发；正常路径无影响。属于失败原子性/错误文案与真实状态不一致（假“已回滚”），非主链路阻断。

**现有测试缺口**：
- `c_reading_resume::reading_settings_apply_immediately_and_persist_across_restart` 只覆盖成功路径（本轮 12/12 通过）。
- 无“保存成功 + 排版失败”的失败注入/回滚测试；`fonts.rs` 回滚分支无覆盖。

**建议修复方向（未实施）**：
- 方案 A（优先）：把重排纳入同一事务式提交——先计算/应用排版的候选态或暂存设置，排版成功后再提交 `ReaderSettingsFeature.current` + 仓储；失败则全部保持旧值并回滚字体 active、恢复旧投影。若排版日志/重建依赖已持久化值，可在 `save` 前备份旧值并在 `commit_settings` 失败时调用仓储恢复旧值（需要接口支持；避免只改内存）。
- 方案 B（文档降级，不推荐优先）：若产品接受“设置已保存但排版未生效”，则修正文档与文案，明确提示“已保存，排版失败，重启后仍生效/需改回”，并同步修正字体 active 状态，不再声称已回滚。需用户确认语义选择。
- 补测试：失败注入覆盖「持久化成功、`apply_settings` 返回 false」的路径，断言 `ReaderSettingsFeature.current`、DB、字体 active、UI 投影与文案一致，并验证重启后不落入失败新值。

**状态**：已登记，待用户确认优先级后修复（不阻塞另一台主机只读排查）。

## GAP-002（E，P2）：VS-01/VS-02 实现记录部分路径与表述已落后但未标历史

- `XY-IMPL-001 v1.2` 使用旧 `crates/xy-reader-core`、`xy-reader-feature`、`xy-reader-host`、`xy-reader-data`、`xy-reader-platform` 的 `TextChapterLayout`、`apps/reader-slice` 路径，并写“UI 层不接触内容/渲染内部结构”。当前实现为 `xy-reader-app` + `xy-reader-store` + `xy-reader-text` + `xy-reader-desktop`；阅读页由壳层 `reader_render.rs`/`reader_page.rs` 调 `xy-reader-render`/`xy-reader-text` 投影到 `ReaderUi`，符合 `XY-ARCH-007 v2.0 §2.8` 的组合根/平台视图渲染职责，不是功能缺口。
- `XY-IMPL-002 v1.0` 仍使用旧字体族字面量/旧主题名与旧目录路径；当前是逻辑字体 ID（`system`/`serif`/`imported:*`）与 `ReadingTheme`（米白/墨夜/豆沙等）。
- 建议：最终文档收口时给 `XY-IMPL-001/002` 顶部加 `历史路径/当前映射见 XY-ARCH-005 §8.1 与 XY-IMPL-055/057` 注记，不改历史验收结论；无需改代码。

## GAP-003（E，P2，非用户可见）：未使用的 `HomeUi.open_home_discover` 声明未绑定

- `ui_callback_inventory` 显示 `HomeUi.open_home_discover` 无 Rust handler。
- 核对：`HomePage.slint` 发现入口经页面局部 callback 在 `app.slint:420` 直接调用已绑定的 `ExploreUi.navigate-discover()`；该 global 声明当前未被页面使用，不造成按钮无响应。
- 建议：阶段 3 做 UI 清理时删除或用注释标注保留原因；不列为 D。

## 已登记为 C 级（不判缺口，阶段 3 继续核对是否有诚实说明）

- 阅读设置中的**对齐方式、页边距、自动翻页**仅为本地预览：`XY-PLAN-016 Phase 6A`/`XY-IMPL-050` 已登记，界面底部有说明（对齐/页边距不改实际排版；自动翻页未接真实翻页）。后续观察项：对齐/页边距点击时是否也需要即时 toast（当前仅静态说明，不单独列 D）。
- Phase 6B 阅读浮层边界：搜索仅当前章原文、缓存仅只读汇总+当前章状态、日志仅会话内不落库；按 `XY-ARCH-008`/`XY-IMPL-051` 已登记能力边界。
- 滚动模式：旧 `XY-IMPL-050` 的 toast 口径是历史；`XY-PLAN-015 Phase 7`/`XY-IMPL-053` 已实现并接入，不按旧记录判缺失。

## 当前优先级建议（供确认）

- 业务行为修复候选：仅 **GAP-001（P2）**，建议纳入本轮整改批次；不阻塞继续排查其余切片。
- 文档/卫生项：GAP-002、GAP-003 可在最终汇总时一并收口，不与业务修复混提。