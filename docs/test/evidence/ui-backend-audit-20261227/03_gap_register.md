# 03 缺口与观察项登记（阶段 0 + VS-01/VS-02 校准 + VS-03 复核）

- 排查阶段只登记、不修改业务代码/UI/schema；修复优先级与批次由用户确认。
- 状态同步（2026-12-27）：阶段 0 原判保留作审计快照；GAP-001 已经用户确认由 `XY-IMPL-058` 修复、host-b 复核通过并合入 `main 6c6eac7`。
- 判定：`D` 后端缺口/假闭环；`E` 文档/证据偏差；`C` 已知能力边界（不是缺陷）。阶段 0 登记 1 个 P2 行为缺口（GAP-001，已修复关闭）与 2 个 P2 文档/UI 卫生项；VS-03 阶段 2 新增 `GAP-004`（E-P2 文档旧路径/旧环境变量名）及 host-b 真实 UI 发现的 **GAP-005/006/007（P2）**；OBS-003/OBS-004 已按 host-b 实测更新。
- **2026-12-27 规划状态同步（历史）**：GAP-005/006/007 已整理修复方案、规范约束与主机 A/B 资源分工，见 `docs/plan/XY-PLAN-018_VS03书源缺口GAP-005至007修复方案_v1.0.md`；该规划阶段未改业务代码。
- **2026-12-27 当前状态同步（修复完成）**：GAP-005/006/007 修复已由 `XY-IMPL-059` 完成，主机 A 实施+轻量验证（`task/vs03-gap-fix-a` @ `9f9ad46`，含桌面壳格式修正）、主机 B 全量/真实 UI 复核（`task/vs03-gap-fix-b` @ `d35cab4`，桌面壳 28 passed/2 ignored、根 410 passed/1 failed 既有 root 权限项、`nobody` 7/7 有效 411/0、25 张截图全部通过）、独立干净集成工作树复验并合入 `main`；三项已关闭，VS-03 审升级为 A；OBS-003/OBS-004②/GAP-004 经用户确认三项一起暂停（2026-12-27，保留登记、不纳入当前范围），下一片按 `XY-PLAN-017` 推进 VS-04 找书加书架。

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

**建议修复方向（历史；GAP-001 后续已按 `XY-IMPL-058` 修复关闭）**：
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
- 主机 A 未在 4 GiB 环境执行桌面壳完整测试/根全量；host-b 初检已回传（`remote-vs03-b.md`）：自动化全绿、真实 UI 49 张截图主链路通过但发现 GAP-005/006/007；初检阶段暂不关闭为 A，修复方案整理为 `XY-PLAN-018`（**后已由 `XY-IMPL-059` 修复并复核关闭，见 GAP-005/006/007 状态**）。

## GAP-004（E，P2，文档）：VS-03 实现/UI 记录仍使用旧目录与旧环境变量名

- `XY-IMPL-003 v1.0`（及 `XY-IMPL-049 v1.0`）写于旧壳阶段：旧 `apps/reader-slice`、旧 `crates/xy-reader-*` 路径与 `XINGYUE_SLICE_SEED_SOURCES_DEMO`；当前对应 `apps/reader-desktop`、`xy-reader-app/store/model` 与 `XINGYUE_DESKTOP_SEED_SOURCES_DEMO`（`apps/reader-desktop/src/composition/bootstrap.rs:365`）。
- 不影响当前功能/测试；建议阶段 5 文档收口统一加旧→新映射注记，不改历史验收结论。与 GAP-002 同类，可合并处理。

## GAP-005（D，P2，已修复关闭）：宽屏保存/再导入后陈旧列表 index 导致详情与 toast 错指另一条书源（host-b F1）

- **关联切片/UI**：VS-03；宽屏 `SourcePage`/`SourceDetailPane` 保存与导入成功路径。
- **现象**：编辑 A（保存前 index=1）保存后 DB 正确更新，但列表按 `updated_at DESC` 把 A 移到顶部；Binder 仍用旧 index 重选，右侧详情切到 B，toast 显示「已保存『VS03测试书源乙』」。再导入同样按旧 `current_edit` 重选，详情错指 B。窄屏保存后关闭模态不触发。
- **根因**：`crates/xy-reader-store/src/database/stores/source_store.rs:13` 排序为 `manual_order ASC, updated_at DESC, name ASC`；`apps/reader-desktop/src/bindings/source.rs:659-718`（保存）与 `:530-543`（导入）在 `apply_source_snapshot` 后用保存前列表下标重选，toast 用 `window.get_edit_name()`（可能已被重选后的另一书源覆盖）；`apply_source_snapshot` 对可见编辑项会 `apply_source_select(current_edit)` 重载基准。数据库本身正确、无脏写。
- **证据**：`remote-vs03-b.md §5 F1`、截图 `remote-vs03-b-21_a_saved_5checks.png`、`remote-vs03-b-33_reexport_success_toast.png`。
- **建议**：更新前记录稳定 `source_id`，快照后用 `source_id` 定位并重选；toast 使用提交的 `edit.name.trim()`；导入成功按原 `source_id` 恢复选中或明确清空；**行内启停同样推进 `updated_at`，须一并按当前编辑项 `source_id` 重定位**；补「删除/更新导致排序变化」的 Binder/UI 回归测试。**建议在 VS-03 产品验收前修复**（方案见 `XY-PLAN-018`，后已按 `XY-IMPL-059` 修复关闭）。

**规划（2026-12-27，历史）**：修复设计、测试和主机分工见 `XY-PLAN-018 §3.1`；主机 A 实施并做应用层/Binder 单测，主机 B 真实 UI 复核（保存/再导入/行内启停重排）。

**状态（2026-12-27 修复关闭）**：`XY-IMPL-059` / `XY-PLAN-018` 已实施：新增 `source_selection.rs`（稳定 `source_id` 定位与单测）、`source_projection.rs`；保存/导入/行内启停写后先按 id 对齐再投影，toast 用写前捕获名称；`source.rs` 737→677 行。主机 A `a_source_ready` 3 passed（含重排稳定 id 测试）；主机 B 真实 UI 复核保存重排、再导入重排、行内启停+脏态确认均未串源并重启保持（`docs/test/evidence/vs03-gap-fix-20261227/remote-b.md` 截图 06～09、23～24），无新增 D/E。

## GAP-006（D/E，P2，已修复关闭）：保存校验/唯一键错误暴露内部前缀与 SQLite 信息，且重置/筛选后旧错误重现（host-b F2）

- **现象**：空名称保存显示 `invalid input: 书源名称不能为空`；重复 URL 显示 `storage error: UNIQUE constraint failed: book_sources.source_url`。随后点「重置」横幅消失，但切换筛选/搜索时旧错误横幅再次出现。
- **根因**：`BookSourceFeature::update_source` 直接存 `error.user_message()`（`crates/xy-reader-app/src/features/source/mod.rs:121-139`），`ReadingError::user_message()` 对 `InvalidInput`/`Storage` 直接 `to_string()`（`crates/xy-reader-model/src/error.rs:13-37`）；导入路径 Binder 已剥离前缀但保存路径未处理。重置仅清窗口错误，未调 `SourcesFeature::clear_error()`；筛选/搜索 `snapshot()` 会重新投影 Feature 的 `last_error`。
- **证据**：`remote-vs03-b.md §5 F2`、截图 `24_save_empty_name_error`、`25_duplicate_url_error`、`26_filter_enabled`、`27_filter_disabled_detail_closed`、`47_recheck_clears_error`。
- **建议**：Data/Store 边界把唯一键冲突翻译为领域可读原因（如「书源地址已存在，请更换后重试」），Feature 按动作映射安全中文文案，SQLite/解析技术细节仅写日志；重置/搜索/筛选/切换/关闭导入统一 `clear_error()`；补错误文案与重置/筛选回归测试。

**规划（2026-12-27，历史）**：精确映射、日志与测试见 `XY-PLAN-018 §3.2`；保持 `ui/**` 错误条布局与文案样式不变，不改全局 `ReadingError::user_message()`。

**状态（2026-12-27 修复关闭）**：`XY-IMPL-059` 已在 Store 边界映射唯一约束/不存在原因到安全中文，导入适配器非法 JSON 固定中文，Feature 按加载/保存/导入映射安全文案、技术细节只进日志，Binder 在重置/搜索/筛选/选择/开闭关导入/重新校验统一清错。主机 A `a_source_error_messages` 2/0；主机 B 真实 UI 复核空名称/重复 URL 仅中文且无 SQL 细节、DB 原值不变、重置/筛选/搜索/切换/重开导入/重新校验后旧错不重现、非法 JSON 固定中文（`remote-b.md` 截图 02～04、10～17）。

## GAP-007（D/体验，P2，已修复关闭）：720×520 窄屏 toast 覆盖详情模态底部「重置/保存修改」并吞掉首次点击（host-b F3）

- **现象**：窄屏详情模态底部操作按钮 y≈466，toast 固定 `height-54px` 覆盖按钮；点「重置」后立即点「保存修改」只触发 toast 关闭，需再点一次才保存。
- **证据**：`remote-vs03-b.md §5 F3`、截图 `44_narrow_reset_toast.png`、`45_narrow_after_save.png`；`apps/reader-desktop/ui/pages/SourcePage.slint:238-241`。
- **建议**：模态打开时按安全区避让底部「重置/保存修改」操作行，并恢复整合原型 `.toast{pointer-events:none}` 的非拦截语义；补窄屏交互回归测试；已随 GAP-007 修复关闭。

**规划（2026-12-27，历史）**：只改 `SourcePage.slint` 的 toast 几何与命中区，保留原视觉 token/4s Timer；详细公式、约束与主机 B 验收步骤见 `XY-PLAN-018 §3.3`、`§5.4`。

**状态（2026-12-27 修复关闭）**：`XY-IMPL-059` 在 `SourcePage.slint` 按模态/宽屏右栏操作行避让并移除 toast `TouchArea`（对齐整合原型 `pointer-events:none`），保留 4s Timer 与既有 token；`SourcePage.slint=276`、`app.slint=741` 未动。主机 B 真实 UI 复核 720×520 toast 位于操作行上方（约 y=410–443）、显示期间单击一次「保存修改」即成功、4s 自动消失、宽屏不遮挡（`remote-b.md` 截图 06、18～20、25）。

## VS-03 观察项（host-b 实测后更新）

- **OBS-003（已确认，非阻断，文案/可访问性）**：`SourcePage.slint` 返回图标 `description` 写「返回发现」，实际从书架/账户菜单进入返回书架（`03`→`04`）；导入弹窗占位提到「或输入书源文件 / 网络地址」，底部明确「文件/网络导入暂未接入」。建议阶段 3/5 文案清理同步，不判 D。
- **OBS-004（host-b 更正）**：①静态担心的“保存失败清空表单”**真实 UI 未复现**，校验/唯一键失败后输入均保留，撤销该观察；②未保存编辑时打开导入无「放弃修改？」确认，导入成功未保存文本被直接丢弃（DB 无脏写，`32b`/`33`）**已确认**，建议与 GAP-005 一并决定是否复用「放弃修改？」确认，不判 D。
- 非阻断小观察：分组保存后展示按数据库/字符排序；移除分组后 `book_source_groups` 保留无成员旧分组（列表/详情不可见）；可在阶段 3/5 评估清理，不影响功能。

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

- 业务行为修复：**GAP-001、GAP-005、GAP-006、GAP-007 均已修复关闭**（GAP-001 见 `XY-IMPL-058`，GAP-005/006/007 见 `XY-IMPL-059`；后者经主机 B 复核并合入 `main`，VS-03 审升级为 A）。
- 可选项经用户确认三项一起暂停（2026-12-27，保留登记）：OBS-003（文案/可访问性）、OBS-004②（导入成功前未保存确认）、GAP-004（历史文档路径/旧环境变量名注记）；本轮未混入；host-b 的 OBS-001/OBS-002 不作为业务修复候选。
- 文档/卫生项：GAP-002、GAP-003、GAP-004 可在最终汇总时一并收口，不与业务修复混提。
