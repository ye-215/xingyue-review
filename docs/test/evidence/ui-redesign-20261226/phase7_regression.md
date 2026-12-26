# Phase 7 全量回归与文档收口实测证据（2026-12-26）

- 环境：`vm`，Xvfb `:99` 1920×1080；三尺寸窗口通过数据目录 `window-state.conf` 设为 1280×800、880×640、720×520。
- 数据：
  - **fixture**：`/home/user/ui-p7-data`（由 Phase 6A fixture 复制，含《星阅示例书》3 章、豆沙主题、繁体 + 繁简转换开启、思源宋体、6 个演示书源与 1 条章节缓存等填充数据；用于三尺寸主路径与浮层回归）。
  - **default**：`/home/user/ui-p7-empty`（全新空目录，不设任何 `XINGYUE_SLICE_SEED_*` 环境变量；用于验证生产默认空态：发现无可用发现源、订阅空态、首页编辑推荐来自内置示例源；`main.rs::ensure_sample_book()` 当前无条件保证内置示例书存在，因此书架仍显示《星阅示例书》，属既有启动行为）。
- 本轮在**最终构建二进制**上重新走查；各阶段细项交互沿用对应阶段同一代码路径的既有归档证据（`phase1-shell/`、`phase2-shelf/`、`phase3-discover/`、`phase4-subscription/`、`phase5-sources/`、`phase6a-reader-settings/`、`phase6b-reader-layers/`，共 125 张），不重复复制。
- 应用日志除 `Gtk-WARNING` 同类的 `Error watching for xdg desktop settings...`（无 xdg user bus 的环境提示）外无 panic / 崩溃；进程全程存活。

## 1280×800（fixture + default 空态）

- 书架：侧栏 4 项（书架/发现/订阅/首页）+ 顶部头像 + 左下主题虫；页面 head「书架」；分组页签「全部 1 / 默认 1」；3:4 卡片、卡面/封面层次、标题/作者/章数信息（`1280x800-01-shelf.png`）。
- 发现（fixture）：双栏；左搜索框 + 全部/备用书源/默认书源 chips + 源列表（内置/编辑/刷新）；右栏空态「从左侧选择发现源」（`1280x800-02-discover-fixture.png`）。
- 发现（default 空态）：无可用发现源空态 +「管理书源」入口，左栏仅「全部」（`1280x800-02-discover-empty.png`）。
- 订阅：空态（尚无订阅源 + 添加订阅按钮 + 左右双栏空态说明），无溢出（`1280x800-03-subscription-empty.png`）。
- 首页：继续阅读空态 + 今日阅读/阅读目标/数据概览三统计卡 + 最近阅读 + 本地读者 + 今日一句 + 编辑推荐 3 张（`1280x800-04-home.png`）。
- 账户菜单：9 项（书源管理/规则/字典规则/设置/备份/外观/缓存/诊断/应用信息）+ 图标/副标题；面板 300×370 完整不越界（`1280x800-05-account-menu.png`）。
- 书源管理：双栏（左列表 6 条 + 搜索/筛选/启停，右「选择左侧书源」空态）；进入详情显示规则校验 5 粒胶囊（搜索✓/详情✓/目录✓/正文✓/发现 部分）、基本设置表单、发现分类开关、重置/保存；「重新校验」可用（`1280x800-06-sources.png`、`1280x800-06b-source-detail.png`）。
- 设置与维护：应用外观（主题模式/字体缩放/封面/密度）+ 缓存概览（1 条 3.7 KB）+ 分 kind 行，内容区可滚动（`1280x800-07-settings.png`）。
- 阅读页（fixture：豆沙 + 繁体转换 + 思源宋体，第 1/3 屏）：顶栏返回/书名居中/⋮，章节条与本地示例按钮，底栏左右翻页圆钮、进度条、搜索/目录/设置；正文真实重排（`1280x800-08-reader-chrome.png`）。
- 三点菜单：标题「阅读菜单」+ 当前书源/章节；6 项（换源/刷新/离线缓存/添加书签/重新分段/日志）副标题与原型一致（`1280x800-09-reader-menu.png`）。
- 换源弹层：顶部 ⋮/⚙/换源/↻/☰；当前无其他可用书源时显示诚实提示「暂无其他可用书源」+ 筛选 + 空态（`1280x800-10-source-switch.png`）。
- 目录抽屉：宽 340px、目录/书签双页签、3 章当前章高亮、正序/倒序按钮、底部说明（`1280x800-11-toc-drawer.png`）。
- 阅读设置抽屉：首页 5 入口摘要（豆沙/思源宋体/18 px · 2.20 · 左对齐/繁体 · 转换开启/覆盖翻页）+ 恢复默认 + 说明（`1280x800-12-reader-settings.png`）。

## 880×640（fixture）

- 书架：Rail 模式（72px 图标栏）+ 3:4 卡片、封面层次与标题/作者/章数（`880x640-01-shelf.png`）。
- 发现：双栏（左 280px 源栏 + 右内容栏），chips 与源行操作完整（`880x640-02-discover.png`）。
- 订阅：空态双栏不溢出（`880x640-03-subscription.png`）。
- 首页：继续阅读（星阅示例书 · 星阅）+ 三统计卡 + 最近阅读；顶部出现 fixture 旧提示条 `JsonSource (search)：搜索词为空`（来自演示书源搜索配置的历史错误，未影响布局与后续操作，非本轮回归）（`880x640-04-home-fixture.png`）。
- 账户菜单：9 项完整（`880x640-05-account-menu.png`）。
- 书源管理：双栏；左列表内滚动；右详情可滚动，底部「重置 / 保存修改」位于内部滚动末端（与 Phase 5 结论一致）（`880x640-06-sources.png`、`880x640-06b-source-detail.png`）。
- 阅读页 chrome：顶栏/章节条/底栏完整，第 1/5 屏；搜索/目录/设置可达（`880x640-07-reader-chrome.png`）；三点菜单 6 项完整不越界（`880x640-08-reader-menu.png`）。

## 720×520（fixture）

- 书架：Rail + 单列卡片完整（`720x520-01-shelf.png`）。
- 发现：双栏压缩仍可用，左栏 240px 源列表 + 右空态；无横向溢出（`720x520-02-discover.png`）。
- 订阅：空态双栏（`720x520-03-subscription.png`）。
- 首页：继续阅读 + 三统计卡；页面可纵向滚动，同样带 fixture 旧提示条（`720x520-04-home-fixture.png`）。
- 账户菜单：9 项完整落在 720×520 内不越界（`720x520-05-account-menu.png`）。
- 书源管理：单列全宽列表（`720x520-06-sources.png`）；选择书源进入居中详情模态（带返回、遮罩、内部可滚动）（`720x520-06b-source-detail.png`）。
- 阅读页 chrome：顶栏/章节条/底栏（左右圆钮 + 进度 + 搜索/目录/设置）完整；第 1/7 屏（`720x520-07-reader-chrome.png`）。
- 三点菜单：面板 300×? 完整落在视口右上，不遮挡底栏按钮，6 项可读（`720x520-08-reader-menu.png`）。
- 阅读设置抽屉：首页 5 入口 + 恢复默认 + 两行说明完整落于右侧 360px 抽屉内，不溢出（`720x520-09-reader-settings.png`）。

## 重点交互与已知回归核对

- **阅读搜索/缓存/日志**：最终构建下三尺寸实测见 `phase6b_reader_layers.md`（搜索当前章真实匹配/6 条/空态/跳转/重开保留；缓存真实汇总/当前章门控/二次确认清理/禁用淡化；日志真实会话记录/清空/不持久化；720 窄高面板 412px 与 toast 间距、三浮层 Esc 焦点锚点）。
- **阅读设置**：最终构建下 1280/720 打开首页摘要与豆沙/字体/排版/简繁/翻页摘要一致，三尺寸不溢出；各子页交互与重排见 `phase6a_readersettings.md`（同一代码路径，Phase 6B 未改设置组件）。
- **换源 / 目录 / 书签 / 词典 / 字体详情**：当前 fixture 仅 1 个可用来源，换源显示诚实空态；目录抽屉与三点菜单正常；完整换源菜单/选项/分组/校验与词典六态见 `XY-IMPL-044`/`XY-IMPL-026` 归档（本轮未改这些组件）。
- **订阅四类舞台、发现分类书单分页、书源导入弹窗、规则/备份/诊断等账户菜单子页**：最终构建上未逐项重放交互，回归依据前序阶段同一路由/组件的归档证据（`phase3-discover/`、`phase4-subscription/`、`phase5-sources/`）与本轮账户菜单/路由返回冒烟；本轮未发现代码路径改动。
- **默认空态说明**：全新目录下书架仍显示《星阅示例书》、首页编辑推荐含示例源卡片，来自既有 `ensure_sample_book()` 默认初始化（`main.rs`）；不属于本阶段新增行为，已在此登记口径，后续如要求“完全空书架”需单列后端/启动切片处理。
- **fixture 提示条**：`880x640-04-home-fixture.png`、`720x520-04-home-fixture.png` 顶部红色提示条 `JsonSource (search)：搜索词为空` 来自复制夹具中演示书源的历史搜索错误状态（`JsonSource` 演示规则搜索词为空），刷新/切换后可清；不影响主流程，本轮未改。

## 门禁 / 构建 / 测试

- `python3 tools/ui_gate.py`：`ui_gate: app.slint=727 行；errors=0 warnings=0`。
- 最终低内存构建（因 cgroup 4GB 限制使用）：`CARGO_INCREMENTAL=0 taskset -c 0 /home/user/.cargo/bin/cargo rustc -j 1 --manifest-path apps/reader-slice/Cargo.toml -- -C debuginfo=0 -C codegen-units=16 -C debug-assertions=off` → EXIT 0（3m27s；仅既有 `ReaderPage.slint ReaderAction` 未使用警告）。
- `CARGO_INCREMENTAL=0 taskset -c 0 /home/user/.cargo/bin/cargo test -j 1 --manifest-path apps/reader-slice/Cargo.toml`：`23 passed; 0 failed; 2 ignored`。
- 证据：本目录 33 张（1280×800 14 张、880×640 9 张、720×520 10 张）+ 前序阶段 125 张。