# Phase 3 发现双栏定稿验证证据（2026-12-26）

## 验证口径

- 依据：`XY-ARCH-008`、`XY-DESIGN-005`、`XY-DESIGN-006`、`XY-PLAN-016 v1.0（补充 6）` 与整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`。
- 范围：仅 UI/Slint 与最小 Binder/Route 装配，不改 Core/Data/持久化。
- 运行环境：Xvfb `:101`（1920×1080）+ openbox；切片 `apps/reader-slice/target/debug/xingyue-reader-slice`；数据目录 `/tmp/ui-p3-data`，首次以 `XINGYUE_SLICE_SEED_SAMPLE=1` 写入示例源夹具。
- 夹具内容：示例源「星阅示例源」，3 个真实分类（热门推荐/最新上架/完结精选），现有分页大小每页 2 本、共 3 本（《苍穹剑录》《烟海行舟》《苍穹剑录（备用源）》）；不修改 Core 分页大小，不写死原型样例数据。

## 自动化门禁

| 检查 | 结果 |
|---|---|
| `python3 tools/ui_gate.py` | 通过：`ui_gate: app.slint=715 行；errors=0 warnings=0` |
| `cargo build --manifest-path apps/reader-slice/Cargo.toml` | 通过（仅既有 `ReaderPage.slint ReaderAction` 未使用警告） |
| `cargo test --manifest-path apps/reader-slice/Cargo.toml` | 通过：`23 passed; 0 failed; 2 ignored`（含新增 `navigation::tests::discover_explore_books_reconciles_to_wide_pane`） |

## 交互实测

### 1280×800（Large，双栏）

1. 初始进入发现页为双栏卡片：左栏搜索框 + 分组 + 书源列表；右栏居中空态提示（未自动选中书源、不伪造书单）。
2. 点击示例源后：右栏显示源名 → 3 个自适应分类胶囊 → 阴影分隔线 → 右侧列表/网格切换按钮；未选分类时显示「选择一个分类」空态。
3. 点击「热门推荐」：右栏内直接加载列表 2 本，行含 3:4 小封面、书名、作者 · 来源与类型胶囊；底部仅在还有分页时显示「加载更多」。
4. 切网格：同一批 2 本以卡片网格展示，列数随右栏宽度自适应；「加载更多」紧跟在卡片后，不被推到面板底部。
5. 点击「加载更多」：加载第 3 本后按钮自动隐藏（没有更多分页）。
6. 切「最新上架」：保留网格视图并刷新书单；再次点击同一书源行：回到默认列表视图。
7. 点击书行进入书籍详情，页头「← 发现」；返回后在右栏恢复已选分类、视图与书单，不丢失状态。
8. 点击书源行内 ✎：打开发现源编辑浮层，不误触选源；关闭浮层后状态不变。
9. 搜索框聚焦输入 `test` 回车：跳转搜索页并携带关键词，真实搜索空结果提示正常。

### 880×640（Expanded，双栏 + Rail）

1. 从 720×520 的书单整页（route 14）将窗口调到 880×640：路由自动归一为 `Discover`，由 80px Rail + 左栏 + 右栏组成双栏，无重复「发现/管理书源」页头。
2. 右栏保留此前已选分类与 3 本书（已加载全部），分隔线、视图切换与书单布局正常。

### 720×520（Compact，单栏）

1. 页头为「发现」+「管理书源」；搜索框、分组胶囊、单列书源折叠卡排布正常。
2. 展开书源卡：显示自适应分类胶囊及置顶/编辑/刷新轻量操作，无裁剪溢出。
3. 点击分类进入 route 14 独立整页书单：页头仅一套「← 发现 + 书名标题 + 刷新」，无重复页头与双重内边距；列表/加载更多正常，加载第 3 本后按钮隐藏。

## 截图

| 文件 | 状态 |
|---|---|
| `phase3-discover/discover-1280x800-initial.png` | 1280×800 初始双栏空态 |
| `phase3-discover/discover-1280x800-source.png` | 1280×800 选中源与分类区 |
| `phase3-discover/discover-1280x800-list.png` | 1280×800 列表书单 + 加载更多 |
| `phase3-discover/discover-1280x800-grid.png` | 1280×800 网格书单（2 本，加载更多紧随） |
| `phase3-discover/discover-1280x800-grid-loaded.png` | 1280×800 加载更多后 3 本、按钮隐藏 |
| `phase3-discover/discover-880x640-reconciled.png` | 880×640 从书单页缩回后自动并回双栏 |
| `phase3-discover/discover-720x520-expanded.png` | 720×520 窄屏展开书源与分类 |
| `phase3-discover/discover-720x520-books.png` | 720×520 独立整页书单（修复重复页头后） |
| `phase3-discover/discover-720x520-books-loaded.png` | 720×520 加载第 3 本后隐藏加载更多 |
| `phase3-discover/book-detail.png` | 书单进入详情页（`← 发现` 返回） |
| `phase3-discover/back-discover.png` | 返回发现右栏保留已选分类与书单 |
| `phase3-discover/edit-overlay-open.png` | 行内 ✎ 打开编辑浮层不误触选源 |
| `phase3-discover/search-submit.png` | 搜索框输入回车跳转搜索页 |

## 滚动修订补充（2026-12-26）

原实现整个右栏一个 `ScrollView`，源名与分类会随书单一起滚走；修订为源名/分类/分隔线/视图切换固定、仅书单区滚动。另按 `ScrollView` 固定预留的 12px（8px 滚动条 + 4px 间距）计算 `books-width`，避免右侧网格卡片被滚动条裁切。

| 文件 | 状态 |
|---|---|
| `phase3-discover/discover-840x520-grid-top.png` | 840×520 网格书单顶部，右侧出现纵向滚动条且卡片未被裁切 |
| `phase3-discover/discover-840x520-grid-scrolled.png` | 840×520 滚到底部「加载更多」，头部保持固定 |
| `phase3-discover/discover-840x520-list-loaded.png` | 840×520 列表加载第 3 本后超出视口可滚 |
| `phase3-discover/discover-1280x800-list-fixed-header.png` | 1280×800 固定头部与仅书单区滚动后的列表布局 |

门禁复跑：`ui_gate` 通过（`app.slint=715；0 warnings`）、切片 `23 passed; 2 ignored`、`cargo build` 通过。

## 实测中修正的问题

1. 右栏空态提示图标/按钮偏左：`ContentEmptyTip` 改用居中 `HorizontalLayout` 包裹。
2. 右栏源名与分类之间出现巨大空白：右栏源名 `Text` 未设高度被纵向布局拉伸，固定为 28px 高并垂直居中。
3. 分类/网格容器被 Flexbox 纵向拉伸，导致上方空白与「加载更多」落底：用显式 `categories-height`/`grid-height` 计算，避免依赖自动撑开。
4. 720 窄屏书单页出现双重页头与双重内边距：`DiscoverPage` 增加 `full-page-books` 分支，在该状态隐藏自己的页头与 padding，由 `ExploreBooksPage` 接管整页。
5. 宽屏发现源列表尾部菜单存在溢出层级风险：改为行内 ⇧/⇩/✎/↻ 轻量操作按钮，避免浮层被裁切；编辑仍打开原 `SourceEditorOverlay`。

## 已知边界

- 宽屏选择分类不推独立 Route；窄屏保留 route 14；跨断点重新挂载时列表/网格视图回到默认列表（本地视图状态边界，符合 Phase 3 方案“默认列表；切分类保留；切书源回默认列表”）。
- 未自动选中首个书源，也不伪造「全部」分类；右栏未选分类时显示简洁空态，选中后加载真实分类书单。
- 置顶/刷新按钮与编辑保存仅完成接线与打开验证，未在 Phase 3 单独做逐按钮回归（留待 Phase 7 全量回归）；本次未逐一实测失败候选/网络错误场景，错误态沿用现有错误 banner 与提示组件。