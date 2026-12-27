# 03 缺口与观察项登记（阶段 0 + VS-01/VS-02 校准 + VS-03 静态校准）

- 排查阶段只登记、不修改业务代码/UI/schema；修复优先级与批次由用户确认。
- 状态同步（2026-12-27）：阶段 0 原判保留作审计快照；GAP-001 已经用户确认由 `XY-IMPL-058` 修复、host-b 复核通过并合入 `main 6c6eac7`。
- 判定：`D` 后端缺口/假闭环；`E` 文档/证据偏差；`C` 已知能力边界（不是缺陷）。阶段 0 登记 1 个 P2 行为缺口（GAP-001，已修复关闭）与 2 个 P2 文档/UI 卫生项；VS-03 阶段 2 新增 `GAP-004`（E-P2 文档旧路径/旧环境变量名）及 OBS-003/OBS-004，无新增 D 级缺口。

## GAP-001（D/E，P2，已修复，host-b 复核通过并合入 main）：阅读设置保存成功后重排失败，持久化/current/字体 active 未回滚，与提示“已回滚阅读设置”不一致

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

**状态（2026-12-27 复核合入）**：用户已确认「现在修复」，修复方案与文档约束见 `docs/engineering/XY-IMPL-058_GAP-001阅读设置失败回滚修复实施记录_v1.0.md`，代码提交 `de83f83`、文档/主机 A 证据 `abb2c04`；host-b 复核分支 `task/gap001-audit-b` @ `c0b3edb` 仅新增证据文件。host-b（8 GiB）实测：app lib 25/0、c_reading_resume 12/0、c_reading_settings_rollback 1/0、桌面壳 27 passed / 2 ignored、xy-doctor 7/0、根 workspace 406 passed / 1 failed（root 权限既有项，`nobody` 复验 7/7，有效 407/0）、fmt 与 ui_gate/engine_gate 0/0、桌面 build exit 0；真实 UI（Xvfb+openbox，22 张截图）VS-02 正常路径全部通过并重启保持，无回归。失败/回滚态真实 UI 未自然触发、未注入，由自动化测试覆盖；Android NDK 与 fixture 200 源环境受限未执行。主机 A 已在独立干净集成工作树合入 `main`，证据 `docs/test/evidence/gap001-rollback-20261227/remote-gap001-b.md`。

## GAP-002（E，P2）：VS-01/VS-02 实现记录部分路径与表述已落后但未标历史

- `XY-IMPL-001 v1.2` 使用旧 `crates/xy-reader-core`、`xy-reader-feature`、`xy-reader-host`、`xy-reader-data`、`xy-reader-platform` 的 `TextChapterLayout`、`apps/reader-slice` 路径，并写“UI 层不接触内容/渲染内部结构”。当前实现为 `xy-reader-app` + `xy-reader-store` + `xy-reader-text` + `xy-reader-desktop`；阅读页由壳层 `reader_render.rs`/`reader_page.rs` 调 `xy-reader-render`/`xy-reader-text` 投影到 `ReaderUi`，符合 `XY-ARCH-007 v2.0 §2.8` 的组合根/平台视图渲染职责，不是功能缺口。
- `XY-IMPL-002 v1.0` 仍使用旧字体族字面量/旧主题名与旧目录路径；当前是逻辑字体 ID（`system`/`serif`/`imported:*`）与 `ReadingTheme`（米白/墨夜/豆沙等）。
- 建议：最终文档收口时给 `XY-IMPL-001/002` 顶部加 `历史路径/当前映射见 XY-ARCH-005 §8.1 与 XY-IMPL-055/057` 注记，不改历史验收结论；无需改代码。

## GAP-003（E，P2，非用户可见）：未使用的 `HomeUi.open_home_discover` 声明未绑定

- `ui_callback_inventory` 显示 `HomeUi.open_home_discover` 无 Rust handler。
- 核对：`HomePage.slint` 发现入口经页面局部 callback 在 `app.slint:420` 直接调用已绑定的 `ExploreUi.navigate-discover()`；该 global 声明当前未被页面使用，不造成按钮无响应。
- 建议：阶段 3 做 UI 清理时删除或用注释标注保留原因；不列为 D。

## VS-03 阶段 2 主机 A 记录（2026-12-27）

- 基线 `main bb9ba88`；详表 `05_vs03_audit.md`、证据日志 `host-a/vs03_*.txt`、夹具 `host-a/vs03_source_*_fixture.json`。
- 静态五层链路（UI → Binder → Feature/用例 → Port/Adapter/Repository → SQLite/doctor）完整；`a_source_ready` **2 passed**（新增磁盘重启持久化与单对象/包装/幂等覆盖）、`xy-reader-app --lib` **25 passed**、`xy-doctor` **7 passed**、fmt/`ui_gate`/`engine_gate` 通过；未发现 D 级后端缺口，也无新业务修复候选。
- 合法边界（C，不判 D）：规则校验仅表示已保存配置完整性、不联网；文件/网络导入未接入且弹窗底部有说明；更多按钮提示无可用操作（`XY-IMPL-049 §5`）。
- 主机 A 未在 4 GiB 环境执行桌面壳完整测试/根全量；当前桌面壳真实 UI 与桌面/全量测试交 host-b，待回传后回填最终 A 判定。

## GAP-004（E，P2，文档）：VS-03 实现/UI 记录仍使用旧目录与旧环境变量名

- `XY-IMPL-003 v1.0`（及 `XY-IMPL-049 v1.0`）写于旧壳阶段：旧 `apps/reader-slice`、旧 `crates/xy-reader-*` 路径与 `XINGYUE_SLICE_SEED_SOURCES_DEMO`；当前对应 `apps/reader-desktop`、`xy-reader-app/store/model` 与 `XINGYUE_DESKTOP_SEED_SOURCES_DEMO`（`apps/reader-desktop/src/composition/bootstrap.rs:365`）。
- 不影响当前功能/测试；建议阶段 5 文档收口统一加旧→新映射注记，不改历史验收结论。与 GAP-002 同类，可合并处理。

## VS-03 观察项（非阻断，待 host-b 真实 UI 确认）

- **OBS-003（文案/可访问性）**：`apps/reader-desktop/ui/pages/SourcePage.slint` 返回图标 `description` 写「返回发现」，实际从书架/账户菜单进入返回书架、从发现进入返回发现；`SourceImportDialog` textarea 占位提到「或输入书源文件 / 网络地址」，但底部明确「当前支持 Legado JSON 数组或单对象；文件/网络导入暂未接入」。建议阶段 3/5 文案清理同步，不判 D。
- **OBS-004（体验观察）**：静态阅读 `bindings/source.rs` ①保存校验/存储失败时 `apply_source_snapshot` 会重新套用已保存基准，可能清空未保存表单输入；②导入成功时重置编辑基准并关闭详情，若存在未保存编辑未走「放弃修改？」确认。数据库状态正确、无脏写；待 host-b 真实 UI 确认后再决定是否另开 UX 优化，不判 D。

## host-b 复核补充（2026-12-27）

- host-b 在 Xvfb+openbox 真实桌面壳中完成 VS-01/VS-02 交互与持久化复核（41 张截图）：VS-01 全流程通过；VS-02 设置即时重排与重启保持通过，对齐/页边距/自动翻页确认不写 DB 且有界面说明。
- **GAP-001**：host-b 未自然触发设置重排失败，按要求未注入失败；阶段 0 保留 P2 登记。后续用户已确认修复，`XY-IMPL-058` 实施并由 host-b 复核通过（自动化覆盖失败回滚，真实 UI 正常路径无回归），已合入 `main 6c6eac7`。
- **OBS-001（非缺陷/口径观察）**：顶栏返回箭头与返回键共用 `reader_back`；chrome 可见时单击先收起 chrome（箭头随之隐藏），之后需要 Esc/返回键再按一次回书架。符合 `XY-ARCH-008` §返回语义第 5 条「阅读页先关工具栏，再按再按一次返回书架规则处理」；`apps/reader-desktop/src/bindings/reader.rs:1353-1385`。若希望桌面端箭头单击直接回书架，属产品交互口径调整，需另行确认，本轮不改。
- **OBS-002（已登记边界，非缺陷）**：滚动模式滚轮/拖动按 400ms 节流保存，最后停住后若不再触发滚动/拖动结束/滚动条释放/切章/退出，最后一次偏移可能未立即落盘；退出阅读前会立即保存。符合 `XY-IMPL-053` 进度章节「滚轮/拖动按 400ms 节流保存，滚动条释放、翻屏/切章前、退出阅读前立即保存」；host-b 重启前最后滚动已落盘（offset 981）。可列为后续 trailing save 体验优化，不作为本轮缺口。
- **B3/B4 受限**：host-b 无 Android NDK 与 `aarch64-linux-android` 目标，B3 11 crate check 未执行；无 `corpus/private/unique.json`，fixture 200 源未执行（`--check` exit 2）。均已如实登记，不冒充通过。

## 已登记为 C 级（不判缺口，阶段 3 继续核对是否有诚实说明）

- 阅读设置中的**对齐方式、页边距、自动翻页**仅为本地预览：`XY-PLAN-016 Phase 6A`/`XY-IMPL-050` 已登记，界面底部有说明（对齐/页边距不改实际排版；自动翻页未接真实翻页）。后续观察项：对齐/页边距点击时是否也需要即时 toast（当前仅静态说明，不单独列 D）。
- Phase 6B 阅读浮层边界：搜索仅当前章原文、缓存仅只读汇总+当前章状态、日志仅会话内不落库；按 `XY-ARCH-008`/`XY-IMPL-051` 已登记能力边界。
- 滚动模式：旧 `XY-IMPL-050` 的 toast 口径是历史；`XY-PLAN-015 Phase 7`/`XY-IMPL-053` 已实现并接入，不按旧记录判缺失。

## 当前优先级建议（供确认）

- 业务行为修复候选：阶段 0 仅 **GAP-001（P2）**，已由用户确认修复、复核并合入 `main 6c6eac7`（`XY-IMPL-058`）；VS-03 阶段 2 未发现新 D 级缺口，当前无待修业务行为缺口候选，继续排查 VS-04 等切片。host-b 的 OBS-001/OBS-002 与 VS-03 OBS-003/OBS-004 均不作为业务修复候选，待确认口径/阶段 3 文案清理。
- 文档/卫生项：GAP-002、GAP-003、GAP-004 可在最终汇总时一并收口，不与业务修复混提。
