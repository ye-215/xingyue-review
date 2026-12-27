# 02 UI 改造增量 × 后端闭环矩阵（阶段 0 骨架 + 阅读页校准）

- 口径：逐项列出 UI 改造新增/变更的页面、浮层、控件或回调，判定它落到「既有业务闭环 / 合法本地预览 / 后端缺口 / 文档证据偏差」。
- 本轮只校准阅读页（VS-01/VS-02）相关 UI；其余模块列待排查清单，阶段 3 逐项填表。host-b 已完成阅读页真实 UI 复核（41 张截图），本表已合并其结论。
- 基础事实：`ReaderUi` 74 个回调已 **74/74** 绑定到 Rust（`host-a/ui_callback_inventory_20261227.txt`）；但“回调已绑定”不等于“业务已落库/闭环”，仍需逐项核对。
- 状态同步（2026-12-27）：本表为阶段 0 审计快照；阅读设置失败回滚 GAP-001 已由 `XY-IMPL-058` 修复、host-b 复核通过并合入 `main 6c6eac7`。

## 1. 阅读页（校准）

| UI 增量项 | UI 位置 | 回调/Binder → 后端 | 判定 | 说明 |
|---|---|---|---|---|
| 阅读页进入/返回书架 | `ReaderPage.slint`；书架打开入口 | `ShelfUi.open-book` → `bindings/bookshelf.rs:412` → `open_reading_async`；返回 `leave_reader_session` 保存进度 | A（host-b 实测通过） | 对应 VS-01；见 `01_slice_audit_matrix §2` |
| 翻页/切章并保存进度 | `ReaderPage` 底栏/手势/章节按钮 | `ReaderUi` 翻页/章节回调 → `bindings/reader.rs:1439-1460`、`:1388` → `ReaderFeature` + `save_progress` | A（host-b 实测通过） | 12 项集成测试覆盖 Host 语义；host-b 真实翻页/切章/退出/重启通过 |
| 目录、书签入口、三点菜单 | `ReaderPage` 顶栏/目录浮层 | `ReaderUi` 对应回调已绑定；目录章节跳转走 `ReaderOpenTarget::Anchor` | A（本轮仅核对回调绑定，业务细节归 VS-08/阶段 2） | 不把未逐条核对的业务直接判 D；阶段 2 VS-08 复核 |
| 阅读设置抽屉首页 + 主题/字体/排版/简繁/翻页五子页 | `ReaderSettingsSheet.slint`、`ReaderLayoutSettings.slint`、`ReaderFontSettings.slint`、`ReaderScriptSettings.slint` | 回调 → `bindings/settings.rs` → `ReaderSettingsFeature` → `ReaderSettingsRepository` + `ReaderFeature::apply_settings` | A（主链路，host-b 实测通过）/ D-P2（失败回滚 GAP-001，已修复复核合入） | 成功路径闭环且 host-b 逐项实测通过；阶段 0 发现重排失败时持久化/current/字体 provider 未回滚，已由 `XY-IMPL-058` 修复并复核合入 `main 6c6eac7`，见 `03_gap_register.md` |
| 阅读主题（含豆沙）即时重排并保存 | `ReaderSettingsSheet` 主题子页 | `ReadingTheme` → `commit_settings` → `apply_settings_to_window` → `RenderTheme` → 页图刷新 + 设置保存 | A（host-b 实测通过） | 成功路径静态追溯与 host-b 豆沙主题实测通过 |
| 字体选择/字体包详情/导入入口 | `ReaderFontSettings.slint`、字体详情 | `bindings/fonts.rs:96 apply_font_by_id` → 字体 provider + `run_settings_action(set_font_family)` | A（成功路径，host-b 实测通过）/ GAP-001（失败回滚，已修复复核合入） | host-b 实测思源宋体真实下载、落盘、应用并即时变为宋体；失败 active 回滚已由 `XY-IMPL-058` 修复复核并合入 `main 6c6eac7`；缺字回退/导入属 `XY-PLAN-015` 字体方案独立范围 |
| 对齐、页边距 | `ReaderLayoutSettings.slint` | 仅本地状态；无后端字段消费 | C（合法本地预览，已登记） | 底部说明可见；host-b 实测仅本地 UI 变化、不写 DB；`XY-PLAN-016 Phase 6A`/`XY-IMPL-050` 记录为预览 |
| 自动翻页 | `ReaderSettingsSheet.slint` | 仅本地开关；未接入真实自动翻页 | C（合法本地预览，已登记） | 界面明示「尚未接入真实翻页」，host-b 实测 toast 提示且不写 DB |
| 字距/行距/段距/缩进滑杆 | `ReaderLayoutSettings.slint` | 回调 → `set_letter_spacing_em`/`set_line_height`/`set_paragraph_spacing_em`/`set_first_line_indent_em` | A（host-b 实测通过） | 模型范围规整单测通过；host-b 真实调整字距/行距/段距/缩进并即时重排 |
| 简繁转换 | `ReaderScriptSettings.slint` | `set_script_mode`/`set_script_convert` → 设置持久化 → 排版文本层（`XY-PLAN-015`） | A（host-b 实测通过） | host-b 实测简繁开关与繁体模式后正文即时显示繁体；转换算法实现归 PLAN-015 验证 |
| 搜索/缓存/日志浮层（Phase 6B） | `ReaderSearchSheet`、`ReaderCacheSheet`、`ReaderLogSheet` | 搜索当前章/缓存汇总/会话内日志均由既有/新增 Feature 支撑；回调已绑定 | C（已登记边界：搜索仅当前章原文、缓存只读汇总、日志不落库） | 以 `XY-ARCH-008`/`XY-IMPL-051` 已登记边界为准，不判 D；host-b 已实测缓存浮层真实汇总与清理确认；搜索/日志交互细节归阶段 3 复核 |
| 词典查词浮层（VS-21） | `ReaderText` 选区层、`ReaderDictionarySheet` | `DictionaryFeature` 六态；回调已绑定 | A（回调和状态静态通过，业务细节归阶段 2 VS-21） | 本轮不重复下结论；host-b 注册表盘点已确认回调绑定 |
| 滚动模式 | 阅读设置翻页子页 | `XY-PLAN-015 Phase 7`/`XY-IMPL-053` 已接入 | A（历史口径，host-b 实测可用） | host-b 实测滚动模式滚轮/滚动条/进度保存/重启恢复；不按旧 `XY-IMPL-050` 的 toast 记录判缺 |
| `HomeUi.open_home_discover` 未绑定 | `HomePage.slint` 发现入口 | `app.slint:420` 直接调用 `ExploreUi.navigate-discover()`（已绑定） | E-P2（无用户可见断链） | 未使用的 global 声明；清理归文档/UI 卫生项，不判 D |

## 2. 阅读页观察项（host-b 实测后判定，不改代码）

| 观察项 | 实测现象 | 判定/依据 |
|---|---|---|
| 顶栏返回箭头单击行为 | chrome 可见时单击箭头与返回键共用 `reader_back`：先收起 chrome，箭头随之不可见；之后需 Esc/返回键两次（toast 确认）回书架 | **符合现行文档，不判 D**：`XY-ARCH-008` §返回语义第 5 条明确「阅读页先关工具栏，再按再按一次返回书架规则处理」；`bindings/reader.rs:1353-1385`、`1562`。如产品希望桌面箭头单击直接回书架，属于交互口径调整，需另行确认，本轮不改 |
| 滚动模式 400ms 节流保存 | 滚轮/拖动按 400ms 节流保存；最后停住后若不再滚动/释放滚动条/切章/退出，最后一次偏移不会立即落盘；退出阅读前会立即保存 | **已登记实现边界，不判 D**：`XY-IMPL-053 §3` 明确「滚轮/拖动按 400ms 节流保存，滚动条释放、翻屏/切章前、退出阅读前立即保存」；host-b 重启前最后滚动已落盘（offset 981）。若需增加 trailing save 可列为后续体验优化，非本轮缺陷 |

## 3. 其余 UI 模块待排查清单（阶段 3）

> 以下各模块仅列出待核对范围，本轮**未**做业务闭环判定；由阶段 3 逐项落到五层追溯表。

- 书架/分组/编辑态/批量操作/更新目录/书源入口（VS-12/17）
- 发现页、搜索与找书（VS-16/04）
- 订阅源、分类动态拉取、资源直达（VS-05）
- 书源管理、规则管理、替换净化、换源（VS-03/09/10/11）
- 本地导入、添加 URL、导出与诊断（VS-13/15）
- 目录/书签/三点菜单/统计与首页续读（VS-07/08/14/20）
- 维护页/缓存/备份恢复/日志（VS-06/18）
- 应用外观基础设置与账户菜单（VS-19；桌面 4 项侧栏 + 头像菜单、窄屏 5 项的响应式断点关系）
- 词典查词业务闭环（VS-21）
- 所有 Slint 本地状态专项审计（区分 B 合法预览 / D 假闭环 / E 文案缺失）

## 4. 机械盘点补充

- 根窗口 6/6 callback 已由 Rust `on_*` 绑定。
- `export global` 总 226 个 callback（去重 221），Rust handler 229；唯一未绑定 `HomeUi.open_home_discover` 已核对为未使用声明。
- 后续阶段 3 需把“回调已绑定”进一步细化为“有真实 Feature/用例/仓储/证据”或“合法本地预览”，避免以绑定数代替闭环结论。