# XY-IMPL-052：UI 改造 Phase 7 全量回归与文档收口实现记录 v1.0

- **日期**：2026-12-26
- **状态**：已完成（`XY-PLAN-016` 全阶段 Phase 0–7 完成）
- **依据**：`XY-PLAN-016 v1.0（补充 11）`、`XY-ARCH-008 v1.0`、`XY-DESIGN-005 v1.0`、`XY-DESIGN-006 v1.0（补充 6）`、`XY-SPEC-003 v1.5（补充）`、整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`
- **证据**：`docs/test/evidence/ui-redesign-20261226/phase7_regression.md`、`docs/test/evidence/ui-redesign-20261226/phase7-regression/`（33 张）及前序阶段 125 张

## 1. 目标与范围

在 Phase 0–6B 全部落地与收口后，对最终二进制做三尺寸（1280×800 / 880×640 / 720×520）主路径与关键交互回归，确认最终合并无破坏，完成 `XY-PLAN-016 §12` 对照清单勾验，并收口实现记录、设计/计划/索引/README/总览文档。

本阶段原则上**不改业务代码**；回归发现的问题仅记录（本轮未发现需阻断的回归）。实测对象为 Phase 6B 最后一次低内存构建生成的 `apps/reader-slice/target/debug/xingyue-reader-slice`（与最终源码一致，`ui_gate` / `cargo test` 通过）。

## 2. 回归范围与结果

### 2.1 本轮最终构建三尺寸实测（33 张证据）

- **1280×800**：
  - 书架（侧栏 4 项 + 头像 + 主题虫 + 卡片层次）、发现（fixture 填充态 + 空数据目录 default 空态）、订阅空态、首页（空态/示例推荐 + 三统计卡 + 最近阅读 + 本地读者 + 今日一句）、账户菜单 9 项；
  - 书源管理双栏 + 选择书源详情（五项规则校验、基本设置、发现分类开关、重置/保存）、设置与维护（外观 + 缓存概览 + 分 kind 行）；
  - 阅读页 chrome（豆沙/繁体转换/思源宋体/18px/行距 2.20）、三点菜单 6 项、换源弹层（无其他来源诚实空态）、目录抽屉（目录/书签、3 章、正倒序）、阅读设置抽屉首页（5 入口摘要）。
- **880×640**：书架 Rail、发现双栏、订阅空态、首页（fixture 含旧提示条）、账户菜单 9 项、书源管理双栏/详情可滚动、阅读页 chrome、三点菜单。
- **720×520**：书架 Rail、发现双栏压缩、订阅空态、首页、账户菜单 9 项、书源管理单列 + 详情模态、阅读页 chrome（第 1/7 屏）、三点菜单、阅读设置抽屉首页完整不溢出。
- **空数据目录默认态**：发现无源空态、订阅空态、首页推荐来自内置示例源；`main.rs::ensure_sample_book()` 无条件保证内置示例书存在（书架仍显示《星阅示例书》），登记为既有启动行为而非本轮回归。

### 2.2 前序阶段归档证据（125 张，同一代码路径）

- `phase1-shell/`（14）：根壳/共享控件/导航/账户菜单/首页。
- `phase2-shelf/`（3）：书架三尺寸。
- `phase3-discover/`（17）：发现双栏、分类、书单列表/网格、加载更多、窄屏书单页、空/错态。
- `phase4-subscription/`（18）：订阅双栏、动态分类、资源列表/网格、四类资源详情、文章/视频/音频/漫画/图片舞台、刷新失败态。
- `phase5-sources/`（22）：书源管理三尺寸、校验、编辑、重置/保存、导入弹窗、窄屏详情模态与内部滚动。
- `phase6a-reader-settings/`（21）：阅读设置首页 + 5 子页、豆沙主题、三滑杆重排、缩进、简繁转换、字体详情返回、窄高滚动、重启持久化。
- `phase6b-reader-layers/`（30）：搜索/缓存/日志三浮层三尺寸、空态/填充态/清理确认/日志清空/Esc/窄高滚动与最终焦点/toast 修复。

### 2.3 既有能力/边界复核

- **换源完整菜单/选项/分组/校验**：`XY-IMPL-044` 已归档（本轮 fixture 仅 1 个可用来源，换源仅见诚实空态；本轮未改 `ReaderSourceOptionSheet`/`ReaderSourceGroupSheet`/`book_switch.rs`）。
- **词典查词六态/长按选词**：`XY-IMPL-026` 已归档（本轮未改词典浮层/选区逻辑）。
- **字体详情/导入/下载**：`XY-IMPL-050` 已归档（本轮未改字体组件；live 网络下载测试保持 ignored 手动项）。
- **订阅四类舞台、发现分类书单分页、书源导入弹窗、账户菜单其他子页**：本轮未逐项重放交互，回归依据上述前序归档证据与最终构建下账户菜单/书源管理/路由返回冒烟；本轮无相关代码改动。
- **fixture 提示条**：fixture 首页出现 `JsonSource (search)：搜索词为空`，来自复制夹具中演示书源的历史搜索错误状态，不是本轮改动引入，不影响布局与操作；default 空数据目录首页无此提示条。

## 3. 门禁、构建与测试

- `python3 tools/ui_gate.py`：`ui_gate: app.slint=727 行；errors=0 warnings=0`（上限 760；无硬编码色值/字号）。
- 最终构建：`CARGO_INCREMENTAL=0 taskset -c 0 /home/user/.cargo/bin/cargo rustc -j 1 --manifest-path apps/reader-slice/Cargo.toml -- -C debuginfo=0 -C codegen-units=16 -C debug-assertions=off` → EXIT 0，3m27s（仅既有 `ReaderPage.slint ReaderAction` 未使用警告；因 cgroup 4GB OOM 限制采用低内存命令，详见 `XY-IMPL-051 §5`）。
- `CARGO_INCREMENTAL=0 taskset -c 0 /home/user/.cargo/bin/cargo test -j 1 --manifest-path apps/reader-slice/Cargo.toml`：`23 passed; 0 failed; 2 ignored`（ignored：live 字体下载、P015 Phase 6 性能基准）。
- 应用日志：除无 xdg user bus 的 `Error watching for xdg desktop settings...` 环境提示外无 panic/崩溃；进程全程存活。
- 行数：`ReaderPage.slint=1429`、`app.slint=727`（≤760）、`ReaderSearchSheet=388`、`ReaderCacheSheet=335`、`ReaderLogSheet=256`。

## 4. 文档收口

- `docs/engineering/XY-IMPL-051_*`（Phase 6B 实现记录）、`docs/engineering/XY-IMPL-052_*`（本文件）。
- `docs/design/XY-DESIGN-006_*`：升 `v1.0（补充 6）`；新增 §1.4 搜索/缓存/日志浮层规范；§3 菜单项、§4.7 关闭顺序、§6 验收项、§7 边界、§8 变更记录同步。
- `docs/plan/XY-PLAN-016_*`：升 `v1.0（补充 10/11）`；Phase 6B 标完成并追加实施状态、§12 对照清单全部回填、§16 补充 10（6B 实施结果）、§17 补充 11（Phase 7 结果）。
- `docs/design/XY-ARCH-008_*`、`docs/spec/XY-SPEC-003_*`：Phase 6B 段落已补，本轮修正 `XY-SPEC-003` 为实际投影/回调签名（`reader-cache-can-clear`、`reader-cache-current-cached`、`open-reader-cache`/`open-reader-search`/`reader-search-requested`/`reader-search-jump`/`open-reader-log`/`clear-reader-log`/`reader-dismiss-overlay` 等）。
- `README.md`、`00-项目文档总索引.md`：版本递增（索引 v4.75），顶部状态与文档地图增加 Phase 6B/7 完成说明。（后续：总索引已由 2026-12-27 同步升至 v4.76）
- `docs/guide/XY-OVERVIEW-001_*`：顶部补记 UI 整合原型改造 Phase 0–7 已完成与最新状态入口（文件版本沿用 v1.7，不重命名）。
- 证据说明：`phase6b_reader_layers.md`、`phase7_regression.md` 及其截图目录。

## 5. 验收清单口径与边界

- **已完成**：原型的根壳/首页/书架/发现/订阅/书源管理/阅读设置/阅读浮层页面与状态全部存在并有实现记录与截图；Production 默认路径无写死原型样例（示例书/示例源来自显式或既有内置夹具）；Token/架构门禁通过；三尺寸无溢出/遮挡；窄高内部滚动、焦点与 Esc 顺序已验证。
- **诚实边界/后续清单**：
  - 阅读搜索仅当前章原文匹配，无全书跨章检索；日志不持久化（最多 30 条）；缓存浮层无逐章明细与「缓存全部章节」；对齐/页边距/自动翻页仅本地预览；上下滚动模式按 `XY-PLAN-015` Phase 7 独立阶段尚未实现（设置中保留弱化入口 + toast）。**后续状态（2026-12-27）：已由 `XY-PLAN-015` Phase 7 / `XY-IMPL-053` 实现并接入 UI（`XY-DESIGN-006` 补充 7；`dfb7c46` / `332ebb4`），本条为 Phase 7 当时边界记录。**
  - 字体 live 下载/弱网/断网 retry 为手动 ignored 项；`apps/reader-slice` 仍为开发壳（非最终 Windows 安装包/Android 壳）。
  - Phase 7 最终构建未逐项重放订阅四类舞台/书源导入/账户菜单全部子页/词典六态等细交互，依据前序阶段归档证据；若后续需要“最终构建全交互走查”，建议在 Windows/Android 真机验收阶段（`XY-PLAN-010`）补一轮。
  - 全新数据目录仍由 `ensure_sample_book()` 生成内置示例书与示例推荐；如要求“完全空书架/空首页”需单列启动/后端切片。

## 6. 变更记录

| 日期 | 版本 | 说明 |
|---|---|---|
| 2026-12-26 | v1.0 | Phase 7 全量回归与文档收口：最终构建三尺寸实测 33 张 + 前序 125 张归档；`ui_gate` 727 行 0 error/0 warning、`cargo test` 23 passed/2 ignored；补齐 `XY-IMPL-051`/`052`、`XY-DESIGN-006 补充 6`、`XY-PLAN-016 补充 10/11`、`XY-SPEC-003` 签名修正、README/索引 v4.75、总览补记；登记剩余边界与未逐项重放清单 |
