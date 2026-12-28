# XY-PLAN-022：Windows 真机问题与网页到前端链路缺口统一修复方案 v1.0

> 状态：**第一～四波 WIN-001～010 首版与 CHAIN-01/02/04 首轮修复已落地·待 Windows 真机复核**（2026-12-28 更新；CHAIN-05 后置为独立阶段；剩余收尾与独立平台能力项见 [`XY-PLAN-023`](XY-PLAN-023_剩余链路缺口与平台能力修复方案_v1.0.md)）
>
> 规划基线：`main @ ba02f12 docs(windows): 登记 WIN-010 内置字体下载失败原因不明`（已同步 Gitee / GitHub）
>
> 范围：Windows 真机问题 `WIN-001`～`WIN-010`（均已登记·待统一修复）+ 网页拉取到前端显示链路缺口 `CHAIN-01`～`CHAIN-05`（本方案新登记为规划项，不占用 WIN 编号，不改变原 WIN 状态）
>
> 本文记录修复方案、约束、实现参考、验收与自查记录；原规划落库时不改业务代码，现按用户确认的批次执行（schema v11、`Cargo.lock` 不变，未新增依赖）。

## 1. 目标、范围与停止线

### 1.1 目标

1. 以统一方案收口 Windows 真机已登记的 `WIN-001`～`WIN-010`：每条都有根因、落位、实现方式、测试、真机复验与边界，不再逐条零散修补。
2. 把上一轮排查出的“网页拉取 → 前端显示”关联缺口（真实发现、真实订阅正文、远程封面、文件工具、网络兼容与内嵌图片）明确分层：哪些并入本轮，哪些作为后续独立阶段，哪些明确不做。
3. 把架构、UI 架构/设计、数据契约、工程门禁与文档治理约束集中成可核对清单，实施时不再反复争论口径。
4. 参考 Legado 系、legado-rust-engine、TRNovel、LNReader 等同类项目的职责划分与交互/字段组织方式，明确“借鉴什么、不照搬什么”。
5. 形成可直接分波次执行的步骤、每步核查项、测试命令、Windows 真机复验清单与回退点。

### 1.2 纳入项

| 阶段 | 项目 | 说明 |
|---|---|---|
| 本方案第一～四波 | `WIN-001`～`WIN-010` | Windows 真机当前登记清单，全部纳入可执行修复范围 |
| 本方案第三波 | `CHAIN-01` 真实订阅文章正文抽取、`CHAIN-02` 远程封面下载/缓存/显示、`CHAIN-03` 最小文件工具端口（支撑 WIN-007） | 用户已明确追问“从网页拉取到前端显示有没有缺”，且属于当前 UI 能直接暴露的断点，建议随本轮收口 |
| 本方案后续独立阶段 | `CHAIN-03` 完整文件工具（保存对话框/目录/多选/拖拽/Android SAF）、`CHAIN-04` 剩余网络兼容（WebView 挑战/zstd/multipart/socks 代理）、`CHAIN-05` 阅读页内嵌图片与资源规则 | 纳入统一路线图和设计边界；本轮按用户明确范围先落 CHAIN-04 第一优先项 + http/https 代理 + deflate + 诊断摘要；WebView 按 `XY-ARCH-009` 1.0 仍占位，CHAIN-05 明确后置独立阶段，不与当前批次混做 |

### 1.3 不做与停止线

- 不新增 crate、不新增第三方依赖、**不改 `Cargo.lock`**；`windows-sys` 若需启用已有包的其他 feature，先确认不改变 `Cargo.lock`，否则改用现有 PowerShell/标准库路径。
- **schema 仍为 v11、无 `0012+` 迁移**；`loginUrl`/`loginUi`/`loginCheckJs`/`coverDecodeJs` 等未建模字段不得为了表单编辑而临时加列。
- 不以夹具/演示数据冒充真实链路成功：真实发现失败不回落 `FixtureExploreSource`；真实订阅正文抓取失败不回落占位段落；远程封面失败显示占位；书源导入失败保留原校验口径。
- 不引入 WebView/WebView2 依赖、不新增 Cargo 依赖；WebView 挑战、zstd/multipart 与 socks 代理不混入本轮，按 `XY-ARCH-009` 保留明确 Unsupported/降级。CHAIN-04 已落地项为 connect_timeout、http/https 代理、deflate（reqwest 已有 feature，`Cargo.lock` 未变）、DNS/TLS/连接超时/代理错误分类与最近网络失败诊断摘要。
- 不改 `apps/reader-desktop/ui/app.slint` 的 760 行冻结上限（当前已 760 行，**一行都不能再加**）；新文件 ≤400 行，存量迁移旧文件不得靠继续增长解决。
- 不重写 Git 历史、不 force push；本轮文档提交同步推送 `origin`（Gitee）与 `github` 的 `main`。
- 不把“已写方案/已改代码”当成“已关闭”：所有 WIN/CHAIN 项最终关闭以自动化、门禁与 Windows 真机复验证据为准。

### 1.4 完成判定

- `WIN-001`～`WIN-010` 均通过对应自动化测试、门禁与 Windows 真机复验（见 §8），问题登记状态由“已登记·待统一修复”改为“已修复·真机复核通过”后才算关闭。
- 第三波链路项在本地回环/集成测试与 Windows 真机验证中，真实书源发现、书源文件/URL 导入、内置字体下载、真实订阅文章、远程封面五条链路均有可见成功证据与失败安全提示。
- `ui_gate`、`engine_gate` v1.6、根/桌面 `cargo fmt --check`、`git diff --check`、schema v11、`Cargo.lock` 不变、新文件行数全部通过。
- 文档同步完成：`01_issue_register.md`、`03_gap_register.md`、`XY-PLAN-021` 指针、`00-项目文档总索引.md`、`README.md`、必要时 `XY-IMPL-*` 实现记录与证据索引同步更新。

## 2. 基线核查与问题总账

### 2.1 仓库与门禁基线（2026-12-28 核查）

| 项目 | 现状 | 核查命令/证据 |
|---|---|---|
| 仓库/分支 | `/home/user/Doubao/chats/38461405970773506-integration`，`main @ ba02f12`，工作树干净 | `git status --short`；`git log --oneline -5` |
| 目标架构 | 11 个 `xy-reader-*` + 2 壳 `apps/reader-desktop`/`apps/xy-doctor` | `python3 tools/engine_gate.py` → v1.6，members=15，目标 11/11，0/0 |
| UI 门禁 | `app.slint=760` 行，已达冻结上限；`ui_gate` 0 errors / 1 warning（上限告警） | `python3 tools/ui_gate.py` |
| 数据 schema | v11，最后迁移 `0011_normalize_book_groups.sql`，无 `0012+` | `ls crates/xy-reader-store/src/database/migrations` |
| 行数边界 | 新文件 ≤400 行；`app.slint` 冻结 760；存量迁移文件 300 宜拆 / 600 评审且不得继续增长 | `XY-ARCH-007 §2.8`、`ui_gate`/`engine_gate` |
| 关键文件行数 | `SourcePanels.slint` 788、`DiscoverPanels.slint` 678、`BookshelfPage.slint` 736、`SourcePage.slint` 276、`bindings/source.rs` 682、`bindings/bookshelf.rs` 1119 | `wc -l` 实测 |

### 2.2 WIN-001～WIN-010 总表

| 编号 | 优先级/类别 | 现象 | 根因（已核查） | 修复波次 | 核心验收 |
|---|---|---|---|---|---|
| WIN-001 | P1 体验/打包 | Windows release 启动出现黑色控制台 | `apps/reader-desktop/src/main.rs` 缺 `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` | 第一波 | release 启动无控制台；debug 保留控制台 |
| WIN-002 | P1 UI 图标 | 全应用大量 Unicode 符号图标显示方框 | `Theme.font-ui`（Noto Sans CJK SC）缺符号字形且未逐字符回退；符号散落各 Slint 组件与 `app.slint` | 第二波 | 全应用无方框；`ui_gate` 增加符号图标回归检查 |
| WIN-003 | P1 交互 | 阅读页顶栏「←」不能直接回书架 | 顶栏复用 `reader-back()` 多段返回/二次确认，未直达 `reader_back_to_shelf` | 第一波 | 顶栏点击直达书架；Esc/系统返回保留多段语义 |
| WIN-004 | P1 滚动 | 发现页左栏书源多时无法滚动 | `DiscoverSourcesPanel` 在 `ScrollView` 内并列两个条件切换的 `VerticalLayout`，未形成单一内容子项 | 第一波 | 30+ 书源宽/窄屏可滚动到末尾并操作 |
| WIN-005 | P1 真实源 | 真实书源报「发现源适配器尚未接入」 | `bootstrap.rs` 注入仅支持 `fixture://` 的 `FixtureExploreSource`；缺 `NativeExploreSource` 与 `SyncSource::explore_categories` | 第三波 | 真实源分类/书单可加载；失败不回落夹具；详情键可打开详情 |
| WIN-006 | P1 入口/行为 | 书架搜索只过滤本地书架 | 书架搜索按钮展开内联 `search-row` 调本地过滤；已有全局搜索页/`NativeBookDiscovery` 未接 | 第一波 | 书架搜索入口跳全局搜索并聚焦；搜「大明」走在线搜索 |
| WIN-007 | P1 书源导入 | 导入书源只有 JSON 粘贴框，缺文件/网络 | 绑定直接把文本交给 `parse_legado_json`；平台缺文件选择/读取端口；网络能力未接导入 | 第三波 | 粘贴/文件/`http(s)` 三路径导入成功；超限/非 JSON/网络失败中文提示 |
| WIN-008 | P2 布局 | 右栏「规则校验」占首屏，应移到底部 | `SourceDetailPane` 的 `VerticalLayout` 子项顺序为 标题→规则校验→基本设置→发现分类→操作 | 第一波 | 最终顺序为 标题→页签/表单→操作→规则校验（无页签时 基本设置→发现分类→操作→校验） |
| WIN-009 | P1 书源编辑 | 右栏缺「基本/搜索/发现/详情/目录/正文」页签与字段表单 | 模型已有 `rule_*_json`、`header_json`、`js_lib`、`concurrent_rate` 等但 UI 未读写；`BookSourceEdit` 仅基本字段 | 第四波 | 6 页签切换、字段读写、未知键保留、未支持字段只读 `---`、保存/重置/切源/校验正常 |
| WIN-010 | P1 字体下载 | 内置字体下载失败且原因不明 | 主地址与许可证均在 GitHub/raw 且 `mirrors` 为空；许可证单独下载失败拖垮安装；缺阶段诊断；超时 120s | 第三波 | 主地址失败自动走实测镜像；许可证内置；失败阶段诊断可见；SHA-256 原子落盘不变 |

### 2.3 关联链路缺口（CHAIN-01～CHAIN-05）总表

| 编号 | 链路环节 | 现状/根因（已核查） | 归属阶段 | 方案摘要 |
|---|---|---|---|---|
| CHAIN-01 | 订阅文章正文显示 | `bootstrap.rs` 注入 `FixtureArticleContent`；仅当 RSS/Atom 条目自带 `content` 才真实，否则生成示例段落；没有真实文章页正文抽取 | 第三波（建议纳入本轮） | 新增真实 `ArticleContentPort` 实现与组合路由；优先用 feed 自带正文；无正文时按 `article.link` 抓取并保守抽取正文；失败明确提示、不伪造段落 |
| CHAIN-02 | 远程封面显示 | `bindings/shelf_covers.rs` 对 `http(s)` 封面直接返回空；只支持本地路径/`file://`；无远程下载缓存解码 | 第三波（建议纳入本轮） | 新增远程封面加载/缓存；`xy-reader-net` 下载 + 大小/类型/超时限制 + 缓存目录 + 失败占位 + 后台回填；接入书架/详情/发现/订阅封面 |
| CHAIN-03 | 文件工具端口 | `xy-reader-platform` 仅 `fonts/picker.rs::pick_font_file`；无通用打开/保存/目录/多选/拖拽；本地 TXT 只支持手输路径；Android 未接 SAF | 第三波只做最小文本文件选择/读取；完整端口列后续 | 抽通用 `platform/files`：`pick_text_file`/`read_text_limited` 先行；后续补 `pick_files`/`pick_save_path`/原子写/目录/多选/拖拽/Android SAF |
| CHAIN-04 | 网络兼容与诊断 | `xy-reader-net` 核心完整；`proxy` 与 `webView` 在 `apply_url_options` 标 Unsupported；无 deflate/zstd/multipart；挑战仅分类检测不求解；连接超时/DNS 未细化；诊断可见性不足 | 后续独立阶段（需确认是否扩大 1.0 范围） | 先补连接超时/结构化诊断/UI 摘要；代理、WebView 挑战、压缩与 multipart 单独立项评估依赖/平台边界；WebView 仍按 `XY-ARCH-009` 1.0 占位 |
| CHAIN-05 | 阅读页内嵌图片/资源规则 | 阅读页纯文本分页渲染；`imageStyle`/图片解密/资源规则在解析/存储层存在但未在前端渲染内嵌图片 | 后续独立阶段（需确认） | 文本模型增加图片块/资源引用，复用图片缓存与请求头/Cookie；渲染层与分页缓存键适配；需更新排版/数据契约与设计规范后再立项 |

### 2.4 已核对代码定位

- 壳与入口：`apps/reader-desktop/src/main.rs`、`apps/reader-desktop/src/composition/bootstrap.rs`、`apps/reader-desktop/src/bindings/{source,bookshelf,reader,fonts,shelf_covers}.rs`、`apps/reader-desktop/src/ui_model.rs`。
- UI：`apps/reader-desktop/ui/app.slint`、`ui/page_ui.slint`、`ui/routes/SourceRoute.slint`、`ui/pages/{SourcePage,BookshelfPage,ReaderPage,DiscoverPage}.slint`、`ui/components/{SourcePanels,DiscoverPanels,PaperControls,ContentCards,AppNavigation,AppTopBar,ReaderSettingsSheet,ReaderSearchSheet,SubscriptionPanels}.slint`。
- 探索/发现：`crates/xy-reader-store/src/explore/{explore_source_port,fixture_explore_source,repository}.rs`、`crates/xy-reader-source/src/{sync.rs,pipeline/search.rs,pipeline/list.rs}`。
- 书源模型/导入/存储：`crates/xy-reader-model/src/source/book_source.rs`、`crates/xy-reader-store/src/source/import_adapter.rs`、`crates/xy-reader-store/src/database/stores/source_store.rs`、`crates/xy-reader-app/src/features/source/mod.rs`、`crates/xy-reader-app/src/source/usecases/update_book_source.rs`。
- 订阅/封面/文件/字体/网络：`crates/xy-reader-model/src/subscription/{ports/article_content_port.rs,subscription_article.rs}`、`crates/xy-reader-store/src/subscription/article_fixture.rs`、`crates/xy-reader-net/src/{client.rs,request.rs,feed/fetch.rs,feed/html.rs}`、`crates/xy-reader-platform/src/fonts/{spec.rs,download.rs,manager.rs,picker.rs,state.rs}`、`crates/xy-reader-platform/Cargo.toml`。

## 3. 文档约束总表

> 本节是实施时的“硬约束索引”。实现细节与既有文档冲突时，以文档为准；需要变更文档口径时先改文档/ADR并复核，再改代码。

### 3.1 架构与模块边界约束

| 文档 | 关键约束 | 本方案落点 |
|---|---|---|
| `docs/design/XY-ARCH-005_主路径边界与模块职责_v1.2.md` | 页面/UseCase/端口/适配器边界清晰；Feature 持有业务状态，禁止 UI 复制状态机；源/订阅/发现走端口，页面不直接访问网络/存储 | WIN-005 走 `ExploreSourcePort`；CHAIN-01 走 `ArticleContentPort`；WIN-007 导入由用例编排，Binder 不直接抓 URL；CHAIN-02 封面走独立缓存端口 |
| `docs/design/XY-ARCH-007_目录组织与模块划分规范_v2.0.md` | 目标 11 个 `xy-reader-*` + 2 壳白名单；新文件 ≤400 行；存量迁移文件不得继续增长；禁用 `utils.rs`/`helpers.rs`/`common.rs`/`misc.rs`；不新增 crate/依赖；`xy-reader-app` 默认只依赖 `xy-reader-model` | 新增 UI 组件拆分为 `PaperIcon.slint`、`SourceRuleForm.slint` 等 ≤400 行文件；新 Rust 模块按域拆分；`SourcePanels`/`DiscoverPanels`/`app.slint` 不扩张；不改依赖 |
| `docs/design/XY-ARCH-008_多平台UI架构规范_v1.0.md` | UI 与业务分离、单向数据流；`.slint` 不 import/调用 SQLite/HTTP/文件系统/Repository；Binder 只投影 PageUiState 与转发 Intent；长耗时任务不阻塞 UI 线程；Slint 属性只由 Rust 注入，回调向上 | WIN-002/004/006/008/009 全部纯 UI/投影改动；WIN-007 文件选择/网络读取、WIN-005 引擎调用、CHAIN-01/02 抓取均在后台任务/UseCase/端口完成；不给 `app.slint` 加行 |
| `docs/design/XY-ARCH-009_平台能力矩阵与适配边界_v1.0.md`（正文 v1.2） | 能力矩阵是平台现状唯一来源；未验收保持 🟡/⬜；1.0 不引入 WebView 依赖，浏览器挑战仅 `UnsupportedBrowserSolver` 占位；Windows 系统文件选择器/字体回退/SQLite 锁需单独验收；文件选择属 Platform + Host，Feature 不拼路径 | CHAIN-03 文件选择/读取落 `xy-reader-platform`，WIN-007 平台层提供选择/读文件，Host/App 编排；CHAIN-04 代理/WebView/deflate/zstd/multipart 不冒充已支持；完成后同步能力矩阵证据 |
| `docs/design/XY-ARCH-010_源与规则执行架构_v1.1.md` | 源解析/规则编译/执行/调度分层；真实源失败映射结构化 `SourceFailure`，不回落夹具；缓存指纹与源更新失效；订阅/发现端口在模型层，网络在 `xy-reader-net` | WIN-005 复用 `explore_categories`/`explore_books` 与 `detail_key_for`，不重写规则；WIN-007 网络文本抓取复用 `xy-reader-net`，结果送既有 `LegadoBookSourceImport`；CHAIN-01 复用 `NetHttpFetcher`/HTML 文本工具 |
| `docs/design/XY-ARCH-011_横切与非功能架构规范_v1.1.md` | UI 线程任何 >16ms 操作移后台；网络/解析/导入必须有 deadline/超时；取消协作生效，取消不写失败缓存、不弹错误；错误结构化、用户文案与技术细节分离、日志脱敏（不打印正文全文/Cookie/Token/密码）；不 panic 跨边界 | WIN-007/005/010、CHAIN-01/02 均后台化 + 超时/大小上限 + 取消/代次 + 中文安全文案；字体失败详情只进诊断/日志；规则表单保存失败保留草稿 |
| `docs/compat/XY-COMPAT-001_Legado兼容性契约_v0.5.md` | 外部 Legado 字段名/JSON 结构仅在适配器边界出现，不扩散到 Core 语义；未知字段不得静默丢弃；JS/规则能力按既定支持边界执行 | WIN-009 读写 `rule_*_json` 时用 `serde_json::Value` 合并、保留未知键；WIN-007 三路径统一走 `LegadoBookSourceImport::parse_legado_json`；WIN-005 复用现有引擎兼容语义 |

### 3.2 UI 架构与界面设计约束

| 文档 | 关键约束 | 本方案落点 |
|---|---|---|
| `docs/design/XY-DESIGN-004_页面主路径与功能分层_v1.2.md` | 页面主路径/功能分层固定；书架搜索属全局搜索入口，不重新定义为主路径外弹窗；书源管理属「我的/书源」二级页面 | WIN-006 路由到已有全局搜索页；WIN-007/008/009 保持书源管理页面归属与入口不变 |
| `docs/design/XY-DESIGN-005_桌面自适应界面设计_v1.0.md` | 桌面 W1、断点与双栏布局；发现/订阅/书源管理双栏；窄屏用编辑 Sheet；不改变信息层级与命中区 | WIN-004 仅修正 ScrollView 内容结构；WIN-008/009 宽屏右栏可滚动、窄屏编辑弹层可滚到全部字段与校验区；WIN-006 不改变书架布局 |
| `docs/design/XY-DESIGN-006_纸墨阅读界面设计规范_v1.0.md` | 纸墨设计 token、圆角、间距、颜色、字级、按钮尺寸、无障碍标签；图标不得依赖缺失符号字体；缺后端用诚实空态；阅读页以当前实现为准 | WIN-002 图标几何/尺寸/颜色对齐现行原型与纸墨 token，保留按钮命中区和无障碍标签；WIN-008/009 延续右栏卡片/输入框/按钮样式，不新增硬编码颜色/字号 |
| `docs/design/ui-prototype-paper-ink-integrated-v1.html`（纸墨原型 v9 / 整合原型） | 现行视觉/交互参考：书架搜索 `focusSearch()` 进全局搜索；导入书源 `iyOpenImportSourceModal` 含虚线文件区+「选择文件」+文本输入；书源右栏、页签与校验 visual；仅交互视觉参考，不接后端；与规范冲突先确认口径，不删减原型能力 | WIN-006/007/008/009 按原型交互还原；WIN-007 文件拖拽区原型能力保留，若本轮未实现 Windows 拖拽则界面标注“当前支持选择文件/粘贴路径与 URL，拖拽后续完善”（不删除区块）；WIN-002 几何参照原型内联 SVG |
| `docs/plan/XY-PLAN-015_排版内置优先与单一真源改造实施方案_v1.0.md`（补充 12） | 系统默认 + 三款按需下载字体（思源宋体 SC 地区子集、霞鹜文楷 GB、霞鹜文楷屏幕版 GB）；**安装包不内置字体文件**；SHA-256 校验、`.part` 原子落盘、应用内镜像源、下载/缺字只回退系统默认；不做字体合规提示（字体下载页除外） | WIN-010 内置的是 OFL 许可证文本而非字体文件；主地址+实测镜像按序尝试；自定义镜像源设置落应用内；哈希不符换源；缓存键含字体文件指纹/回退链指纹不变 |
| `docs/plan/XY-PLAN-016_UI界面按整合原型改造实施方案_v1.0.md`（补充 12） | 最终 UI 与最新整合原型一致，同时遵守 `XY-ARCH-008` + `XY-DESIGN-005/006`；原型页面/区块/弹窗/浮层/状态全部纳入，不删减；缺数据不写死演示值 | WIN-002/004/006/007/008/009 均保留原型区块/状态；缺字段只读 `---` 不伪造值；真实失败用诚实错误/空态 |
| `docs/plan/XY-PLAN-017_UI改造后端闭环与垂直切片复核排查方案_v1.0.md` | UI 改造必须形成“页面/回调→Binder→用例/端口/存储”闭环；真实 UI 与自动化证据双轨；未真机复核不宣称关闭 | 本方案每项都写明 UI→Binder→UseCase/Port→实现/存储链路；Windows 真机复验后才关闭 WIN 项 |
| `docs/plan/XY-PLAN-021_UI后端缺口第一批修复方案_v1.0.md` | 已确认口径、批次划分、证据与门禁边界；§19 为 WIN 登记；原型差异先注记后完善 | 本方案承接 §19，细化落地；更新 §19 指针；不覆盖/不删除既有 GAP/OBS 登记 |

### 3.3 数据、接口与兼容约束

| 文档 | 关键约束 | 本方案落点 |
|---|---|---|
| `docs/spec/XY-SPEC-001_数据模型与互通协议规范_v0.7.md` | 领域模型字段语义、序列化/时间/ID 口径；schema v11 冻结 | WIN-009 只读写已有模型字段；CHAIN-01/02 不新增表/列，缓存复用既有缓存目录/`CacheKind::Image`/`Article`（如落地）；字体不新增模型 |
| `docs/spec/XY-SPEC-003_内部接口契约_v1.5.md` | Core 端口/结构化错误/取消/时间预算契约；外部字段名不得穿透 Core | 新增 `ArticleContentPort` 路由/封面端口/文件端口沿用模型层端口约定；`ExploreSourcePort` 适配在桌面组合根；`BookSourceEdit` 扩展/规则保存命令保持事务一致 |
| `docs/spec/XY-SPEC-004_功能验收清单_v0.1.md` | 功能验收需有可执行用例与真实结果，不以静态检查代替 UI 验收 | §8 给出自动化、门禁、模拟网络与 Windows 真机四层验收，区分“静态可判”和“真机必验” |
| `docs/spec/XY-SPEC-005_XY-IR规则引擎规格书_v0.2.md` | 规则字段语义/HTML/JSON/JS 求值与错误阶段；探索/搜索列表复用规则执行 | WIN-005 直接调用现有 `explore_categories`/`explore_books`，不引入第二套解析；WIN-009 仅保存/读取 JSON，不改规则编译器 |
| `docs/spec/XY-SPEC-002_排版引擎规格书_v0.3.md` | 分页/页帧/字体指纹缓存键契约 | WIN-010 不改排版契约，只改下载输入/诊断；CHAIN-05 若启动需单独立项更新本规格 |
| `docs/engineering/XY-ENG-001_代码与命名规范_v1.1.md` | Rust/Slint 命名、模块职责、禁止万能文件、注释与错误处理规范 | 新增文件命名/落位按域；修复代码补必要注释（尤其规则 JSON 合并、镜像回退、失败阶段） |
| `docs/engineering/XY-ENG-002_架构门禁与CI检查规范_v1.1.md` | 根/桌面 `cargo fmt --check`、`ui_gate.py`、`engine_gate.py` v1.6、行数/依赖矩阵、`git diff --check`、证据留存 | 每波提交前必跑；新脚本检查尽量并入现有 `ui_gate.py`/`engine_gate.py`，不新造分散门禁 |

### 3.4 证据与文档治理约束

- 所有 WIN/CHAIN 实施记录写入 `docs/test/evidence/windows-real-machine-20261228/` 或对应批次证据目录，保留命令、退出码、日志/截图；真机产物更新 SHA-256 与 run id。
- 状态词严格区分：“已登记·待统一修复”→“已实现·待真机复核”→“已修复·真机复核通过”；无真机证据不得写“已关闭”。
- 文档索引与版本：新增本方案后 `00-项目文档总索引.md` v5.49→v5.50，`README.md` 顶部摘要与文档表同步；`03_gap_register.md`、`01_issue_register.md` 顶部方案指针同步；不修改归档文档。
- 外部镜像/真实源可用性必须实测后固化，不凭记忆写死；不能实测的只作候选并在证据中说明。

## 4. 外部同类项目参考与借鉴

> 目的：借鉴职责划分、字段组织、降级策略与交互流程，**不照搬 Android/Kotlin/RN 的宿主实现，不复制与星阅架构冲突的依赖**。以下结合既有调研结论与公开实现结构归纳，实际编码以本地代码与 `XY-COMPAT-001` 语义为准。

| 项目 | 可借鉴实现方式 | 星阅落位 | 不照搬 |
|---|---|---|---|
| Legado（原版 / MD3 版） | ① 书源规则按 `ruleSearch` / `ruleExplore` / `ruleBookInfo` / `ruleToc` / `ruleContent` 分组，书源管理用页签承载大量字段；② 书源导入同时支持粘贴 JSON、本地文件、网络 URL/分享文本；③ 发现页按源拉分类再按分类分页拉书单；④ 封面/图片走内存+磁盘缓存，失败占位、请求可带 Referer/Header；⑤ 遇到 JS 挑战/特殊网络有 WebView/代理等降级路径 | WIN-005 发现适配器映射；WIN-007 导入三路径；WIN-009 六页签与 JSON 保留；CHAIN-02 封面缓存与占位；CHAIN-04 列后续能力清单 | 不照搬 Android 全局 Context/WebView/OkHttp 依赖；不把 Legado Java 类结构搬进 Rust；本方案不实现 WebView/代理 |
| legado-with-MD3 | ① 按功能域拆分源管理/发现/订阅/阅读/设置，UI 与数据仓库分层；② 源编辑表单字段多时用分组/页签而非单页堆叠；③ 用户可见失败原因与校验状态（搜索/详情/目录/正文/发现）分离展示 | WIN-008/009 右栏结构与真实验证胶囊；WIN-005 源级错误归属；模块落位遵守 `XY-ARCH-005/007` | 不照搬其 Gradle/Kotlin 模块与 Compose 结构；UI 只以星阅现行纸墨原型为准 |
| legado-rust-engine | ① Rust 引擎把网络、规则解析、JS 求值、源调度与缓存分层，以端口隔离宿主；② 真实源失败结构化归类，不让错误直接穿透 UI；③ 订阅/发现列表复用统一规则执行 | WIN-005 不重写解析，补 `SyncSource::explore_categories` 适配；WIN-010/CHAIN-01/02 网络请求统一走 `xy-reader-net`；错误映射用 `SourceFailure`/`ReadingError` | 不引入其额外运行时/依赖；不改星阅现有 11 crate 依赖矩阵与五段管线 |
| TRNovel | ① 书源适配器按搜索/发现/详情/目录/正文窄接口隔离，单源失败不影响其他源；② 真实源列表/封面/正文加载失败有明确占位或重试，不伪造内容；③ 书源规则字段集中管理便于校验 | WIN-005 适配器只做端口桥接与错误归一；CHAIN-01 抓取失败明确报错不生成假段落；CHAIN-02 封面失败占位 | 不复制其 UI 形态与脚本插件模型；不改变星阅端口契约 |
| LNReader | ① 插件式源适配器职责窄、搜索/发现/详情/章节统一返回结构；② 阅读器按内容模型渲染，文本/图片/资源按类型分流；③ 远程图片/封面异步加载与缓存，失败回退占位 | WIN-005 的 `ExploreBook`/`detail_key` 映射；CHAIN-02 异步封面；CHAIN-05 未来 “内容块/资源引用” 设计参考 | 不照搬 JS 插件运行时与 WebView 抓取；CHAIN-05 仅作后续设计参考，不在本轮实现内嵌图片 |
| KOReader / foliate-js（见 `XY-ARCH-001`） | 文档模型、分页/渲染与视图组件解耦，图片/样式在渲染层按内容模型处理 | CHAIN-05 后续把图片块纳入文本模型与渲染/分页缓存键的设计依据 | 不把其整套排版/渲染模型迁入；星阅排版以 `XY-SPEC-002` 与 Parley 主链路为准 |

**借鉴结论**：本轮真正需要“参考其他项目”的落点是——**书源字段分组与 JSON 保留（WIN-009）、导入三路径（WIN-007）、发现适配器（WIN-005）、封面缓存与占位（CHAIN-02）、真实正文抽取（CHAIN-01）、字体多源回退与诊断（WIN-010）**；其余图标/返回/滚动/搜索入口/右栏顺序是星阅自身 UI 缺陷，按本方案与现行原型直接修，不引入外部实现。

## 5. 总体分层与装配设计

### 5.1 目标数据流（本轮结束后）

```text
Slint UI (pages/components, 只读投影 + callback)
  → desktop Binder（AsyncTasks / generation / 生安全中文文案）
    → App UseCase / Feature（源/发现/订阅/字体/书架状态）
      → Core Port（ExploreSourcePort / ArticleContentPort / BookSourceImportPort / FontTransport）
        → 组合根适配（Desktop composition）
          ├─ Fixture*（仅 fixture:// 测试/演示显式路径）
          ├─ NativeExploreSource（xy-reader-source 引擎）
          ├─ RealArticleContent（xy-reader-net 抓取 + 抽取）
          ├─ RemoteCoverCache（xy-reader-net + 缓存/原子写）
          └─ 文件读取（xy-reader-platform::files）
```

### 5.2 各层职责与禁止项

| 层 | 本轮职责 | 禁止 |
|---|---|---|
| Core 模型 `xy-reader-model` | 维持/扩展现有端口：探索、文章正文、封面缓存、书源编辑命令、文件选择契约（最小）、字体下载失败结构化模型 | 不引入 HTTP/Slint/SQLite/平台路径；不把 `loginUrl` 等外部字段提升为领域字段 |
| App `xy-reader-app` | 组合路由（真实/夹具按 scheme 分流）、导入/规则保存用例编排、封面/正文用例、字体候选下载逻辑（可在平台实现，由 binder 调用） | 不直接依赖 `xy-reader-net`/`xy-reader-store` 实现 crate（`xy-reader-app` 默认只依赖 model） |
| Data `xy-reader-store` | 继续做 `LegadoBookSourceImport`、源/发现/订阅仓库；必要时扩展 `BookSourceRepository::update_source` 支持规则字段一次性事务保存 | 不依赖 `xy-reader-net`/`xy-reader-source`；不新增迁移 |
| Engine `xy-reader-source` | 提供 `SyncSource::explore_categories`/优化 `explore_books` 端口包装；保持规则/缓存/健康度语义 | 不改规则编译器/五段管线语义；不依赖 store/UI |
| Net `xy-reader-net` | 提供受限文本/图片 GET、订阅真实文章抓取与 HTML 文本抽取、连接超时/诊断补齐 | 不做 UI 文案；不依赖 store/UI；不引入 WebView/新 crate |
| Platform `xy-reader-platform` | 新增通用 `files` 最小端口（本地文件选择/读取）；字体下载候选回退/镜像/许可证/失败阶段逻辑与测试；不承载 HTTP | 不把字体业务逻辑留在 binder；不新增 crate；不静默越过 `Cargo.lock` |
| Desktop composition `apps/reader-desktop/src/composition/` | 注入 `CompositeExploreSource`/真实文章/封面缓存/文件选择；`bootstrap.rs` 按 `fixture://` vs `http(s)` 分流 | 不在 Binder 里写业务规则；不在 UI 线程抓取/读大文件 |
| Slint UI | 只做投影、交互与视觉；`PaperIcon` 矢量组件、`SourceRuleForm` 新表单、布局修正 | 不写业务判断/数据访问；不扩大 `app.slint`；不引入硬编码颜色/字号 |

## 6. 分项修复设计

### 6.1 WIN-001：Windows release 控制台窗口

- **落位**：`apps/reader-desktop/src/main.rs` 顶部（模块注释后、`use` 前）加 `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`。
- **实现**：仅入口属性；debug 保留控制台便于日志/panic；release 切 GUI 子系统。
- **测试/验收**：Windows 本地 `cargo build --release` 或 GitHub Actions `windows-build` 生成新 exe，双击启动只出现星阅主窗口，窗口列表无控制台；原有功能可正常操作。桌面 `cargo check` 通过。
- **边界**：不改 UI/schema/依赖/`Cargo.lock`。

### 6.2 WIN-002：全应用 Unicode 符号图标 → 矢量图标

- **落位**：
  - 新增 `apps/reader-desktop/ui/components/PaperIcon.slint`（≤400 行；如图标路径较多拆 `PaperIconGlyphs*.slint`，每个 ≤400 行），不向 `app.slint` 新增行。
  - 替换组件：`AppNavigation.slint`、`AppTopBar.slint`、`app.slint`、`BookshelfPage.slint`、`ReaderPage.slint`、`ReaderSettingsSheet.slint`、`ReaderSearchSheet.slint`、`DiscoverPanels.slint`、`SourcePanels.slint`、`SubscriptionPanels.slint`、`PaperControls.slint`、`ContentCards.slint`、`ExploreBooksPage.slint` 及 grep 到的所有符号图标位置。
  - **`app.slint` 零净增特殊处理**：`app.slint` 已 760 行冻结，既不能加 `import { PaperIcon }` 也不能加 prop/callback。账户菜单图标二选一：① 把账户菜单区块拆到新组件 `ui/components/AccountMenu.slint`（≤400 行，由 `app.slint` 替换调用，`app.slint` 行数净减）；② 若拆分会牵动过多投影，则在该文件内用内联 `Path` 替换现有符号 `Text` 且保持不增行。提交前必须先验 `wc -l app.slint <= 760`。新增 prop/callback 放 `page_ui.slint` 或页面/组件本地。
- **图标模型**：
  - 语义枚举（Slint `enum` 或 `int` 常量）覆盖：导航（书架/发现/订阅/首页）、搜索、更多/菜单、设置、账户菜单 9 项、阅读器顶栏三点/返回/目录/搜索/设置/切换源/刷新/替换/收藏/书签/下载/章节箭头等、发现/书源/订阅/空态/状态（±、✓、提示、加载、收起/展开）。
  - 几何优先取最新整合原型内联 SVG；`Path` 使用 `viewbox`/`commands` 或按统一 24×24 网格缩放；`fill`/`stroke` 用 `Theme` token，支持 active/disabled 透明度；尺寸 14/16/18/20 按原按钮约定。
- **容器改造**：`PaperIconButton`、`ReaderDockButton`、`ReaderMenuItem`、`AccountMenuItem`、`ShelfMenuItem`、`ShelfIconButton` 等内部用 `PaperIcon`；保留原 `TouchArea`、`accessible-label`、hover/active/disabled 配色和最小命中区。
- **回归门禁**：`tools/ui_gate.py` 增加静态扫描：在 `apps/reader-desktop/ui/**/*.slint` 中禁止 `Text`/`glyph` 承载非中文符号图标（匹配常见符号区/原问题字符，白名单只保留标点 `· …` 与必要基础 `←`/`×` 或在替换完成后全禁）；同时保留 `app.slint=760` 上限。
- **测试/验收**：窄/宽屏截图书架导航、账户菜单、阅读页、菜单/设置/搜索/换源/发现/书源/订阅/缓存/日志；无方框；点击区域/对齐/颜色与原型一致；`ui_gate` 通过。
- **边界**：不动业务逻辑/路由/后端/字体回退策略；不新增字体文件/依赖。

### 6.3 WIN-003：阅读页顶栏返回直达书架

- **落位**：`ReaderPage.slint` 顶栏返回按钮改调用独立回调（建议命名 `reader-exit-to-shelf()`）；`ui/page_ui.slint` 的 `ReaderUi` 增加同名 callback；`apps/reader-desktop/src/bindings/reader.rs` 绑定到 `reader_back_to_shelf()`（不经过 `reader_back()` 多段逻辑）；`app.slint` 仅把已有顶栏回调接线改名（如新增行超上限，则用已有 route/global 传递，确保 760 不涨）。
- **保留语义**：系统返回/Esc 仍走 `reader_back()`（覆盖层→选区→隐藏 chrome→2.5 秒内二次确认→`reader_back_to_shelf`）；顶栏返回仅在阅读器可见时显示，不受二次确认拦截。
- **测试/验收**：阅读页 chrome 展开/隐藏、有选区/无选区、有浮层时顶栏点击直接回书架；Esc/系统返回原多段确认测试保持通过；返回后书架位置/分组状态保持。

### 6.4 WIN-004：发现页左栏滚动

- **落位**：`apps/reader-desktop/ui/components/DiscoverPanels.slint::DiscoverSourcesPanel`。
- **实现**：`ScrollView` 内收敛为**单一无条件 `VerticalLayout`** 内容容器；循环内按 `compact-list` 切换 `SourceCompactRow` / `SourceAccordionCard`（不要再放两个并列条件布局）；确保 `ScrollView` 有确定的 `viewport-height`/父容器高度约束，左栏卡片 `clip: true` 只裁剪滚动视口、不裁掉滚动内容。
- **测试/验收**：30+ 书源宽屏/窄屏（720×520、960×640、1280×800）滚动到末尾、末尾项可点击切换/编辑；错误横幅/重试、选中态、折叠/展开不破坏滚动；`ui_gate` 通过。

### 6.5 WIN-005：真实发现适配器（NativeExploreSource）

- **数据流**：`DefaultExploreRepository`（`xy-reader-store/src/explore/repository.rs`）→ `ExploreSourcePort` → 组合根路由 → `NativeExploreSource` → `SyncSource` → `xy-reader-source::pipeline::search::{explore_categories, explore_books}`。
- **端口与路由**：
  - 在 `xy-reader-source/src/sync.rs` 增加 `explore_categories(&self, entry: &BookSource) -> Result<Vec<ExploreCategoryUrl>, SourceFailure>`（或复用 `ExploreCategory` 本地结构）与现有 `explore_books` 包装；不复制规则逻辑。
  - 在 `apps/reader-desktop/src/composition/native_source/explore.rs`（新文件，≤400 行）实现 `NativeExploreSource` 与 `CompositeExploreSource`：
    - `CompositeExploreSource` 按 `source.explore_url` 前缀分流：`fixture://` → `FixtureExploreSource`；`http://`/`https://` → `NativeExploreSource`；空 `explore_url` → 明确错误“该源未配置发现入口”；其他 scheme → 明确错误“不支持的发现地址”。**真实源失败绝不回落到 fixture**。
    - `NativeExploreSource` 实现 `ExploreSourcePort`（`fetch_categories` / `fetch_books`），`source_key = source.source_url`。
    - **分类 key**：`category_key` 为适配器不透明键，建议用 `serde_json::to_string(&[source.id_or_url, index, category.url])`（与 `detail_key_for` 相同的无新依赖编码）；`fetch_books` 解析 key 得到 index/url，校验来源后调 `explore_books(entry, index, page)`，无需重复执行分类 JS，且源 `explore_url` 改变时缓存指纹/键自然失效。
    - **映射**：`ExploreCategory { title, url }` → Core `ExploreCategory { source_id, category_key, title, order }`；`BookSearchResult` → `ExploreBook`（保留 `detail_key`、`source_key/source_name/book_type/cover_url/intro`）；`has_more` 按返回条目数与 `page_size` 计算（不足一页为 false，整页为 true，下一页请求失败时保留已加载条目并显示错误）。
    - **错误**：`SourceFailure` 转为 Core/Data 可映射的结构化错误，保留 `SourceErrorKind`/中文 `user_message`；`Cancelled` 正常返回；超时用默认预算（沿用引擎 30s 或端口上下文），不无限等待。
  - `bootstrap.rs`：`DefaultExploreRepository::new(Arc::new(CompositeExploreSource::new(fixture, native)))` 替换原单夹具注入；同步更新 `explore/repository.rs` 的测试替身（`UpdateExploreSource` 的 `BookSourceEdit` 构造随 WIN-009 保持兼容）。
- **缓存/状态**：继续用 `DefaultExploreRepository` 现有分类/书单缓存与按源错误归属；失败不覆盖成功缓存（已有 GAP-062 语义），强制刷新/切源清理保持。
- **测试/验收**：
  - 本地回环 HTTP 服务提供 `exploreUrl`（静态 JSON 数组/`名称::url` 行/`@js:` 至少两类）与列表 HTML/JSON 规则，验证分类顺序、分页、`ExploreBook` 字段、`detail_key` 可被 `NativeBookDiscovery::load_book_detail` 解析打开详情；
  - `fixture://` 仍走夹具；真实源 404/超时/规则错不回落夹具且 UI 见中文源级错误；空 `explore_url` 错误；
  - Windows 真机：进入发现页选真实书源（如「顶点小说」或其他已启用文本源）加载分类→切分类→加载书单→打开详情→加入书架完整链路通过。

### 6.6 WIN-006：书架搜索路由到全局搜索

- **落位**：`BookshelfPage.slint`、`ui/routes/SourceRoute.slint` 同类路由装配（书架所在 route/shell）、`apps/reader-desktop/src/bindings/bookshelf.rs`/`app.slint` 回调接线、`ui/page_ui.slint` 搜索页聚焦信号。
- **实现**：
  - 书架搜索按钮发出独立 callback（建议 `open-search()`）→ Shell/Route 切到现有全局搜索 `Route::Search`（与搜索页直入同一页面）并请求聚焦输入框；聚焦通过 `SearchUi` 的属性/代次脉冲实现，Binder 监听后调用搜索输入框 `focus()`（不要用全局静态状态）。
  - 移除书架内联 `search-row` 展开逻辑与由 `query != ""` 产生的“没有匹配的书籍”空态分支；不再由书架搜索按钮调用 `BookshelfFeature::load_filter_with_query`。若本地过滤仍有其他 UI 入口则保留其用例，否则清理无调用代码（不改其它筛选/分组功能）。
  - 搜索页沿用现有 `SearchUi`/`NativeBookDiscovery` 状态机、空词校验、错误态、搜索→详情→加书架→返回刷新链路；返回书架保持滚动/分组/编辑状态。
- **测试/验收**：点击书架搜索→进入全局搜索页且输入框获得焦点；输入「大明」触发已启用源在线搜索并展示结果/无结果/失败安全提示；加书架后返回书架出现新书；原有搜索页入口回归不退化；Windows 真机复验。

### 6.7 WIN-007：书源导入支持粘贴、文件、网络地址

- **UI（`SourcePanels.slint` 导入弹窗或新拆 `SourceImportModal.slint` ≤400 行，避免 `SourcePanels` 继续变长）**：
  - 保留文本框（可粘贴 JSON、填 URL 或本地路径），按原型补虚线文件区 + 「选择文件」按钮 + 已选文件名/清除；底部按钮与状态文案保持现有/原型；提示文案改为真实能力（支持 `.json`/`.txt` JSON 文本或 URL；`.txt` 非 JSON 会走解析错误提示）。
  - 原型拖拽区保留：若本轮未接 Slint 窗口拖放，在区块内标注“支持选择文件或粘贴路径，拖拽文件后续完善”，不删除区域；不声明未实现能力。
  - 加载中禁用重复提交、显示“读取中/导入中”状态；错误/成功统计沿用当前 `source-summary`/`source-message`/`source-error` 口径；坏源不自动启用规则保持。
- **输入判定（Binder/用例）**：
  1. `trim` 为空 → 提示“请先选择文件、粘贴书源 JSON 或输入网络地址”；
  2. `http://`/`https://` → 走网络文本抓取（`xy-reader-net`）；
  3. `file://` 或本地绝对路径（Windows 盘符/UNC/`/`）→ 读本地文件文本（平台文件端口）；
  4. 以 `{`/`[` 开头 → 直接送 `parse_legado_json`；
  5. 其他（例如仅输入域名/普通文本）→ 若以 `www.` 开头可按 `https://` 提示或直接报“无法识别的输入，请输入 JSON 文本、本地文件路径或 http(s) 地址”；**不做静默猜测/拼接**。
- **平台文件端口（CHAIN-03 最小实现）**：
  - 在 `crates/xy-reader-platform/src/files/` 新增最小模块：`pick_text_file(options)`（Windows/macOS/Linux 复用现有 `fonts/picker.rs` 的 PowerShell/osascript/zenity/kdialog 模式，先抽公共 helper 或独立实现）+ `read_text_limited(path, max_bytes)`。
  - Windows 可复用 `windows-sys` 既有依赖能力或现有 PowerShell 方案；**不新增 crate，不改 `Cargo.lock`**。选中文件无权限/不存在/目录 → 中文安全错误。
  - 文本解码：最大 10 MiB；支持 UTF-8（可带 BOM）、UTF-16 LE/BE BOM（用标准库 `decode_utf16`）；非法编码报“书源文件不是有效的 UTF-8/UTF-16 文本”；读取错误不携带本机敏感路径到 UI（诊断可含脱敏路径）。
- **网络抓取（`xy-reader-net`）**：
  - 复用 `NetHttpFetcher::fetch_net`/`NetClient`，新增受限文本 GET 入口（超时建议 15s，上限 10 MiB，最多 3 次重定向由 NetClient 策略控制，`Accept: application/json,text/plain,*/*`）；仅允许 `http(s)`，拒绝 `file:`/`data:`/`javascript:`；非 2xx 区分 HTTP 状态；返回内容按响应 charset 解码。
  - 抓取结果与本地文本统一作为 `json_text` 送 `LegadoBookSourceImport::parse_legado_json`；不写第二套 JSON 解析。需要 URL 安装 `?raw=1`/重定向由 NetClient 正常处理。
  - 错误文案安全中文：网络失败/超时/HTTP 非 2xx/超过大小/返回内容不是有效 JSON（保留现有解析错误口径）；技术细节进日志/诊断。
- **测试/验收**：本地回环 URL 提供有效 JSON/JSON 数组/404/超时/超 10MB/非 JSON，分别验证导入成功/失败中文提示；本地文件 UTF-8/UTF-8 BOM/UTF-16/超限/无效编码/无权限（可用测试替身）；粘贴 JSON 原路径回归；Windows 真机点击「选择文件」选真实 `.json` 导入、粘贴网络地址导入（可用本地/可访问地址或真实 GitHub raw 测试）均成功，失败路径安全提示。

### 6.8 WIN-008：书源管理右栏「规则校验」下移

- **落位**：`apps/reader-desktop/ui/components/SourcePanels.slint::SourceDetailPane`；若 WIN-009 先完成，则由 `SourceRuleForm` 承载表单，顺序同样遵守。
- **顺序**：
  - WIN-008 单独完成时：标题/状态 → 基本设置字段 → 发现分类开关 → 重置/保存操作区 → 规则校验（含「重新校验」与 搜索/详情/目录/正文/发现 状态胶囊）。
  - 与 WIN-009 合并后的最终态：标题/状态 → 六页签栏 + 当前页签表单（「发现分类」开关保留在「基本」页签底部）→ 重置/保存操作区 → 规则校验。
- **不变项**：`recheck-requested` 等回调名、校验状态胶囊映射、样式/间距/圆角、保存/重置逻辑、`SourceUi` 属性投影。宽屏右栏可滚动到校验区；窄屏编辑 Sheet 可滚动到操作区与校验区，保存/重置不被挤出。
- **测试/验收**：宽/窄屏截图、重新校验刷新、保存/重置仍生效、切源状态正确。

### 6.9 WIN-009：书源管理六页签规则表单

> 实施状态（2026-12-28）：已按本节完成六页签表单、字段规格投影、规则 JSON 合并保留未知键、非法 JSON 只读保留、基础+规则单事务保存与未保存草稿比较；`SourceRuleForm.slint`、`bindings/source_rule_fields.rs`、`bindings/source_rules.rs` 均 ≤400 行；详见 `docs/test/evidence/windows-real-machine-20261228/04_fix_wave1_wave3.md`。

#### 6.9.1 UI 结构

- 新增 `apps/reader-desktop/ui/components/SourceRuleForm.slint`（≤400 行；如字段辅助行较多可拆 `SourceRuleField.slint`/`SourceRuleTabBar.slint`，各自 ≤400），由 `SourceDetailPane` 引用；**`app.slint` 不增行**（已 760 上限）。
- 页签固定 6 个：**基本 / 搜索 / 发现 / 详情 / 目录 / 正文**，默认「基本」；点击切字段区，所有页签共用滚动容器（整块右栏可滚，不在表单内部再套嵌套滚动）。
- **数据驱动字段渲染（推荐，控制行数且避免 60+ 字段手写膨胀）**：Rust 侧新增 `SourceRuleFieldSpec` 静态字段表（新文件如 `bindings/source_rules.rs` 或 app 层 `source_rule_fields.rs`，≤400 行；每项含 `tab`、`field_key`、中文标签、`multiline`、`editable/readonly`、`placeholder`）；Binder 把当前源 + 当前页签投影为 Slint `[RuleFieldItem]` 模型（`label`/`value`/`field_key`/`multiline`/`readonly`）；`SourceRuleForm.slint` 用 `for item in root.fields` 渲染通用标签 + 输入控件（单行 `TextInput` / 多行 `TextEdit`，只读显示 `---`），编辑通过回调 `field-edited(field_key, value)` 回写 Binder 草稿。Tab 栏 6 个按钮可静态书写。字段表集中便于核对“未支持字段只读 `---`”与候选键名。
- 字段控件：语义标签 + 单行输入（规则较短）或 3～5 行 `TextEdit`（规则/JS/JSON）；输入框样式沿用纸墨 token；未支持字段显示**只读 `---`**（禁用/只读视觉 + 不写库）；已支持但空值显示可编辑空框（placeholder 浅色提示，不写 `---`）。
- 状态：加载/保存中禁用表单；错误在表单顶部/操作区显示安全中文；保存成功保留当前页签/滚动位置并刷新源列表/详情快照；重置恢复该源已持久化值；切源/关闭弹层若有未保存改动走现有 `PendingConfirm::DiscardSource`（不要静默丢弃）；切换页签不丢失未保存草稿。
- 详情页签：用户未提供字段清单，先显示下节“建议占位（待确认）”，全部只读 `---` 或保留待确认；**不得阻塞其他 5 个页签实现**。

#### 6.9.2 字段映射总表

> 存储列名以 `crates/xy-reader-model/src/source/book_source.rs` 与 `book_sources` 表为准；`rule_*_json` 键名沿用 Legado JSON 原样，实现前用一条真实书源 JSON 对照 `XY-COMPAT-001` 与 `import_adapter.rs` 核准（下表标注“候选键”的以核准结果为准）。

**基本页签**

| 界面字段 | 存储/模型来源 | 可编辑性/说明 |
|---|---|---|
| 源URL | `BookSource.source_url`（`BookSourceEdit.source_url`） | 可编辑；沿用现有 URL 校验与唯一/重导规则；修改后旧书源/缓存迁移口径沿用现有行为，不新增逻辑 |
| 源书名 | `name` | 可编辑，必填校验沿用现有 |
| 源分组 | `group_names`（现 UI 为逗号/分行文本解析） | 可编辑，沿用现有分组校验 |
| 源注释 | `comment` | 可编辑（多行） |
| 登录URL | 无对应模型/列 | **只读 `---`，不写库** |
| 登录UI | 无对应模型/列 | **只读 `---`，不写库** |
| 登录检查JS | 无对应模型/列 | **只读 `---`，不写库** |
| 封面解密 | 无对应模型/列 | **只读 `---`，不写库** |
| 书籍URL正则 | `book_url_pattern` | 可编辑（单行） |
| 请求头 | `header_json` | 可编辑 JSON 文本；保存前校验为空或合法 JSON 对象，非法给中文提示且不落库 |
| 变量说明 | `variable_comment` | 可编辑（多行/单行按长度） |
| 并发率 | `concurrent_rate` | 可编辑；空或合法并发率字符串（与现有解析口径一致），非法提示不落库 |
| jsLib | `js_lib` | 可编辑（多行）；`js_lib_enabled` 既有值保留不改（除非后续确认需要开关） |
| 发现分类（既有开关） | `is_explore_enabled` | 保留在基本页签底部（开关），切换后由现有保存流程持久化 |

**搜索页签**

| 界面字段 | 存储/候选键 | 可编辑性/说明 |
|---|---|---|
| 搜索地址（url） | `search_url`（顶层） | 可编辑；沿用现有 `searchUrl` 解析/空值允许口径 |
| 书籍列表规则 | `rule_search_json.bookList` | 可编辑 |
| 作者规则 | `rule_search_json.author` | 可编辑 |
| 分类规则 | `rule_search_json.kind` | 可编辑 |
| 字数规则 | `rule_search_json.wordCount` | 可编辑 |
| 最新章节规则 | `rule_search_json.lastChapter` | 可编辑 |
| 封面规则 | `rule_search_json.coverUrl` | 可编辑 |
| 详情页URL规则 | `rule_search_json.bookUrl`（候选键，按真实源核对） | 可编辑 |

**发现页签**

| 界面字段 | 存储/候选键 | 可编辑性/说明 |
|---|---|---|
| 发现地址规则 | `explore_url`（顶层） | 可编辑；空表示未配置发现入口（与 WIN-005 错误口径一致） |
| 书籍列表规则 | `rule_explore_json.bookList` | 可编辑 |
| 书名规则 | `rule_explore_json.name` | 可编辑 |
| 作者规则 | `rule_explore_json.author` | 可编辑 |
| 分类规则 | `rule_explore_json.kind` | 可编辑 |
| 字数规则 | `rule_explore_json.wordCount` | 可编辑 |
| 最新章节规则 | `rule_explore_json.lastChapter` | 可编辑 |
| 简介规则 | `rule_explore_json.intro` | 可编辑 |
| 封面规则 | `rule_explore_json.coverUrl` | 可编辑 |
| 目录URL规则 | `rule_explore_json.tocUrl` | 可编辑 |
| 允许修改作者名 | `rule_explore_json.canReName`（候选键） | 可编辑；按 Legado 语义存储 |
| 下载URL规则 | `rule_explore_json.downloadUrls`（候选键） | 可编辑 |
| 关连书籍 | `rule_explore_json.relatedBooks`（候选键） | 可编辑；键名实现前核对真实源/导入 JSON |

**目录页签**

| 界面字段 | 存储/候选键 | 可编辑性/说明 |
|---|---|---|
| 更新之前JS | `rule_toc_json.preUpdateJs` | 可编辑（多行 JS） |
| 目录列表规则 | `rule_toc_json.chapterList` | 可编辑 |
| 章节名称规则 | `rule_toc_json.chapterName` | 可编辑 |
| 章节URL规则 | `rule_toc_json.chapterUrl` | 可编辑 |
| 格式化规则 | `rule_toc_json.formatJs` | 可编辑（多行 JS） |
| Volume标识 | `rule_toc_json.isVolume` | 可编辑 |
| 更新时间 | `rule_toc_json.updateTime` | 可编辑 |
| VIP标识 | `rule_toc_json.isVip` | 可编辑 |
| 购买标识 | `rule_toc_json.isPay` | 可编辑 |
| 目录下一页规则 | `rule_toc_json.nextTocUrl` | 可编辑 |

**正文页签**

| 界面字段 | 存储/候选键 | 可编辑性/说明 |
|---|---|---|
| 正文规则 | `rule_content_json.content` | 可编辑（多行） |
| 副文规则 | `rule_content_json.subContent` | 可编辑 |
| 正文下一页URL规则 | `rule_content_json.nextContentUrl` | 可编辑 |
| 资源规则 | `rule_content_json.sourceRegex`（候选键） | 可编辑 |
| 替换规则 | `rule_content_json.replaceRegex` | 可编辑 |
| 图片样式 | `rule_content_json.imageStyle` | 可编辑 |
| 图片解密 | `rule_content_json.imageDecode` | 可编辑（多行 JS） |
| 购买操作 | `rule_content_json.payAction` | 可编辑 |
| callBackJs | `rule_content_json.callBackJs` | 可编辑（多行 JS） |

**详情页签（待用户确认，先只读 `---` 占位）**

建议按 Legado `ruleBookInfo` 常见字段占位：初始化规则、书名规则、作者规则、分类规则、字数规则、最新章节规则、简介规则、封面规则、目录URL规则、下载URL规则。映射候选键：`rule_book_info_json.{init,name,author,kind,wordCount,lastChapter,intro,coverUrl,tocUrl,downloadUrls}`；用户补充/确认后再转为可编辑，当前不写入。

#### 6.9.3 读写与合并规则（关键）

- **读**：Core/Feature 把 `BookSource` 投影为 `BookSourceForm`（或 Binder 投影）时，对每个 `rule_*_json` 用 `serde_json::Value` 解析为对象；取各字段字符串（`Value::String`；缺失/null 视为空；非字符串按原值 `to_string` 仅在可显示时显示，不猜测转换）；`header_json` 原样文本。
- **保留未知键**：保存时只更新当前表单覆盖的已知键；未知键、注释、未知嵌套结构保持原值；空值删除对应键（或写回空串，二选一保持一致且与 Legado 等价；推荐删除空键以保持 JSON 简洁）。若某页签原 `rule_*_json` 不是合法 JSON 对象：该页签显示错误并**只读保留原文、不覆盖**，直到用户修复或重新导入（避免破坏坏源数据）。
- **写**：保存动作在一个用例/仓库事务中写入基本字段 + 所有已编辑规则字段；`BookSourceEdit` 扩展或新增 `BookSourceRuleEdit`（建议扩展同一保存命令，确保一次事务、失败不改库）；`source_store::update_book_source` 写全部已有列，不触碰未建模列；更新 `updated_at`/缓存指纹沿用现有逻辑；`is_enabled`/`manual_order`/分组关联等不被意外改写。
- **校验**：`header_json` 合法对象；`concurrent_rate` 按现有解析口径；规则 JS/字段不强行语法/逻辑校验（沿用现有保存口径），只做 JSON 结构合法性；保存失败保留表单草稿并显示安全中文错误。
- **行数/文件**：`bindings/source.rs` 已 682 行不得继续增长：把规则表单读写/合并/校验拆到新模块（如 `bindings/source_rules.rs` ≤400，或 `app` 层 `SourceRuleDraft` 辅助文件），`bindings/source.rs` 只保留薄转发并尽量净减；`SourcePanels.slint` 788 行不得继续增长：表单移入新文件后 `SourceDetailPane` 调用新组件，原文件净减或持平。

#### 6.9.4 测试/验收

- 单元测试：规则 JSON 合并保留未知键/删除空键/非法 JSON 只读不覆盖/`header_json` 校验/`concurrent_rate` 校验/基本字段与规则一次保存事务；`BookSourceEdit` 兼容。
- UI/投影测试：6 页签切换、字段值加载、编辑/保存/重置/切源未保存确认、未支持字段 `---` 不可编辑且不写库、窄屏 Sheet 滚动可达；`ui_gate`/`engine_gate` 通过、schema v11。
- Windows 真机：选真实书源（如顶点小说），切换 6 页签核对字段显示，修改一条规则保存→重新进入仍保留→重新校验状态正确→重置恢复；检查原 JSON 未知键通过 DB/导出或单测确认未丢（真机可查保存后详情重载字段一致）。

### 6.10 WIN-010：内置字体下载镜像、许可证与失败诊断

- **落位**：
  - `crates/xy-reader-platform/src/fonts/spec.rs`：为三款内置字体配置主地址 + 候选镜像列表（**落地前逐条实测可达性与对应文件 SHA-256，证据留档；不把未验证 URL 写死为可用**）；增加内置 OFL 许可证文本来源（`include_str!` 内置 `assets/licenses/` 文本或 spec 静态文本；**不内置字体文件**）。
  - 新增/重构 `crates/xy-reader-platform/src/fonts/download.rs`：把候选回退、超时/大小、许可证回退、哈希校验、`.part` 原子落盘、结构化失败阶段抽成可测试函数（不依赖桌面 binder），`bindings/fonts.rs` 只提供 `FontTransport`（`NetHttpFetcher` 同步端口）并调用平台逻辑。
  - `crates/xy-reader-platform/src/fonts/state.rs`/binding：失败详情进入现有字体状态/诊断摘要（最近失败记录：字体 ID、阶段、尝试源序号、HTTP 状态或错误类别、时间；不记录 Cookie/Token/文件内容）；UI 状态文案用中文安全原因，可重试。
  - 应用内镜像源配置：按 `XY-PLAN-015` 在字体详情/外观或维护诊断的字体区块提供「镜像源」设置（默认使用内置候选，自定义镜像前缀/地址需校验 `http(s)`，留空恢复默认；持久化到现有设置/偏好，不新增表；放不下时先在字体详情内提供说明+诊断展示，配置项在现有外观/设置页扩展，不新增 `app.slint` 行）。
- **下载流程**：
  1. 生成候选列表：用户自定义镜像（如有，按配置展开/替换）+ spec 主地址 + spec 镜像（按序、去重）；单候选超时建议 30s（整体不超过约 90s），总大小上限沿用 64 MiB；连接失败/超时/非 2xx/超限/哈希不符自动尝试下一候选。
  2. 响应字节 → SHA-256 校验；不符记 `HashMismatch` 并换下一源；通过后写 `.part` → 原子重命名 → 记录 `Ready`。
  3. 许可证：优先使用内置许可证文本写入字体目录（若字体包/目录要求）；在线许可证仅可选，失败不阻断安装（只记 warning/阶段日志）；彻底移除“raw.githubusercontent 许可证失败导致字体失败”。
  4. 结构化失败阶段枚举建议：`Init`/`Request`/`Timeout`/`HttpStatus`/`TooLarge`/`HashMismatch`/`License`/`Write`/`Install`/`Cancelled`；UI 映射如：网络失败→“字体下载失败：网络连接失败，请检查网络或切换镜像源”；超时→“字体下载失败：下载超时，请重试或切换镜像源”；哈希不符→“字体下载失败：文件校验失败，已尝试其他源”；io→“字体下载失败：无法写入字体目录”。技术细节在诊断/日志可见。
  5. 进度/取消/重试：保留后台线程与进度；每次重试重置候选序号；取消不写坏文件（`.part` 清理或下次覆盖）；不把 `Failed` 当永久缓存，允许再次点击下载。
- **测试/验收**：用可注入 mock transport/临时目录测试：主地址超时/404/非 2xx + 镜像成功→安装成功；许可证在线失败但内置文本可用→安装成功；所有源失败→中文安全原因 + 诊断阶段可见；哈希不符→拒绝并自动换源；`.part` 原子落盘；取消/重试；镜像源配置合法性。Windows 真机：读日志先补记具体失败阶段（如有），配置后三款字体至少一款下载安装成功、重启后仍 `Ready`；SHA-256 不变；安包无字体文件（仅许可证文本）。

### 6.11 CHAIN-01：真实订阅文章正文抽取（建议纳入第三波）

> 实施状态（2026-12-28）：已落地 `xy-reader-net/src/feed/article.rs`（feed 自带全文优先；无全文按 `article.link` 抓取，20s/8MiB/2 次尝试，保守噪声清理 + article/main/body 抽取，200k 字符上限；失败统一 `ReadingError::ContentUnavailable("无法提取正文，请打开原文")`）；`ParsedArticle.has_full_content` 避免把摘要当全文；新增 `CompositeArticleContent`（fixture 走夹具、真实失败不回落），桌面订阅打开改后台任务并展示加载/失败态。测试：`xy-reader-net` `feed_article` 4 项 + `feed_fetch`/`options`/`challenge_retry` 通过，`xy-reader-app` 单测与 `d_subscription`/`u_p4_dictionary_feed_host` 通过；详见证据 `04_fix_wave1_wave3.md`。

- **端口与路由**：
  - `xy-reader-net/src/feed/` 新增 `RealArticleContent` 实现 `ArticleContentPort`：先用 `article.content`（feed 自带全文，优先直接返回）；为空且 `article.link` 是 `http(s)` 时用 `NetHttpFetcher::fetch_net` 抓取（超时 20s、上限 8 MiB、2 次尝试，按响应 charset 解码）；仅 `SubscriptionKind::Article` 走正文抽取；音视频/漫画条目保持既有诚实占位/说明，不伪造正文。
  - 抽取：保守 HTML 文本提取（去 `script/style/nav/header/footer/aside/form/noscript`；优先 `<article>` → `<main>` → 最长密集文本块 → `<body>` 兜底；保留段落换行、解码常见实体、合并空白；限制输出字符数如 200k）；不新增 HTML 解析 crate；用现有 `html_to_text` 思路扩展为带块级分隔的受控解析器。若首版只能做基础正文抽取，失败/空内容明确提示“无法提取正文，请打开原文”，不生成示例段落。
  - 组合路由：在 `xy-reader-app`（或桌面 composition，类似 `CompositeFeedFetch`）新增 `CompositeArticleContent`：`fixture://` → `FixtureArticleContent`；其他 http(s) 源 → `RealArticleContent`；真实失败不回落夹具。`bootstrap.rs` 注入组合路由替换单夹具。
  - 派生缓存：可选复用现有内容缓存/`CacheKind::Article`（不改 schema）按 `source_id + article_key + updated_at/link` 缓存抽取结果；缓存失败不阻断显示，不把缓存当真实来源。
- **UI**：订阅文章阅读页已有内容投影；增加加载/失败/重试态显示安全中文；不再出现示例段落。返回/已读/进度逻辑不变。
- **测试/验收**：本地回环 HTML：`<article>` 正文、`<main>` 正文、无正文/挑战页/404/超时/非 HTML/超过上限；feed 自带 content 优先不请求网络；fixture 源仍显示夹具；抽取失败 UI 提示且无伪造段落；Windows 真机对真实 RSS 源（本地或可访问）打开无内嵌全文条目验证拉取文章页显示真实正文。
- **边界**：不处理需要 JS 渲染/登录/付费墙/WebView 挑战的正文（明确失败）；不实现内嵌图片渲染（CHAIN-05）；不引入新依赖。

### 6.12 CHAIN-02：远程封面下载/缓存/显示（建议纳入第三波）

> 实施状态（2026-12-28）：已落地 `bindings/shelf_covers.rs` 后台下载 http(s) 封面（15s/2MiB/1 次尝试，校验状态码/content-type/魔数/截断，原子落盘 `covers/<sha256>.img`），缓存命中直接回填、失败/加载中显示现有纸墨占位且不阻塞列表，关闭显示封面不请求；`CacheRepository::record_image_cache` 登记 `CacheKind::Image` 并接入清理；失败记录最近网络失败摘要。边界：当前仅书架有图片封面槽位，详情/发现/订阅页面尚未新增图片封面控件；桌面单测因内存仅做 `cargo check --tests`，`q_cache_image_record` 1/1 通过。

- **目标**：书架/详情/发现/订阅卡片中的 `cover_url` 为 `http(s)` 时，异步下载 → 校验 → 缓存 → 回填显示；失败显示现有纸墨占位；不影响列表滚动/阅读。
- **设计**：
  - Core 新增 `CoverCachePort`/`CoverLoaderPort`（或复用 `CacheRepository` + 封面模型；若放 Core 端口，返回字节或本地缓存句柄由平台适配，不把路径暴露给 UI 规则）。
  - 实现放 `xy-reader-net`（HTTP 下载 `NetHttpFetcher::fetch_net`：超时 15s、上限 5 MiB、2 次尝试、只接受 `image/*` 或按内容校验）与桌面 composition/平台缓存（缓存键 = URL 的 SHA-256，复用 `xy-reader-platform` 已有 hash/文件原子写；缓存目录 `cache/covers` 或现有 blob/cache 体系，接入 `CacheKind::Image` 统计清理（不改 schema））；不新增 crate/依赖。
  - 请求头：默认 `Accept: image/*`、可用 UA；如能从源读取 `header_json` 且不泄露敏感值，可附带源级轻量参考头（不强行把 Cookie 带出到所有 CDN；首版先用默认头，失败占位并记录诊断）。
  - `bindings/shelf_covers.rs` 扩展：`http(s)` 不再直接返回空；后台任务探测缓存/下载，完成后回填 UI；按 URL 去重、取消/代次防旧图串位；关闭封面不发起请求；加载中/失败用占位，不阻塞 UI 线程；已有本地路径/`file://` 路径保留优先。
  - 覆盖范围：先接书架封面与详情封面/发现书单封面/订阅封面（按现有绑定使用 `cover_image` 的位置统一走 loader；不在 UI 线程解码大图/不重复全量重建列表）。
- **测试/验收**：本地回环图片：成功缓存/二次命中不走网络/404/非图片/超大/超时/坏图失败占位；关闭封面开关不下载；缓存清理后重新下载；Windows 真机对真实书源封面在书架/发现/详情可见（至少 1 源），断网/失败显示占位不崩。
- **边界**：不实现防盗链 WebView/代理；无图/失败不伪造封面；不改 schema。

### 6.13 CHAIN-03：统一文件工具端口

- **本轮（WIN-007 最小切片）**：`xy-reader-platform::files` 提供 `pick_text_file`（标题/扩展名过滤 `.json/.txt`）与 `read_text_limited`（≤10 MiB、UTF-8/UTF-16 BOM）；Windows 先落地（PowerShell 或既有 `windows-sys` 已有依赖能力，不新增 crate/Cargo.lock）；macOS/Linux 复用现有字体 picker 已用命令模式；Android 返回明确 Unsupported（WIN-007 为 Windows 真机）。
- **后续完整端口（单独立项）**：`pick_files(multiple)`、`pick_save_path`、`pick_directory`、`read_binary_limited`、`write_atomic`、拖拽/多选（Windows Slint DnD 能力待核查）、Android SAF/权限；接入本地 TXT 导入选择文件、备份导出路径、诊断导出等；每项补平台能力矩阵与真实设备证据。
- **边界**：Feature 不拼路径/不直接 IO；文件选择/读写均在 Platform + Host；错误用中文安全文案，路径脱敏进诊断。

### 6.14 CHAIN-04：网络兼容与诊断（后续独立阶段）

> 实施状态（2026-12-28，第一优先项 + 代理/deflate 子集已落地）：`NetConfig.connect_timeout_ms=10_000`；`RequestOptions.proxy` 支持 http/https URL（socks5/5h/4 或非法地址标 Unsupported 并继续直连）；reqwest 启用 deflate feature（`Cargo.lock` 无变更）；新增 `TransportFailure`/`NetErrorKind` 的 `ConnectTimeout/Dns/Tls/Proxy` 分类与中文错误映射；诊断报告追加 `[最近网络失败摘要]`，维护页展示会话内最近网络失败（最多 8 条缓冲、快照最近 3 条，脱敏/截断），订阅刷新/正文/封面失败均登记源/阶段/类别/耗时。测试：`options`/`challenge_retry`/`feed_fetch`/`feed_article` 通过，`n_export_diagnostics` 4/4 通过。边界：WebView 挑战（`XY-ARCH-009` 1.0 占位）、zstd/multipart、socks 代理仍未实现，后续单独立项。

- **第一优先（低依赖、可独立落）**：
  - `NetConfig`/请求支持 `connect_timeout`（连接超时单独配置，保留总超时）；将 timeout/connect/DNS/TLS/HTTP/浏览器挑战分类细化到既有 `TransportFailure`/诊断摘要；
  - 诊断页/日志展示最近网络失败摘要（源/阶段/耗时/错误类别，截断且脱敏）；
  - 明确测试覆盖连接超时/总超时/重定向上限/charset。
- **需单独立项/确认是否扩大 1.0 范围**：
  - **代理**：按请求或全局代理（`http://`/`socks5://`/系统代理策略），支持 URL options `proxy`；需新增 reqwest proxy 能力/配置模型与 UI（设置页）并补连接失败/认证脱敏测试；`apply_url_options` 目前明确 Unsupported，不假装支持。
  - **WebView/JS 挑战**：按 `XY-ARCH-009` 1.0 仍为 `UnsupportedBrowserSolver` 降级；如后续要做，需平台 `BrowserSolver` 实现（Windows WebView2/Android WebView）并同步安全/架构文档/依赖评估，不能直接塞进 `xy-reader-net`。
  - **deflate/zstd/multipart**：reqwest 需开启对应 feature，会引入/变更依赖与 `Cargo.lock`；先统计真实源语料需要量，再决定是否申请依赖变更；不在本轮。
- **验收**：第一优先项用回环测试与诊断断言；代理/WebView/压缩/multipart 各自单独立项有 Spike 报告与证据，不混入 WIN 关闭条件。

### 6.15 CHAIN-05：阅读页内嵌图片与资源规则（后续独立阶段）

> 实施状态（2026-12-28）：**明确后置为独立阶段，不纳入当前批次**；涉及排版核心内容模型、分页/页帧/缓存键与渲染层，不能当小修补塞入当前修复批次。

- 现状：阅读页纯文本分页；`imageStyle`/`imageDecode`/`sourceRegex` 等字段可存储/部分解析但未渲染内嵌图片。
- 设计方向（立项时细化，不在本轮实现）：
  - `xy-reader-text` 章节内容模型增加图片块/资源引用（URL/相对 URL/样式/失败占位），图片请求带上源 Header/Cookie/Referer（合规范围内）；
  - 图片下载/缓存复用 CHAIN-02 图片缓存与 `CacheKind::Image`，限制大小/类型，失败占位不阻断正文；
  - `xy-reader-render` 分页/页帧/缓存键包含图片块尺寸或占位高度，字体指纹/页图缓存键规则不破坏；
  - `ReaderPage` 渲染图片/占位并处理点击/长按（如查看大图后续单独定义）；需更新 `XY-SPEC-002`/`XY-SPEC-003`、`XY-DESIGN-006` 与验收用例，完成 Spike 后再估算工作量。
- **边界**：本轮不宣称正文内图片可显示；不为了“看起来支持”伪造图片/空占位文本。

## 7. 实施波次、文件边界与每步核查

> 当前仅云主机单环境执行；推荐串行，避免同工作区并行改 `SourcePanels.slint`/`SourceFile`。每波独立分支/提交，先轻量验证再合并到 `main`，必要时再跑全量测试与 Windows 构建。

### 7.1 波次总览

| 波次 | 内容 | 主要改动面 | 退出条件 |
|---|---|---|---|
| Wave 0（已完成） | 方案落库、索引/登记同步、提交推送 | 文档 | 本文件、索引 v5.50、登记指针、README 同步 |
| Wave 1（P0 壳层/交互快修） | WIN-001、WIN-003、WIN-004、WIN-006、WIN-008 | `main.rs`、Reader/Bookshelf/Discover/Source Slint 与 Binder、Route | 各项单测/静态检查/gate 通过；窄宽屏 UI 冒烟；可分批提交 |
| Wave 2（P1 图标系统） | WIN-002 | `PaperIcon*.slint` + 全 UI 组件替换 + `ui_gate` | `ui_gate` 0 errors；全应用无符号 `Text` 图标；截图复核 |
| Wave 3（P1 真实链路） | WIN-005、WIN-007、WIN-010、CHAIN-01、CHAIN-02 | `xy-reader-source`/`net`/`platform`/`store`/app/desktop composition/bindings | 各自单元+回环集成测试；Windows 真机五链路复验 |
| Wave 4（P1 书源规则编辑） | WIN-009（依赖 WIN-008 的最终布局） | `SourceRuleForm.slint`、Source Binder 新模块、Model/App/Store 规则保存、测试 | 六页签/合并保留未知键/事务保存/宽窄屏/真机复验 |
| Wave 5（后续独立） | CHAIN-03 完整文件端口、CHAIN-04 网络兼容、CHAIN-05 内嵌图片 | 需单独立项/确认范围 | 各自 Spike、文档/依赖评估与用户确认；不阻塞 WIN 关闭 |

### 7.2 每波通用步骤（必须执行）

1. **开工核查**：`git status --short` 干净；核对 `main` 最新提交与本文件基线；核对目标文件行数（新文件 ≤400，`app.slint=760` 不涨）。
2. **实现**：按 §6 落位；遵守架构/UI 约束；每处修复补中文注释解释边界/合并/错误映射。
3. **静态与门禁**：
   - 根：`cargo fmt --check`
   - 桌面：`cd apps/reader-desktop && cargo fmt --check`（或仓库约定桌面 fmt 命令）
   - `python3 tools/ui_gate.py`
   - `python3 tools/engine_gate.py`
   - `git diff --check`
   - 确认 `git diff -- Cargo.lock` 为空、无 `0012+` 迁移、`app.slint` 行数 ≤760
4. **测试**：对应 crate 单测 + 回环/集成测试；必要时 `cargo check` 桌面；本机未执行的全量/Windows 构建明确写“待大内存/Windows 复验”，不写通过。
5. **证据落盘**：命令、退出码、关键日志/截图/断言结果写入证据目录；更新 `01_issue_register.md`/`03_gap_register.md` 状态与 `XY-IMPL-*` 实施记录。
6. **提交**：按波次拆原子提交（`fix(...)`/`docs(...)`），不 force push；`main` 仅快进/干净集成合并，最终推送 `origin` 与 `github`。
7. **Windows 构建复验**：全部修复提交后触发 `windows-build`，下载新 exe + `SHA256.txt` + `VERSION.txt`，记录 run id/哈希，按 §8.2 真机清单逐项复验并截图留证。

### 7.3 各波文件新增/修改边界（预估，实施时可微调但不得违反门禁）

| 文件/区域 | 约束 | 备注 |
|---|---|---|
| `apps/reader-desktop/ui/app.slint` | **760 上限不增行** | WIN-002 账户菜单拆 `AccountMenu.slint`（或内联 `Path` 零净增），不加 import；WIN-003/006 回调尽量走已有组件/`page_ui`；WIN-009 不新增全局属性到此 |
| `apps/reader-desktop/ui/components/SourcePanels.slint`（788） | 不增行，尽量净减 | WIN-008 重排；WIN-009 把表单/模态拆新文件，`SourceDetailPane` 薄化 |
| `apps/reader-desktop/ui/components/DiscoverPanels.slint`（678） | 不增行 | WIN-004 只改结构 |
| `apps/reader-desktop/ui/pages/BookshelfPage.slint`（736） | 不增行，尽量净减 | WIN-006 移除内联搜索行/空态分支 |
| `apps/reader-desktop/ui/pages/SourcePage.slint`（276） | 可小幅增加但 ≤400 | WIN-007/008/009 投影 |
| `apps/reader-desktop/src/bindings/source.rs`（682） | 不增行 | WIN-007/009 逻辑拆新文件（如 `bindings/source_import.rs`/`source_rules.rs`，各 ≤400；规则字段表+JSON 合并+投影放 `source_rules.rs`） |
| `apps/reader-desktop/src/bindings/bookshelf.rs`（1119） | 不增行 | WIN-006 尽量只改回调/路由接线，必要逻辑拆新文件 |
| 新 Rust 文件 | ≤400 行 | `native_source/explore.rs`、platform `files/`、`fonts` 拆分、net `feed/article*`、cover cache、规则 JSON 合并 helper |
| `crates/xy-reader-app` | 默认只依赖 `xy-reader-model` | 组合路由只依赖 trait/端口，具体适配器在 desktop composition |
| `Cargo.lock` / `migrations` | 不变 | 任何需要变更即停止并回报确认 |

## 8. 测试、门禁与 Windows 真机验收

### 8.1 自动化与门禁矩阵

| 范围 | 测试/检查 | 通过标准 |
|---|---|---|
| WIN-001 | 桌面 `cargo check`/Windows build；入口属性静态检查 | release 子系统属性存在；Windows 启动无控制台 |
| WIN-002 | `ui_gate.py`（符号图标扫描 + 行数）、Slint 编译/桌面构建、截图 | errors=0；无符号文本图标；app.slint ≤760 |
| WIN-003 | reader binding/usecase 测试 + UI 回调静态；真机点击 | 顶栏直达书架；Esc/系统返回旧测试通过 |
| WIN-004 | 桌面 UI 截图/交互（30+ 源宽窄屏） | 可滚到末尾并操作；无裁切 |
| WIN-005 | `xy-reader-source` 单测 + desktop 回环源集成 + 真机 | 分类/书单/详情键打通；真实失败不回落夹具 |
| WIN-006 | 桌面 UI/路由测试 + 真机 | 书架搜索进全局搜索并聚焦；在线结果/错误态正确 |
| WIN-007 | platform files 单测（解码/超限/不存在）+ net 回环（成功/404/超时/超限/非 JSON）+ 真机 | 粘贴/文件/URL 三路径成功，失败中文安全提示 |
| WIN-008 | Slint 结构/截图 + 真机 | 校验区在操作区下方且可滚动可达；校验/保存/重置正常 |
| WIN-009 | model/app/store 规则保存单测 + binder 投影/合并测试 + UI 截图 + 真机 | 六页签、未知键保留、非法 JSON 不覆盖、只读 `---`、事务保存、窄屏可滚 |
| WIN-010 | platform fonts mock transport 单测（回退/超时/404/哈希/许可证/IO/取消）+ 真机下载 + 重启 | 镜像回退成功；许可证不拖垮；失败阶段诊断可见；SHA-256 一致 |
| CHAIN-01 | net 回环 HTML 抽取测试 + 组合路由测试 + 真机 | feed content 优先；无全文时真实抓取；失败不伪造 |
| CHAIN-02 | net/缓存回环图片测试 + UI 占位/回填测试 + 真机 | 下载缓存命中；失败占位；关闭封面不下载 |
| CHAIN-03 最小 | platform files 单测；不新增依赖/Cargo.lock diff 空 | 选择/读取/错误路径通过 |
| 全局门禁 | 根/桌面 `cargo fmt --check`、`ui_gate`、`engine_gate` v1.6、`git diff --check`、schema v11、Cargo.lock 不变 | 全部 exit 0 / 0 errors；ui_gate 仅允许既有 760 上限 warning |

### 8.2 Windows 真机复验清单（新 exe）

1. 双击启动：无黑色控制台；主窗口正常显示。
2. 全应用图标：书架侧栏/搜索更多、账户菜单 9 项、阅读页顶栏/底栏/菜单、设置/搜索/换源/发现/书源/订阅/缓存/日志，无方框；宽 1280×800、窄 720×520 无挤压。
3. 阅读页顶栏「←」直接回书架；Esc/系统返回仍按多级/二次确认；阅读/目录/书签/设置正常。
4. 发现页左栏 30+ 源可滚到末尾；选真实书源加载分类/书单/详情并加入书架；真实失败提示中文原因且不出现夹具成功假象。
5. 书架搜索入口进全局搜索并聚焦，输入「大明」在线搜索有结果/诚实空态/失败提示；加书架返回书架可见。
6. 书源管理：右栏顺序正确；六页签切换显示字段，未支持字段 `---` 只读；修改保存后重进保留，重置恢复，重新校验正常；窄屏 Sheet 可滚。
7. 导入书源：粘贴 JSON、选择本地 `.json` 文件、输入 `http(s)` 地址三条路径各成功一次；错误文件/URL 给中文安全原因；原型拖拽区若只实现选择文件需有注记。
8. 订阅：打开一条 RSS 未自带全文的文章，显示真实抓取正文或明确失败提示（不能出现示例段落假正文）。
9. 封面：真实书源封面在书架/发现/详情可见；关闭封面开关不下载；断网/坏图显示占位不崩。
10. 字体：至少一款内置字体下载安装成功（日志记录阶段/源），重启后仍 `Ready`；模拟/断网失败时显示中文安全原因且诊断可见阶段。
11. 全流程冒烟：搜索→详情→目录→正文→加书架→换源（逐条校验）→缓存/诊断/备份入口正常；无新增控制台/崩溃。

## 9. 风险、回退与待确认

### 9.1 风险与回退

| 风险 | 缓解 | 回退 |
|---|---|---|
| WIN-002 替换面大、可能漏图标/布局偏移 | 先盘点全 UI 符号清单；`PaperIcon` 保持原尺寸/命中区；`ui_gate` 回归；逐页截图对比 | 按组件分批提交，可单独回退某组件替换；不把图标改动和业务回调混在同一提交 |
| WIN-005 真实源分类 key/分页语义不一致 | 用真实源 + 本地回环双验证；category_key 用不透明 JSON 编码；失败保留旧缓存/错误归属 | 适配器独立文件，可切回 fixture 分支仅用于测试/显式 fixture 源（真实源不回落）；回退提交不影响引擎 |
| WIN-007 文件选择/编码/协议边界 | Windows 先实测；只允许 http(s)/本地文件；10MiB 上限；统一走 `parse_legado_json`；非法输入明确报错 | 平台 files 模块独立，可仅撤 WIN-007 接线保留原粘贴导入 |
| WIN-009 覆盖未知规则键/损坏 JSON | `serde_json::Value` 合并 + 非法 JSON 只读不覆盖 + 单测；保存一次事务 | 新表单组件独立；可回退 UI/保存路径而不影响导入解析 |
| WIN-010 镜像不可用/被墙/哈希不一致 | 落地前逐条实测并留证；多候选自动回退；哈希不符拒绝；许可证内置；UI/诊断中文安全原因 | `spec` 回退到原主地址（但保留内置许可证/诊断改进）；不修改已安装字体的完整性 |
| CHAIN-01 正文抽取误抓/空内容 | 优先 feed content；保守块级抽取；空/挑战/超限明确提示；不伪造 | 组合路由可单独切回旧夹具仅用于 `fixture://` 测试；真实源保留错误提示不回落 |
| CHAIN-02 封面缓存占盘/大图阻塞 UI | 大小/类型/超时限制；后台下载；URL 去重/代次；关闭开关不下；接入缓存清理 | 封面 loader 独立，可回退忽略 http(s)（恢复占位）不影响核心阅读 |
| 行数/依赖门禁失败 | 新文件优先；不往存量文件堆逻辑；不改 Cargo.lock | 拆分模块/迁移代码后再提交；不得通过抬高基线或新增依赖绕过 |
| Windows 构建/真机不可用 | 先完成本地回环/自动化；状态如实标“待真机复核”；GitHub Actions 成功后再更新关闭状态 | 不宣称关闭；保留旧 exe 作为回退（不重写历史） |

### 9.2 待用户确认

1. **WIN-009 详情页签字段**：采用 §6.9.2 建议的 `ruleBookInfo` 常见字段，还是用户另行给清单？当前按只读 `---` 占位，不阻塞其余 5 页签。
2. **WIN-010 镜像源入口**：是否按方案放在字体详情/现有外观/设置内，或先只做内置候选+诊断展示？自定义镜像默认值需实测后固化，是否允许把某 CDN 镜像写入默认列表。
3. **WIN-007 拖拽文件**：本轮是否只做「选择文件/粘贴路径/URL」并把原型拖拽区标注“后续完善”，还是要求同时接 Slint/Windows 拖放（需核查 Slint 1.19.1 DnD 能力与行数影响）。
4. **CHAIN 归属与范围**：CHAIN-01/02/03 最小切片是否随本轮第三波一起做；CHAIN-03 完整文件端口、CHAIN-04 网络兼容（尤其代理/WebView）、CHAIN-05 阅读页内嵌图片是否各单独立项/排期（不建议混入本轮）。
5. **本轮修复启动方式**：是否按 Wave 1→4 顺序逐波提交并每波汇报，还是一次性全部完成后再统一构建 Windows 真机包。

## 10. 文档同步与提交清单

| 文档/文件 | 变更 |
|---|---|
| `docs/plan/XY-PLAN-022_Windows真机问题与网页到前端链路缺口统一修复方案_v1.0.md` | 新增本方案（当前文件） |
| `docs/test/evidence/windows-real-machine-20261228/01_issue_register.md` | 顶部增加本方案指针；各 WIN 状态保持“已登记·待统一修复”，修复后按证据更新 |
| `docs/test/evidence/ui-backend-audit-20261227/03_gap_register.md` | 顶部增加本方案落库注记与 CHAIN-01～CHAIN-05 规划项说明（不改原 WIN 条目） |
| `docs/plan/XY-PLAN-021_UI后端缺口第一批修复方案_v1.0.md` | §19 标题下增加“统一修复方案见 XY-PLAN-022”指针（不改 §19.1～§19.7 正文） |
| `00-项目文档总索引.md` | 版本 v5.49→v5.50；顶部新增快照；文档地图增加 XY-PLAN-022 行；当前执行计划补充指针 |
| `README.md` | 顶部新增方案摘要块；文档表增加 XY-PLAN-022 行 |
| 实施阶段 | 各波新增 `XY-IMPL-*`/证据文件、`XY-PLAN-017` 相关矩阵/状态、`XY-ARCH-009` 能力矩阵（WIN-007/010/CHAIN-01/02 落地后）同步 |

提交建议：`docs(windows): 整理 WIN-001～WIN-010 与网页到前端链路统一修复方案`，只包含本方案与上述索引/登记/指针/README；推送 `git push origin main` 与 `git push github main`（禁止 force）。

## 11. 自查记录

> 落库前逐项核对；以下为实际执行结果（2026-12-28）。

| 检查项 | 执行方式 | 结果 |
|---|---|---|
| 方案基线 | `git status --short`；`git log --oneline -5` | 工作树干净，`main @ ba02f12` |
| 10 项 WIN 覆盖 | 对照 `01_issue_register.md` WIN-001～WIN-010 与本文 §2.2/§6 | 10/10 全部有落位、方案、验收、边界 |
| 5 项 CHAIN 覆盖 | 对照上一轮答复与代码核查（bootstrap/article_fixture/shelf_covers/net/platform） | 5/5 全部登记并标注阶段/边界 |
| 架构/UI/其他文档约束 | 逐份核对 `XY-ARCH-005/007/008/009/010/011`、`XY-COMPAT-001`、`XY-DESIGN-004/005/006`、原型、`XY-PLAN-015/016/017/021`、`XY-SPEC-001/002/003/004/005`、`XY-ENG-001/002` | 均在 §3 有落点；引用文件名核对存在（见下） |
| 代码定位复核 | 检查目标文件与符号：bootstrap 行、SourcePanels 顺序、Discover ScrollView、main.rs、fonts spec/download、shelf_covers、article_fixture、source import、source_store update | 全部与本文一致；未修改代码 |
| 门禁基线 | `python3 tools/ui_gate.py`；`python3 tools/engine_gate.py` | ui_gate 0 errors / 1 warning（app.slint=760 冻结上限）；engine_gate v1.6 members=15 target 11/11 0/0 |
| schema/迁移 | 列目录检查 `migrations/` | 止于 `0011_normalize_book_groups.sql`，无 `0012+` |
| 行数/门禁约束 | `wc -l` 核对关键存量文件；对比 `XY-ARCH-007 §2.8` | `app.slint=760` 不增；`SourcePanels` 788 等存量不得增长，方案已规定拆分 |
| 文档引用存在性 | 脚本提取本文引用的 `docs/*` 路径并检查文件存在 | PASS：27 个文档路径引用全部存在（另 1 个为通用占位表述不计）；代码路径中 61 个既有文件/目录存在，其余 4 个为方案新建文件（`PaperIcon.slint`、`AccountMenu.slint`、`SourceRuleForm.slint`、`native_source/explore.rs`）、1 个为符号后缀，已明确标注为待实施/方法名 |
| 表格/编号一致性 | 脚本核对 WIN-001～WIN-010、CHAIN-01～CHAIN-05 标题与总表数量 | 10 + 5 全匹配 |
| 索引/README 同步 | 检查 `00-项目文档总索引.md` 版本号/地图行、`README.md` 摘要/表行、登记指针 | 已同步（见提交 diff） |
| 提交前静态检查 | `git diff --check`；`git diff --stat` 确认仅文档改动 | PASS；`Cargo.lock`/业务代码/迁移零改动 |

## 12. 实施提示词（可直接转发/执行）

```text
基于 XY-PLAN-022（docs/plan/XY-PLAN-022_Windows真机问题与网页到前端链路缺口统一修复方案_v1.0.md）推进星阅 Windows 真机问题与网页到前端链路缺口修复。
基线：main @ 本方案落库提交；工作树先确认干净，核对 git status/git log。
硬约束：遵守 XY-ARCH-005/007/008/009/010/011、XY-COMPAT-001、XY-DESIGN-004/005/006、最新整合原型、XY-PLAN-015/016/017/021、XY-SPEC-001/003/004、XY-ENG-001/002；app.slint=760 不得增行；新文件 ≤400 行；不改 Cargo.lock、不新增依赖或 crate；schema v11 无 0012+ 迁移；真实源失败不回落夹具/不造假正文，不改历史不 force push。
执行顺序：Wave 1（WIN-001/003/004/006/008）→ Wave 2（WIN-002）→ Wave 3（WIN-005/007/010 + CHAIN-01/02）→ Wave 4（WIN-009，依赖 WIN-008 布局）。每波：实现（补注释）→ 根/桌面 cargo fmt --check、ui_gate.py、engine_gate.py v1.6、git diff --check、对应单测/回环集成 → 证据落盘 → 更新 01_issue_register/03_gap_register/XY-PLAN-021/索引/README/XY-IMPL → 提交。未执行全量/Windows 构建/真机复验的项标“已实现·待真机复核”，不得写成关闭。全部完成后触发 windows-build，按 XY-PLAN-022 §8.2 逐项真机复验并截图，回填状态与 SHA-256/run id。
```