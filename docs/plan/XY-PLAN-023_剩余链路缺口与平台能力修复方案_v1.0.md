# XY-PLAN-023：星阅剩余链路缺口与平台能力修复方案 v1.0

> 状态：**Wave 1–4 已实现·待真机复核；Wave 5A 按 Step 0 结论不列为缺口（multipart）；Wave 5B/5C 已实现（zstd 解压 + socks5/5h 代理）；5D 可选组件管理/开关/协议 + 挑战自动回注（求解一次→Cookie→重放一次）+ Windows WebView2 sidecar 本体（独立 crate，Windows target check 通过）已实现，真机验证待做；CHAIN-05 阅读页内嵌图片已实现并接入阅读页（`XY-IMPL-066`/`XY-ADR-0018`，首期仅 PNG，差异与真机验证见该记录）**（2026-12-29 状态同步，见 §13/§14）
>
> 规划基线：`main @ 4f240f4 feat(chain): 完成详情规则编辑与CHAIN-01/02/04首轮修复`（工作树干净；Gitee / GitHub 同步）
>
> 承接关系：`XY-PLAN-022`（Windows 真机问题与网页到前端链路缺口统一修复方案）已完成 WIN-001～WIN-010 首版与 CHAIN-01/02/04 首轮；本方案只处理其后仍未完成的收尾与独立平台能力项，不重复已完成内容。
>
> 本文只制定方案、约束、验收与自查；**本轮不修改业务代码、UI、schema、依赖与 `Cargo.lock`**。CHAIN-05（阅读页内嵌图片与资源规则）按既定边界**不在本方案内**。

## 1. 目标、范围与停止线

### 1.1 目标

1. 收口 `WIN-007`：书源导入的文件/网络输入读取与解析全部后台化、补忙态/取消/代次、明确拖拽是否可落地的 Spike 结论。
2. 收口 `CHAIN-02`：把书架已验证的远程封面下载/缓存/占位机制变成全应用共用封面能力，补齐详情、发现/分类书单、订阅列表/详情/舞台的图片封面控件。
3. 补齐 `CHAIN-03` 完整文件工具端口：多选/保存路径/目录选择、二进制受限读取、原子写、拖拽能力边界、Android SAF 能力设计与接入点，并接入本地 TXT 导入等现有入口。
4. 补齐 `CHAIN-04` 剩余网络能力：全局/系统/直连/手动代理与维护页代理配置 UI、socks 代理评估、zstd 与 multipart 的依赖/语料决策、WebView/JS 挑战求解的 ADR/Spike/实现门槛。
5. 把架构、UI、数据契约、安全、工程门禁与文档治理约束集中成可核对清单；每项都有落位、步骤、测试、验收、边界与回退。

### 1.2 纳入项

| 阶段 | 项目 | 说明 |
|---|---|---|
| 本方案 Wave 1 | `WIN-007` 收尾：后台读取/抓取、导入忙态、取消/代次、拖拽 Spike | 原 WIN-007 已支持粘贴/文件路径/URL 文本读取，但选择文件、读盘、网络抓取仍在 UI 回调同步执行；无忙态/取消；拖拽未接 |
| 本方案 Wave 2 | `CHAIN-02` 收尾：详情/发现/订阅图片封面 | 书架已有图片封面；详情页无封面槽位，`ExploreBookItem` 未投影 `cover_url`，订阅列表/网格/详情只有文字占位封面 |
| 本方案 Wave 3 | `CHAIN-03` 完整文件工具端口 | 在 WIN-007 最小 `pick_text_file/read_text_limited` 基础上补全桌面端口、平台适配、错误模型、原子写、拖拽边界、Android SAF 设计与接线 |
| 本方案 Wave 4 | `CHAIN-04` 代理设置 UI 与共享全局代理（无新增依赖部分） | 设置与维护页新增网络代理配置；全生产网络 fetcher 共享代理策略；现有 http/https 代理可用、系统/直连/手动切换持久化与脱敏 |
| 本方案 Wave 5A | `CHAIN-04` multipart 传输能力（先做语料/契约门槛） | 优先用无新增依赖的手写 multipart 编码；仅在语料/契约证明需要时实施；若不需要保持明确未支持并记录 |
| 本方案 Wave 5B | `CHAIN-04` zstd 响应解压（依赖审批门槛） | 需确认 reqwest `zstd` feature 及 `Cargo.lock` 变化；未获批前明确识别并报错，不把压缩字节当正文 |
| 本方案 Wave 5C | `CHAIN-04` socks 代理（依赖审批门槛） | 需确认 reqwest `socks` feature 及 `Cargo.lock` 变化；未获批前保持显式 Unsupported 与清晰提示 |
| 本方案 Wave 5D | `CHAIN-04` WebView/JS 挑战求解（ADR/Spike/平台边界门槛） | 先立 ADR 与 Spike，再加平台依赖；Windows 先行，Android/其他平台后续；未获批保持 `UnsupportedBrowserSolver` 降级 |
| 不做（独立阶段） | `CHAIN-05` 阅读页内嵌图片与资源规则 | 涉及排版核心内容模型、分页/页帧/缓存键与渲染层，按 `XY-PLAN-022 §6.15` 后置独立阶段 |

### 1.3 不做与停止线

- **不改 `Cargo.lock`、不新增 crate/第三方依赖**（除 Wave 5B/5C/5D 经用户明确批准并单独提交依赖变更外）；任何新增依赖前先做 Spike/语料证据并更新 ADR。
- **schema 仍为 v11、无 `0012+` 迁移**；代理设置复用现有 `app_settings` 键值表，不新增表/列；封面缓存继续走既有 `content_cache_entries`（`CacheKind::Image`），不改 schema。
- **`apps/reader-desktop/ui/app.slint` 仍不得超 760 行（当前 759 行）**；新文件 ≤400 行；存量迁移文件不得继续增长；禁止用抬高基线绕过门禁。
- **CHAIN-05 不做**：不增加阅读正文图片块、不修改分页/页帧/缓存键、不改 `XY-SPEC-002/003` 阅读内容模型。
- **不伪造成功**：真实封面失败/加载中显示现有纸墨文字占位，不生成假图；文件/网络导入失败保留中文安全提示；代理/压缩/WebView 未支持时显式提示，不静默直连或把压缩字节当正文。
- **敏感信息安全**：代理 URL 中的账号密码不得进入普通设置表、日志、诊断或错误文案；在平台安全存储（P-01）未落地前，设置页手动代理**拒绝带 userinfo 的 URL**，只接受 `http://host:port` / `https://host:port`（socks 获批后同理先支持无认证或另立安全存储方案）。
- **遵循平台/架构边界**：`cfg(target_os)` 只在 `xy-reader-platform`；`xy-reader-app` 仍只依赖 `xy-reader-model`；Feature 不直接 IO/网络；UI 线程不阻断；不引入 WebView 依赖（未过 ADR 前）。
- 不重写 Git 历史、不 force push；文档提交同步推送 `origin`（Gitee）与 `github` 的 `main`。

### 1.4 完成判定

- Wave 1～4 每项都有自动化/回环测试、门禁与 Windows 真机复验；Wave 5 每项有独立决策记录（实施或明确不实施）且不阻塞前四波收口。
- `WIN-007` 与 `CHAIN-02/03/04` 登记状态按证据更新（已实现/暂不实施/已关闭），不把“已写方案”当“已关闭”。
- 全局门禁：根/桌面 `cargo fmt --check`、`python3 tools/ui_gate.py`、`python3 tools/engine_gate.py`、`git diff --check`、schema v11、`Cargo.lock` 无未批准 diff、`app.slint` ≤760。
- 文档同步：本文件、`XY-PLAN-022` 状态指针、`01_issue_register.md`、`03_gap_register.md`、`XY-ARCH-005/009/011`、`XY-DESIGN-006`、必要的 `XY-COMPAT-001`/`XY-SPEC-003`/ADR/`XY-IMPL-*`、`00-项目文档总索引.md`、`README.md`。

## 2. 基线核查与剩余项总账

### 2.1 仓库与门禁基线（2026-12-29 核查）

| 项目 | 现状 | 核查命令/证据 |
|---|---|---|
| 仓库/分支 | `/home/user/Doubao/chats/38461405970773506-integration`，`main @ 4f240f4`，工作树干净 | `git status --short`；`git log -1 --oneline` |
| 目标架构 | 11 个 `xy-reader-*` + 2 壳（`apps/reader-desktop`、`apps/xy-doctor`） | `python3 tools/engine_gate.py` → v1.6，members=15，target 11/11，0/0 errors/warnings |
| UI 门禁 | `app.slint=759` 行；`ui_gate` errors=0 warnings=0 | `python3 tools/ui_gate.py` |
| 数据 schema | v11，最后迁移 `0011_normalize_book_groups.sql` | `ls crates/xy-reader-store/src/database/migrations` |
| 依赖现状 | `Cargo.lock` 无 `zstd`、`tokio-socks`、`mime_guess`；有 `async-compression`、`http-body-util`（现有依赖传递） | `grep '^name = "' Cargo.lock` |
| 关键文件行数 | `app.slint=759`、`source.rs=710`、`source_import.rs=90`、`shelf_covers.rs=363`、`subscription.rs=1346`、`subscription_reader.rs=204`、`SourcePanels.slint=649`、`SubscriptionPanels.slint=646`、`ContentCards.slint=280`、`DiscoverPanels.slint=672`、`BookDetailPage.slint=243`、`MaintenancePage.slint=548`、`maintenance.rs=345` | `wc -l` 实测 |
| 行数/门禁规则 | 新文件 ≤400 行；`app.slint` ≤760；`bindings` 禁止 `let _ =`；`xy_reader_platform` 仅 composition 引用 | `tools/ui_gate.py`、`tools/engine_gate.py` |

### 2.2 剩余项总账

| 编号 | 现状/问题（已核查代码） | 目标 | 波次 |
|---|---|---|---|
| `WIN-007-R1` | `bindings/source_import.rs` 在 `pick-import-file` 回调里同步调用 `pick_text_file` + `read_text_limited`；`fetch_import_text` 在 `on_import_sources` 回调里同步建 `NetClient/NetHttpFetcher` 并请求 | 文件选择/读取/URL 抓取全部走 `AsyncTasks` 后台任务；UI 显示读取中/导入中；关闭/重开取消旧请求 | Wave 1 |
| `WIN-007-R2` | 导入没有忙态，按钮可重复触发；`RequestGenerations.import` 槽存在但未使用；`BookSourceFeature::import_json` 含解析+upsert+reload 全在 UI 线程 | 用 `import` 代次防重/防过期回填；解析/写入拆后台任务；成功/失败/关闭弹窗语义完整 | Wave 1 |
| `WIN-007-R3` | `SourceImportDialog` 固定 452px 高，只有文本框+单行提示+按钮；没有选中文件名/清除；拖拽区域仅提示“后续完善” | 拆 `SourceImportDialog.slint`；补忙态禁用、状态文案、文件选择/清除；拖拽按 Spike 结果决定实现或如实标注 | Wave 1 |
| `CHAIN-02-R1` | `BookDetailPage.slint` 无封面属性/控件；`BookDetail.cover_url` 已存在但未投影 | 详情页增加 3:4 封面槽位 + 图片叠层 + 现有纸墨文字占位；加载/失败/关闭显示封面时占位 | Wave 2 |
| `CHAIN-02-R2` | `ExploreBook.cover_url` 已存在，但 `ExploreBookItem` 未含封面字段，`ContentCards` 行/网格卡只有 `cover-index`+标题文字封面 | 发现/分类书单行/网格卡投影 `cover_url/cover_image` 并接入共享 loader | Wave 2 |
| `CHAIN-02-R3` | `SubscriptionArticle.cover_url` 已存在；`SubscriptionResourceItem` 与详情/舞台只有 `cover-index/cover-text` 文字封面 | 订阅列表行/网格卡/详情/舞台封面槽位接入图片封面与占位；按 URL 回填不串位 | Wave 2 |
| `CHAIN-02-R4` | `shelf_covers.rs` 的下载/缓存/回填逻辑与书架刷新耦合（`finish_cover_probe` 仅刷新 `Route::Shelf`）；Image 缓存清理后 `AppState.cover_cache` 内存条目未失效 | 抽共享 `cover_loader`/`cover_surface`；按当前路由刷新当前展示面；清理 Image 缓存同步失效内存封面 | Wave 2 |
| `CHAIN-03-P1` | `xy-reader-platform::files` 只有 `pick_text_file`、`read_text_limited`、`decode_text`，返回 `String` 错误；无多选/保存/目录/二进制读/原子写 | 补全桌面文件端口与结构化错误；保留现有兼容包装供 WIN-007 使用 | Wave 3 |
| `CHAIN-03-P2` | 无原子写；诊断/备份导出与本地 TXT 导入仍手输路径（`bindings/import_book.rs` 需核查接入） | `write_atomic`（同目录临时文件+替换）、`read_binary_limited`；本地 TXT 导入加“选择文件”；备份/诊断可选另存按确认接入 | Wave 3 |
| `CHAIN-03-P3` | 拖拽未验证 Slint 1.19.1 外部文件释放路径是否能传给 Rust | 先做最小 Spike：`DropArea`/平台窗口文件拖放是否可用；可用则接入导入弹窗/本地 TXT，否则保留选择文件并如实标注 | Wave 3 |
| `CHAIN-03-P4` | Android 当前返回 Unsupported；无 Android 新壳/SAF 接入 | 完成端口契约与 Android SAF 适配设计（URI/多选/持久授权/流式读写），在 Android 新基线（`XY-PLAN-010`）落地；本波不改 Android 壳 | Wave 3（设计）/后续壳落地 |
| `CHAIN-04-N1` | `RequestOptions.proxy` 仅支持 URL options 级 http/https；无全局/系统/直连切换；设置页无网络配置 | 新增 `NetworkSettings`（`app_settings["network.settings"]`）与维护页代理卡片；全生产 NetClient 共享 `ProxyHandle`；支持 system/direct/manual | Wave 4 |
| `CHAIN-04-N2` | 代理设置无 UI、诊断不记录代理模式；无效/不支持代理 URL 只在 URL options 记录 issue | 保存校验 + 中文错误；诊断只记录模式/阶段，不记录 URL 凭据；修改后无需重启立即生效下一请求 | Wave 4 |
| `CHAIN-04-N3` | `socks5/5h/4` 在 `apply_url_options` 标 Unsupported 后继续直连；reqwest 无 `socks` feature，`Cargo.lock` 无 `tokio-socks` | 先明确依赖门槛：未获批保持显式 Unsupported 且回退到全局策略（不绕过代理）；获批后独立依赖提交+本地 mock SOCKS5 测试 | Wave 5C |
| `CHAIN-04-N4` | reqwest 仅启用 gzip/brotli/deflate；`Cargo.lock` 无 `zstd` | 先统计语料需求；未获批前检测 `Content-Encoding: zstd` 并显式报不支持；获批后单独依赖提交+压缩体/解压上限测试 | Wave 5B |
| `CHAIN-04-N5` | 无 multipart 请求模型/JS 构造；现有 `XY-COMPAT-001` JS API 未定义 FormData | 先语料/契约核对；需要时实现无新增依赖的 multipart 编码与 `NetRequest` 字段；不需要时保持明确范围说明 | Wave 5A |
| `CHAIN-04-N6` | `xy-reader-platform::browser` 仅占位 `UnsupportedBrowserSolver`；`NetClient` 遇到挑战只分类不求解；`webView:true` 记 Unsupported | 先立 ADR + Windows Spike（WebView2 方案/依赖/线程/安全）；获批后再做平台 `BrowserSolver` 与一次挑战重试；默认仍降级不伪造 | Wave 5D |
| `CHAIN-04-N7` | 最近网络失败摘要只记源/阶段/类别/耗时；未覆盖代理模式与压缩不支持诊断 | 扩展诊断摘要字段（模式、子类别）并脱敏；维护页代理设置错误/网络失败文案安全中文 | Wave 4/5 |

### 2.3 已核对代码定位

- 书源导入：`apps/reader-desktop/src/bindings/source_import.rs`（90 行）、`bindings/source.rs`（710 行，导入回调约 453～505 行）、`bindings/source_rules.rs`、`ui/components/SourcePanels.slint`（649 行，`SourceImportDialog` 521～649 行）、`ui/pages/SourcePage.slint`、`ui/routes/SourceRoute.slint`、`crates/xy-reader-platform/src/files.rs`、`crates/xy-reader-app/src/features/source/mod.rs`、`crates/xy-reader-app/src/source/usecases/import_book_sources.rs`、`apps/reader-desktop/src/async_tasks.rs`。
- 封面：`apps/reader-desktop/src/bindings/shelf_covers.rs`（363 行）、`bindings/bookshelf.rs`（1119 行）、`bindings/explore.rs`、`bindings/book_detail.rs`、`bindings/subscription.rs`（1346 行）、`bindings/subscription/subscription_reader.rs`（204 行）、`ui/pages/BookDetailPage.slint`、`ui/components/ContentCards.slint`、`ui/components/DiscoverPanels.slint`、`ui/components/SubscriptionPanels.slint`、`ui/pages/ExploreBooksPage.slint`、`ui/page_ui.slint`；模型 `xy-reader-model/src/search/book_detail.rs`、`explore/explore_book.rs`、`subscription/subscription_article.rs` 均已有 `cover_url: Option<String>`。
- 文件工具：`crates/xy-reader-platform/src/files.rs`（PowerShell/`osascript`/`zenity` 选择文本文件；`decode_text` UTF-8/BOM、UTF-16 BOM）、`crates/xy-reader-platform/src/fonts/picker.rs`、`apps/reader-desktop/src/composition/mod.rs`（re-export）、`bindings/import_book.rs`。
- 网络/代理/挑战：`crates/xy-reader-net/src/{request.rs,client.rs,blocking.rs,challenge.rs,error.rs}`、`crates/xy-reader-net/Cargo.toml`、`apps/reader-desktop/src/{main.rs,composition/bootstrap.rs,composition/native_source/mod.rs,composition/dictionary_router.rs,bindings/fonts.rs,bindings/shelf_covers.rs,bindings/source_import.rs}`（存在多个独立 `NetClient/NetHttpFetcher` 实例）、`crates/xy-reader-platform/src/browser/mod.rs`、`crates/xy-reader-js/src/host/dispatch_io.rs`、`crates/xy-reader-net/src/feed/fetch.rs`。
- 设置/维护页：`crates/xy-reader-model/src/settings/*`、`crates/xy-reader-store/src/.../settings_repository.rs`、`crates/xy-reader-app/src/features/settings/maintenance.rs`、`apps/reader-desktop/src/bindings/maintenance.rs`（345 行）、`bindings/maintenance_tasks.rs`、`ui/pages/MaintenancePage.slint`（548 行）。
- 架构/UI/门禁文档：`docs/design/XY-ARCH-005`、`XY-ARCH-007`、`XY-ARCH-008`、`XY-ARCH-009`、`XY-ARCH-010`、`XY-ARCH-011`、`XY-DESIGN-005/006`、`docs/compat/XY-COMPAT-001`、`tools/ui_gate.py`、`tools/engine_gate.py`。

## 3. 文档约束总表

> 实施前先核对本节；实现与既有文档冲突时以文档为准，需变更口径时先改文档/ADR并复核，再改代码。

### 3.1 架构与模块边界约束

| 文档 | 关键约束 | 本方案落点 |
|---|---|---|
| `XY-ARCH-005` | Feature 不直接 IO/网络/数据库；页面不直连 Host；端口只暴露领域语义；`SettingsRepository` 读写 `app_settings` 非敏感设置；敏感凭据走平台安全存储引用 | 文件选择/读写/网络加载在 Platform/组合根，Binder 只编排后台任务；代理设置模型/仓储/UseCase 分层；代理凭据不进 `app_settings` |
| `XY-ARCH-007` | 11 个目标 `xy-reader-*` + 2 壳白名单；`app` 默认只依赖 `model`；`cfg(target_os)` 只在 `xy-reader-platform`；新文件 ≤400 行；存量迁移文件按棘轮不增长；禁止 `utils.rs/helpers.rs/common.rs/misc.rs` | 新模块按职责命名；平台适配只放 `xy-reader-platform`；封面/文件/代理各自拆文件控制行数 |
| `XY-ARCH-008` | 共享无头核心 + 平台薄 Binder + 每端独立 Shell；状态归属清晰；Slint 组件纯展示、不访问 Feature/Host；UI 回调只转发意图 | 新增 `SourceImportDialog`/`CoverArt`/`NetworkSettingsCard` 均为纯展示组件；图片/状态由 Binder 投影 |
| `XY-ARCH-009` | 平台能力矩阵是现状/降级依据；文件选择 Windows/Android 标 🟡/⬜；WebView/浏览器挑战 1.0 仅接口占位、不引入 WebView；不引入 WebView2 作为 UI 基础；缺能力显式 Unsupported 不伪装成功 | CHAIN-03 平台适配与能力矩阵更新；代理/WebView 逐项登记；未过 ADR 不引入 WebView 依赖 |
| `XY-ARCH-010` | 源抓取经端口/调度；规则不直接操作平台；失败归一化；Cookie 仅内存、不落盘/备份/诊断 | 书源导入 URL 抓取复用 `xy-reader-net`；WebView 仅在源显式 `webView`/挑战路径、Cookie 仅写内存 |
| `XY-ARCH-011` | UI 主线程不做网络/JS/大文件/长 SQLite 事务；取消/超时/背压必须有界；用户文案与技术细节分离；日志/诊断脱敏不含 Cookie/Token/密码/完整正文/规则；凭证不进普通表/日志/诊断/备份；诊断只读聚合 | WIN-007 文件/网络/解析后台化；封面后台解码；代理 URL 凭据不落盘不日志；代理/压缩/WebView 诊断脱敏 |
| `XY-ENG-001/002` | 代码/命名/目录规范；门禁 L0–L5；新文件与行数棘轮；不绕过门禁 | 实施每步跑 `ui_gate`/`engine_gate`/`fmt`/`git diff --check` |

### 3.2 UI 架构与界面设计约束

| 文档 | 关键约束 | 本方案落点 |
|---|---|---|
| `XY-ARCH-008` / `XY-DESIGN-005` | 路由/浮层/Layout/Theme 边界；桌面自适应断点；Slint 实现规范；页面数据由 Route/投影层传入 | 不新增 Route；导入弹窗/封面/代理卡片沿用现有页面和响应式布局；不把业务状态复制进 Slint 本地属性 |
| `XY-DESIGN-006`（现行纸墨规范 + 整合原型） | 页面结构/配色/圆角/间距/字体 token；不硬编码颜色/字号；封面保持 3:4 与纸墨占位；维护页是设置与维护入口，不新增 Route；导入弹窗/导入页现有结构 | 新组件只用 `Theme` token；封面加载中/失败显示现有纸墨文字占位且不跳高度；维护页内嵌 `NetworkSettingsCard`；导入弹窗按原型补选中文件/忙态/拖拽注记 |
| `XY-DESIGN-006 §7` / 维护页口径 | 维护页已有应用外观、缓存概览、诊断、备份与恢复区块；busy 语义、空态/错误态/二次确认、失败不假成功 | 代理卡片遵循 busy/保存成功/错误提示；不破坏现有诊断与备份区块；网络失败摘要继续展示 |
| 现行整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` | 界面按现行原型，不删减区块；未实现能力如实标注“当前口径/后续完善”，不伪造 | 拖拽若 Spike 不可行，保留原型拖拽区并注记；封面用现有纸墨占位；代理设置按维护页卡片语言新增 |

### 3.3 数据、接口与兼容约束

| 文档 | 关键约束 | 本方案落点 |
|---|---|---|
| `XY-SPEC-001` / `XY-SPEC-006` | 数据模型/表结构/schema v11 冻结；无 `0012+` 迁移；非敏感设置复用 `app_settings`；备份归档覆盖设置表；缓存元数据 `content_cache_entries` + `CacheKind` | 代理设置存 `app_settings["network.settings"]`；封面缓存复用 `CacheKind::Image`；无新表/迁移 |
| `XY-SPEC-002` / `XY-SPEC-003` | 排版规格/内部接口契约；CHAIN-05 涉及内容模型与分页缓存键，必须独立阶段 | 本方案不改排版/正文内容模型/缓存键；端口变更同步 `XY-SPEC-003`（如文件/浏览器端口调整） |
| `XY-COMPAT-001` / `docs/compat/api-list.json` | Legado 兼容边界、JS API 明细与状态；不支持项不能静默假装支持 | multipart 若新增 JS API 语义必须先更新契约与清单；WebView/`webView:true` 未实现保持 `unsupported_1_0`/显式错误 |
| `XY-PLAN-015/016/017/022` | 排版内置优先、UI 原型对齐、GAP 修复口径、已完成链路不重复改 | 本方案承接 022 未完成项；不触碰 CHAIN-01 真实正文/CHAIN-05 内嵌图片与已关闭批次 |

### 3.4 工程、安全与文档治理约束

- 门禁命令：根 `cargo fmt --all --check`；桌面 `cd apps/reader-desktop && cargo fmt --check && cargo check --offline`（及 `--tests` 编译校验）；`python3 tools/ui_gate.py`；`python3 tools/engine_gate.py`；`git diff --check`；`git diff -- Cargo.lock` 为空；无 `0012+` 迁移。
- `bindings` 禁止 `let _ =`；禁止硬编码颜色/字号/图标符号；`app.slint` 行数 ≤760；新文件 ≤400；不新增依赖除非单独批准。
- 安全：所有网络输入仅允许 `http(s)`（浏览器求解仅 http(s)），拒绝 `file:`/`data:`/`javascript:`；代理 URL 不含 userinfo 才能保存；日志/诊断/错误不输出绝对路径（诊断只脱敏路径）与代理凭据；Cookie 仅内存。
- 证据口径：写“通过/完成”必须附命令、数量、截图/日志/真机信息；Windows 真机未回传只标 🟡；不写“预计通过”。
- 证据目录建议：`docs/test/evidence/remaining-chains-20261229/`（每波记录命令/退出码/日志/截图/真机结果）；最终实现另补 `XY-IMPL-*` 实现记录并按 `00-项目文档总索引.md`/README 登记。

## 4. 外部同类项目参考与借鉴

> 只借鉴职责边界、交互口径与失败兜底，不照搬依赖栈或 UI 结构；以下以 Legado 系/legado-with-MD3/legado-rust-engine/TRNovel/LNReader 的公开行为口径为参考。

| 主题 | 参考做法 | 借鉴到本方案 | 不照搬 |
|---|---|---|---|
| 书源导入 | Legado 系支持本地文件/网络地址/文本导入，统一进入书源解析与校验；文件选择走平台系统对话框/Android 文档选择器，不要求用户手输绝对路径 | 输入判定统一、后台读取、错误区分读取失败/解析失败/写入部分失败；`pick_files` 端口与平台适配 | 不复制 Android Activity 逻辑到 Feature；不在 UI 线程读取/解析 |
| 封面加载 | 同类阅读器统一图片加载器：URL/本地路径 → 内存缓存/磁盘缓存 → 列表项占位；失败不阻塞列表，同一 URL 并发去重 | 共享 `cover_loader` + `cover_surface`；按 URL key 回填；占位保持文字封面与版式 | 不引入第三方图片库依赖；不把 Cookie/凭据随意带给所有 CDN |
| 文件工具 | 书源/本地 TXT/备份导出共用原生打开/保存/目录对话框；Android 走 SAF URI 流式读写与持久权限 | 平台 `files` 端口覆盖 pick/save/dir/read/write；Android SAF 契约先定，壳落地时注入 | 不让业务直接拿任意路径访问 Android 文件系统；不用字符串拼接命令 |
| 网络代理 | 同类阅读器提供系统代理/手动代理配置，并按请求覆盖；代理失败显式归类而非静默直连 | 全局共享 `ProxyHandle` + 设置页手动代理；URL options `proxy` 优先；socks/zstd/multipart 先证据后依赖 | 不在普通设置表保存密码；不允许多个 NetClient 各持一份代理配置 |
| WebView/JS 挑战 | Legado 系用 WebView 处理需浏览器验证站点并回注 cookie 再重放；仅作为挑战/登录路径，不用于普通页面 | 平台 `BrowserSolver` 独立实现、默认 `Unsupported`、一次求解重放、超时/取消/域限制、Cookie 仅内存 | 不把 WebView 塞进 `xy-reader-net`；不引入 WebView2 作为 UI 基础；不把浏览器 DOM 当普通正文兜底 |

## 5. 总体分层与数据流

### 5.1 书源导入（WIN-007 收尾）

```text
SourceImportDialog（纯展示：busy/status/error/input）
  → Bindings/source_import.rs（代次 RequestGenerations.import；取消旧任务）
    → AsyncTasks 后台任务 1：选择文件（平台）或读取文件（Platform files）/抓取 URL（xy-reader-net）
    → UI 线程收到文本（或错误） → AsyncTasks 后台任务 2：ImportBookSources 解析+upsert（只依赖端口）
    → UI 线程 apply：刷新书源列表/摘要/错误；成功关闭弹窗，失败保留弹窗
```

- UI 线程只做状态投影；文件路径/文本/解析结果不跨线程碰 Slint 对象；旧代次结果丢弃。
- 选择文件对话框自身也在后台任务中执行，避免 PowerShell/osascript/zenity 等待期间卡 UI；取消返回 `Ok(None)` 不报错。

### 5.2 封面（CHAIN-02 收尾）

```text
各页面/Route 投影模型（书源封面 URL 来自已有模型字段）
  → cover_loader::cover_image(state, url, show_covers)（立即返回已加载图或空，未命中登记 Pending）
  → cover_surface 在列表/详情投影后调用 schedule_pending_covers
  → AsyncTasks：缓存命中探测 / 远程下载 / 魔数校验 / 原子落盘 / 失败记录诊断
  → UI 线程 finish：小图解码 → cover_cache 按 URL key 回填 → 通知 cover_surface 只刷新当前展示面
```

- 不按列表下标缓存，统一按规范化 URL/path key；同一 URL 并发只发一次请求。
- 关闭“显示封面”时任何页面都不读盘/下载/解码；清理 Image 缓存后同步清内存 `cover_cache`，下次投影重新后台探测。

### 5.3 代理与网络（CHAIN-04 Wave 4）

```text
MaintenancePage/NetworkSettingsCard ↔ Bindings/network_settings.rs ↔ SettingsFeature/UseCase ↔ SettingsRepository(app_settings["network.settings"])
  → 保存成功后更新共享 ProxyHandle（Arc<RwLock<ProxyPolicy>>）
  → 所有生产 NetClient（native source / dictionary / feed+article / cover / import / fonts）共享同一 ProxyHandle
  → NetClient::client_for：请求级 proxy（URL options）优先 → 否则 ProxyHandle（System/Direct/Manual）
```

- `System`：沿用 reqwest 默认系统/环境代理行为；`Direct`：显式禁用代理；`Manual`：仅允许无 userinfo 的 `http://host:port` / `https://host:port`（socks 在 Wave 5C 批准后扩展）。
- 代理配置变更后清空按代理 URL 缓存的 Client，下一请求生效；不改 schema、不要求重启。

### 5.4 文件工具（CHAIN-03）

```text
UI（导入弹窗/本地 TXT 导入等）
  → Bindings 后台任务
    → xy-reader-platform::files（平台对话框 + 受限读 + 原子写）
      ├─ Windows：PowerShell -STA 系统对话框（UTF-8 JSON/行输出），无新增依赖
      ├─ macOS：osascript
      ├─ Linux：zenity，缺省回退 kdialog；都不可用则明确 Unsupported
      └─ Android：SAF 端口契约（新壳落地时注入 ContentResolver 实现）
```

### 5.5 各层职责与禁止项

| 层 | 本方案职责 | 禁止项 |
|---|---|---|
| Slint UI 组件 | 纯展示：忙态、占位、图片叠层、代理表单；只发意图回调 | 不访 Host/DB/网络；不存业务状态机；不硬编码颜色/字号 |
| Desktop Bindings/组合根 | 代次/异步任务编排、平台/网络适配器装配、投影到 Slint；代理设置与共享 ProxyHandle 接线 | 不在 UI 线程读文件/抓网/解析大 JSON；`bindings` 不出现 `let _ =`；不直接写数据库 SQL |
| `xy-reader-app` | WIN-007 导入解析/写入任务封装（可拆后台任务）、设置用例（保存代理等）、封面/文件/网络端口调用编排 | 不依赖实现 crate（仅 `xy-reader-model`）；不出现平台类型/路径/HTTP 细节 |
| `xy-reader-platform` | 文件对话框/受限读写/原子写；浏览器能力占位/后续实现；`cfg(target_os)` 集中处 | 不把 UI/Feature 状态塞进平台；不新增依赖除非批准 |
| `xy-reader-net` | 受限制网络抓取、代理策略计算/Client 缓存、压缩/错误分类、诊断元数据 | 不依赖 platform/UI；不静默把不支持当成功；不输出凭据日志 |
| `xy-reader-model` / Store | 非敏感设置模型/仓储键；封面缓存元数据 | 不新增 schema 迁移；不存代理凭据/登录态 |

## 6. 分项详细设计

### 6.1 WIN-007 收尾：后台导入、忙态/代次与拖拽

#### 6.1.1 UI 结构与交互

- 将 `SourcePanels.slint` 中 `SourceImportDialog`（521～649 行）拆为 `apps/reader-desktop/ui/components/SourceImportDialog.slint`（新文件 ≤400），`SourcePanels.slint` 只保留 `import { SourceImportDialog }` 与调用点，避免 649 行继续增长。
- 组件属性/回调：
  - `in property <bool> busy;`
  - `in property <string> status-text;`（“正在选择文件… / 正在读取文件… / 正在抓取网络书源… / 正在导入…”）
  - `in property <string> selected-file;`（仅显示文件名，不显示绝对路径）
  - `in-out property <string> import-json;`
  - `in property <string> error;`
  - `callback pick-file-requested(); callback clear-file-requested(); callback import-requested(); callback close-requested();`（按现有 Route 边界接 `SearchUi`，不新增全局状态）。
- 布局：
  - 保留现有文本框、提示条、错误区、取消/开始导入按钮；增加文件信息行（文件名 + “清除”），“选择文件”按钮在忙时禁用；`开始导入` 忙时禁用并显示 `status-text`（或“处理中…”）。
  - 文本框 `enabled: !root.busy`；关闭按钮/遮罩在忙时允许关闭（关闭即取消当前代次，后台结果丢弃；不强制杀线程）。
  - 底部/提示条文案：粘贴 JSON、输入路径/`http(s)` 地址或选择文件；拖拽是否实现见 6.1.3，未实现必须保留“后续完善”注记，不写“支持拖拽”。
  - 错误区文案由 Binder 输出安全中文；不显示绝对路径（如“无法读取所选书源文件，请检查文件权限或文件是否存在”）。

#### 6.1.2 后台化与状态机

- 在 `AppState`/`form_state` 增加会话态 `SourceImportFlow`（不持久化）：
  - `idle`、`loading`（选择/读取/抓取）、`importing`（解析+upsert）三态；保存 `attempt: u64` 与后台任务 token。
  - 打开导入弹窗、关闭弹窗、再次点击“开始导入”均 `RequestGenerations::next(&mut generations.import)`，旧任务完成时代次不匹配直接丢弃，不更新 UI/不关闭新弹窗。
- 任务拆分：
  1. **输入读取任务（后台）**：`resolve_import_input(raw)` + 选择文件读取走 `AsyncTasks::spawn`：
     - `http(s)`：保留现有 15s/10 MiB/仅 `http(s)`/`SourceCancel` 与中文错误；改为异步任务中创建/复用 `NetHttpFetcher`（注入共享 `cover_http` 同一 `ProxyHandle` 的客户端或共享 fetcher，避免每次新建 runtime；若复用共享 fetcher 需保证不阻塞 UI，后台线程调用 `fetch_net` 即可）。
     - 本地路径/`file://`：`pick_text_file`/`read_text_limited` 在后台任务；支持取消对话框返回 `Ok(None)` → 回 `idle` 不清空已输入文本、不报错。
     - 判定规则保持 `XY-PLAN-022 §6.7`：空输入 / `http(s)` / `file://`或本地路径 / `{`或`[` JSON / 其他 → 安全中文错误；不做域名静默补全。
  2. **解析/写入任务（后台）**：`ImportBookSources` 的 `Arc<dyn BookSourceImportPort>` 与 `Arc<dyn BookSourceRepository>` 均是 `Send+Sync`：
     - 新增可克隆任务结构（如 `ImportBookSourcesTask { usecase }` 或 `BookSourceFeature::prepare_import_json(json, now_ms)`）：后台线程调用 `ImportBookSources::execute(json, now_ms)`，返回 `Result<BookSourceImportSummary, ReadingError>`；
     - UI 回调仅 `apply_import_result`：成功更新摘要、重新加载列表、清空输入/关闭弹窗（仅当当前弹窗仍打开且代次匹配）、按 `editing_id` 恢复编辑选中；失败保留弹窗并投影安全错误；技术错误只写日志。
  - `SourceImportFlow` 的 busy/status 由 Binder 投影到 `SearchUi`/`SourceRoute`/`SourcePage`/`SourceImportDialog`；错误清空沿用 `clear_source_error`；关闭弹窗清空 busy/status 并结束当前代次。
- 兼容性：粘贴 JSON 原路径保持；`SourceImportDialog` 回调名如需调整同步 `SourceRoute.slint`/`SourcePage.slint`/`ui_model.rs`，只加必要属性，避免 `app.slint` 增长（当前 759/760）。

#### 6.1.3 拖拽 Spike（先结论后实现）

- **Spike S-DnD-07**（Wave 1 首步，≤半天）：
  1. 检查本仓库锁定 Slint 1.19.1 的 `DropArea`/`DataTransfer` 是否能把外部文件路径传入 Rust 回调（本地 registry 已确认存在 `DropArea` 与核心 `DataTransfer::file_paths`，但 Slint 语言层是否有公开读取/桥接 API 需以实际编译最小样例验证）。
  2. 若可在不新增依赖、不改 `app.slint` 行数前提下接入：`SourceImportDialog` 虚线区域放 `DropArea`，`can-drop` 仅接受文件，`dropped` 把路径交给 Binder 后台读取（同“选择文件”单/多文件边界），悬停高亮用 `Theme.accent-soft`；失败/非文本文件中文提示。
  3. 若不可行：保持“选择文件/粘贴路径”并保留“拖拽文件后续完善”注记；在 `XY-ARCH-009`/`XY-PLAN-023` 记录 Spike 结论，不引入新依赖、不冒充已支持。
- 拖拽实现范围：仅书源导入弹窗与本地 TXT 导入页；不扩展为全局拖放路由。

#### 6.1.4 测试与验收

- 回环/单元：
  - `source_import` 输入判定：空输入、http(s)、404、超时/连接失败、超 10 MiB、非 JSON、JSON 数组/单对象、非法编码/权限失败（用平台测试替身/本地回环）；断言错误为安全中文且不含本机绝对路径。
  - 后台任务/代次：快速连续点击开始导入/关闭弹窗再打开，旧结果不关闭新弹窗、不覆盖新错误；解析失败保留原输入；成功清空输入并恢复选中。
  - 点击选择文件 → 取消 → 保持原文本且不报错；选择超限文件 → 错误显示且 busy 解除。
- 桌面：`cargo check --offline --tests`；若构建/内存允许跑桌面 imports 相关单测并记录；门禁 `ui_gate`（新弹窗文件≤400、`SourcePanels` 净减/不增长、`app.slint` 不增）。
- Windows 真机：粘贴/选择 `.json`/输入本地路径/输入 `http(s)` 四路径；慢网络/断网时 UI 可操作、busy 正确、关闭可取消；成功/失败弹窗状态正确。

### 6.2 CHAIN-02 收尾：详情/发现/订阅图片封面

#### 6.2.1 共享封面加载与刷新

- 将 `bindings/shelf_covers.rs` 拆为：
  - `bindings/cover_loader.rs`（新 ≤400）：`CoverEntry`、URL 规范化/key、`cover_image(state, url, show_covers)`、远程下载/校验（沿用当前 15s/2 MiB/1 attempt、`Accept`、状态码/content-type/魔数/截断校验）、原子写入 `covers/<sha256>.img`、`record_image_cache`、失败记录网络摘要、单 URL 去重/在途状态、待调度 `Pending` 判断、内存缓存上限（建议 LRU 128 条，超过淘汰 `Loaded` 条目但保留磁盘缓存，避免长会话内存增长）。
  - `bindings/cover_surface.rs`（新 ≤400）：`schedule_pending_covers` + `finish_cover_probe` 完成后按当前路由只刷新当前展示面（Shelf / BookDetail / Discover|ExploreBooks / SubscriptionArticles|SubscriptionResource|SubscriptionStage），不整页重载、不触网；`invalidate_cover_memory(state)` 供清理 Image 缓存后调用。
  - `bindings/shelf_covers.rs` 保留薄适配（或删除重导出），`bindings/bookshelf.rs` 调用点保持行为等价。
- 继续遵守：关闭 `appearance.show_covers` 时全页面不读盘/不下载/不解码；本地文件/`file://` 优先；远程失败/加载中返回空图，由 UI 显示现有纸墨文字占位。
- 请求安全：沿用默认 `Accept`/`User-Agent`，不带 Cookie/登录凭据；不跟随任意到 `file:`/`data:`；远程 URL 仅 `http(s)`；诊断只记源/阶段/类别/耗时，脱敏 URL（只显示域名片段）。
- 已知修正：`CacheRepository` 清理 `CacheKind::Image`（或全量清理）成功后，Binder 必须清空 `AppState.cover_cache` 并刷新当前展示面（或让缓存失效标记触发重新探测），否则内存图仍显示；为 `q_cache_image_record`/封面测试加断言。

#### 6.2.2 各页面封面投影与 UI

- 新增 `apps/reader-desktop/ui/components/CoverArt.slint`（新 ≤400，纯展示，使用 `Theme`）：
  - 输入：`width/height` 由父容器决定，`cover-image: image`、`cover-index: int`、`cover-text: string`、`radius`、`title-font` 等；
  - 渲染：底层现有纸墨文字占位（背景 `Theme.cover-spine-color(index)`、边框、书脊条、标题文字）；当 `cover-image.width > 0` 时叠加 `Image { source: cover-image; image-fit: cover; }`，`clip: true`；两者同尺寸切换不跳版；不硬编码颜色/字号。
- 详情页（`BookDetailPage.slint` + `page_ui.slint` + `book_detail.rs` + `cover_surface`）：
  - 模型/投影：`BookDetail.cover_url` 已有；`apply_detail_state` Ready 时设置 `detail-cover-url`（仅用于判断是否有图）与 `detail-cover-image = cover_image(state, url, show_covers)`；非 Ready/Error/清空view时重置为空图/空 URL；Ready 后触发 `schedule_pending_covers`。
  - UI：详情主卡片（216px 高）改为左侧 104×139（3:4）`CoverArt` + 右侧标题/作者/来源/简介；窄屏（`layout-class < 2` 或宽度不足）可缩为 84×112 或上方横排保持可读，简介 `overflow: elide` 不挤出按钮；无封面显示现有文字封面占位；卡片高度可按内容略调但滚动容器仍可达。
- 发现/分类书单（`page_ui.slint`、`explore.rs`、`ContentCards.slint`、`DiscoverPanels.slint`、`ExploreBooksPage.slint`）：
  - `ExploreBookItem` 结构增加 `cover-url: string`、`cover-image: image`；`apply_models_to_ui` 映射 `book.cover_url` 调 `cover_image`；投影完成后 `schedule_pending_covers`（仅当前发现/书单展示时）。
  - `ContentBookRow`（38×52）与 `ContentBookGridCard`（3:4）新增 `cover-image: image` 与 `cover-url`/`has-cover` 判定，将现有封面 `Rectangle` 替换为 `CoverArt`；保留 `cover-index` 文字占位；`DiscoverPanels`/`ExploreBooksPage` 传参，不增加 `DiscoverPanels` 行数（用 `CoverArt` 替换现有内联块，必要时先抽组件再替换保证不增长）。
- 订阅（`page_ui.slint`、`bindings/subscription.rs`、`subscription_reader.rs`、`SubscriptionPanels.slint`、`SubscriptionStagePage/SubscriptionResourcePage`）：
  - `SubscriptionResourceItem` 增加 `cover-url: string`、`cover-image: image`；`project_subscription_list` 用 `article.cover_url` 调 `cover_image`；`SubscriptionResourceRow`/`SubscriptionResourceGridCard` 替换为 `CoverArt`，保留 `cover-index/cover-text` 占位。
  - `SubUi`/相关 global 增加 `sub-detail-cover-url`/`sub-detail-cover-image`（详情面板）与舞台头部封面图片属性（若现有舞台页已有封面占位槽位，复用 `CoverArt` 传 `cover-image`；无封面槽位不新造大图，只保留当前布局）。`apply_subscription_detail` 按选中 article 投影，选中变化/列表刷新后调度封面；`cover_surface` 完成后按当前路由刷新 `project_subscription_list`/`apply_subscription_detail`（避免重建阅读正文）。
  - 订阅源页不变；视频/音频等媒体条目的封面同样走该 loader，下载失败仍显示文字占位，不阻塞打开。
- 页面间共用：所有图片仅在 UI 线程由 `slint::Image::load_from_path` 小图解码；禁止在 Slint 直接给路径读取；图片不写用户数据表。

#### 6.2.3 测试与验收

- 单元/集成：
  - `cover_loader`：已有 local/remote 路径测试保留；新增远程缓存命中/失败占位/魔数坏图拒绝/大小超限/URL 去重/关闭开关不发起任务（可用测试替身注入/计数）；`cover_surface` 字段重置与路由刷新（至少覆盖详情/发现/订阅模型投影辅助函数）。
  - 清理失效：`q_cache_image_record` 增加“清理 Image 后内存封面缓存清空/重新 Pending”测试（或在 Binder helper 测试）。
  - 绑定测试（桌面 `cargo check --tests`）：`ExploreBookItem`/`SubscriptionResourceItem` 投影含 `cover_url` 映射；详情 `apply_detail_state` 设置/清空封面属性；订阅选中切换清空旧封面再填新 URL，避免旧图串位。
- 门禁/截图：`app.slint` 不增（≤760）；新增 `CoverArt.slint` ≤400；`ContentCards`/`SubscriptionPanels`/`BookDetailPage` 不超门禁；宽/窄屏截图：详情、发现行/网格、订阅行/网格、订阅详情；断网/404/坏图占位截图。
- Windows 真机：真实书源搜索→详情显示封面；发现书单显示封面；订阅列表/详情显示封面；关闭显示封面后三页均不下载且显示纸墨占位；断网/坏图不崩不阻塞；清理 Image 缓存后当前页面图片消失并可重新加载。

### 6.3 CHAIN-03 完整文件工具端口

#### 6.3.1 端口与错误模型

- 文件：`crates/xy-reader-platform/src/files.rs`（若接近 400 行拆 `files/{mod.rs,dialogs.rs,io.rs,error.rs}`，每个 ≤400；不得新增 `utils.rs/helpers.rs`）。
- 保留现有 `pick_text_file`/`read_text_limited`/`decode_text`/`MAX_TEXT_FILE_BYTES` 作为 WIN-007 兼容包装（内部转调新实现），避免回归。
- 新增结构化类型/函数（命名按 `XY-ENG-001`，平台层暴露给组合根/Binder）：

```rust
pub struct FileDialogFilter { pub name: String, pub extensions: Vec<String> }
pub struct FileDialogOptions {
    pub title: String,
    pub filters: Vec<FileDialogFilter>,
    pub start_dir: Option<std::path::PathBuf>,
}

pub enum FileToolError {
    Unavailable(String),      // 无对话框/命令/平台不支持
    Cancelled,                // 仅内部使用，对外可归一为 Ok(None)
    NotFound,
    PermissionDenied,
    NotAFile,
    TooLarge { limit: u64 },
    InvalidEncoding,
    Io(String),               // 仅诊断细节；UI 侧用安全中文映射
    Unsupported(String),
}
```

- 函数：
  - `pick_files(&FileDialogOptions) -> Result<Option<Vec<PathBuf>>, FileToolError>`（取消返回 `Ok(None)`；单选也可使用并校验 len）；
  - `pick_save_path(&FileDialogOptions) -> Result<Option<PathBuf>, FileToolError>`（默认扩展名建议 `filters[0].extensions[0]`，用户可改；不自动覆盖已有文件需系统对话框确认）；
  - `pick_directory(&FileDialogOptions) -> Result<Option<PathBuf>, FileToolError>`；
  - `read_binary_limited(path: &Path, max_bytes: u64) -> Result<Vec<u8>, FileToolError>`（拒绝目录/符号链接目录；metadata 检查 + 流式读取至 `max_bytes+1`，超限立即返回 `TooLarge`，不先整文件读入）；
  - `write_atomic(path: &Path, bytes: &[u8]) -> Result<(), FileToolError>`（父目录必须存在，不自动创建；写同目录唯一临时文件 `.xingyue-<sha256-prefix>-<pid>-<counter>.tmp` → `write_all` → `sync_all` → 原子替换目标；失败清理 tmp、保留旧目标；Unix `rename`；Windows 使用已有 `windows-sys` 的 `MoveFileExW`/`ReplaceFileW` 优先，若启用其 feature 会改变依赖/锁则改为“备份旧文件+rename+失败回滚”的安全降级并记录边界；禁止直接截断写目标）；
  - `write_text_atomic` 可复用 `write_atomic` 编码 UTF-8（按需）。
- 错误映射：`FileToolError::user_message()` 输出安全中文（如“无法打开文件选择器”“所选文件超过 10 MB 上限”“无法写入目标文件，请检查权限或磁盘空间”），不拼接本机绝对路径；诊断 eprintln 只含类别/脱敏路径。

#### 6.3.2 平台适配

| 平台 | 对话框实现 | 读取/写入 | 降级与边界 |
|---|---|---|---|
| Windows | PowerShell `-NoProfile -STA -Command`：`OpenFileDialog`（`Multiselect = $true`）、`SaveFileDialog`、`FolderBrowserDialog`；输出 UTF-8；取消与失败用不同退出码/固定标记，避免把空输出当成功；不拼接用户输入到脚本 | `std::fs` 流式读；`write_atomic` 用 Windows 原子替换能力或已核实的降级方案 | PowerShell/对话框不可用 → `Unavailable` + 保留粘贴路径；路径含空格/中文/UNC 需真机测试 |
| macOS | `osascript`：`choose file`/`choose file name`/`choose folder`；取消识别 `User canceled`/`-128` | 同上 | 命令缺失/超时 → `Unavailable` |
| Linux | `zenity --file-selection`（支持 `--multiple`/`--save`/`--directory`）；无 zenity 时尝试 `kdialog`；均无 → `Unavailable` | 同上 | 选择器依赖桌面环境；Wayland 下用 portal 兼容行为，测试留边界 |
| Android | 契约：`FileDialogPort`/SAF 适配器，新壳（`apps/reader-android`，归 `XY-PLAN-010`）通过 JNI 注入：`ACTION_OPEN_DOCUMENT`（多选/单文件）、`ACTION_CREATE_DOCUMENT`、`ACTION_OPEN_DOCUMENT_TREE`，`takePersistableUriPermission`；平台层只认 URI/句柄与流式读写 | `ContentResolver` 流式读 ≤limit；写入通过新文档 URI 或覆盖确认后写；无真正原子 rename 时采用“写临时文件失败清理/提示”或应用私有缓存后复制并校验大小” | 当前桌面构建返回 `Unsupported("Android 文件选择器（SAF）尚未接入…")`；不在本方案创建 Android 壳，不声称已支持 |

- `cfg(target_os)` 严格只在 `xy-reader-platform`；组合根 `apps/reader-desktop/src/composition` 仅 re-export/注入。
- 对话框命令统一封装：参数数组传参、无 shell 拼接；子进程输出 UTF-8（Windows 设置 `[Console]::OutputEncoding`）；对话框在后台任务执行，结果回到 UI 线程；超时策略：对话框等待用户无短超时（避免用户思考时被杀），但应用关窗/取消作用域终止后台等待按平台能力处理，结果代次丢弃。

#### 6.3.3 接入点

1. **WIN-007 书源导入**（必须）：使用 `pick_files`（单选/多选均可，首版单个文件保留清晰错误归属；若多选则顺序读取并按现有导入摘要逐条校验）与后台读取；替换现有 `pick_text_file` 直接调用。
2. **本地 TXT 导入**（建议，需核实现有 `ImportPage`/`bindings/import_book.rs`）：新增“选择文件”按钮，选择后回填路径输入框（仍保留手动输入路径，兼容既有流程）；后台读取大小/权限检查在 `ImportLocalTxtBook` 前完成或按现有逻辑处理。
3. **备份/诊断导出另存**（可选，待确认）：现有导出目录/默认路径行为不变；若接入 `pick_save_path`，仅在维护页现有按钮流程增加“另存为”确认或保存对话框，不新增页面/不改原型结构；错误/取消行为明确。
4. **字体导入**（可复用）：`fonts/picker.rs` 与 `files` 保持各自格式过滤；如统一底层对话框 helper，需回归字体导入测试。

#### 6.3.4 拖拽补充（与 6.1.3 同一 Spike）

- 若 S-DnD-07 通过，`DropArea` 得到的文件路径列表在 Binder 后台任务校验：仅本地文件、按扩展名/大小限制、逐个读取/提示；不跨平台伪造。
- Android 拖拽不作为本方案要求（新壳另定）。

#### 6.3.5 测试与验收

- `xy-reader-platform` 单测（不弹真实对话框）：`FileDialogOptions` 构造/过滤；`read_binary_limited` 边界（空文件、恰好 max、max+1、目录、缺失、权限）；`write_atomic`（新文件、覆盖旧文件、写失败保留旧文件、临时文件清理、父目录缺失）；`decode_text` UTF-8/BOM/UTF-16/非法编码回归；对话框命令生成函数用测试断言参数不拼接 shell（可将命令构建拆成可测纯函数）。
- 门禁：`engine_gate` 检查 platform 无新依赖/文件 ≤400；`Cargo.lock` 不变。
- Windows 真机：书源导入选择单/多文件、取消、无权限路径；本地 TXT 选择文件导入；若接备份另存验证取消/覆盖提示；跨平台命令不手测需在证据标未验证并保留 CI/平台待验。

### 6.4 CHAIN-04 剩余网络能力

#### 6.4.1 Wave 4：代理设置 UI 与共享全局代理

**模型与持久化**
- `crates/xy-reader-model/src/settings/network_settings.rs`（新 ≤400）：
  - `pub const NETWORK_SETTINGS_VERSION: u32 = 1;`
  - `pub enum ProxyMode { System, Direct, Manual }`（`#[serde(rename_all = "snake_case")]`，默认 `System`）；
  - `pub struct NetworkSettings { version: u32, proxy_mode: ProxyMode, manual_proxy_url: Option<String> }`；
  - `validated()`：version 必须 1；Manual 时 URL 必须解析成功、scheme 仅 `http`/`https`、有 host + port（默认端口可补全但保存规范化 `scheme://host:port`）、不允许 userinfo/password、长度 ≤2048、无路径/查询/片段（或明确拒绝）；System/Direct 允许 URL 为空但保留清理；非法返回 `InvalidInput` 中文原因。
  - `from_json`/`to_json` 风格与 `AppearanceSettings` 一致；缺失字段默认；版本不符/非法类型拒绝。
- `SettingsRepository` 增 `load_network_settings`/`save_network_settings`（实现于 `DefaultSettingsRepository`，键 `"network.settings"`，复用 `ReaderSettingsStore`/`app_settings`，`updated_at` 由 clock 写入）；损坏设置返回明确错误供 UI 展示，不静默覆盖。
- App 用例：`LoadNetworkSettings`/`SaveNetworkSettings`（`xy-reader-app/src/settings/usecases/`），校验后存入；Feature/快照投影 `NetworkSettingsView { mode, proxy_url, message, error, dirty/busy? }`。

**网络层 ProxyHandle**
- `crates/xy-reader-net/src/proxy.rs`（新 ≤400）或 `request.rs` 内小型模块：
  ```rust
  pub enum ProxyPolicy { System, Direct, Manual(String) }
  #[derive(Clone, Default)]
  pub struct ProxyHandle(Arc<std::sync::RwLock<ProxyPolicy>>);
  impl ProxyHandle {
      pub fn new(policy: ProxyPolicy) -> Self;
      pub fn snapshot(&self) -> ProxyPolicy;
      pub fn set(&self, policy: ProxyPolicy);
      pub fn generation(&self) -> u64;
  }
  ```
- `NetClient`：
  - `NetClient::new_with_cookies` 默认绑定 `ProxyPolicy::System`（保持现有行为）；
  - 新增 `NetClient::new_with_proxy_policy(config, cookies, handle)` 或在 composition 构造时注入共享 `ProxyHandle`；所有生产 fetcher（native source、dictionary、feed/article、cover、import、fonts 下载）共用同一个 `ProxyHandle`（在 `bootstrap` 创建并传给这些构造；`cover_http` 与 `source_import` 不各自新建独立策略）。
  - `client_for` 解析生效策略：
    1. 请求 `options.proxy`（URL options）若为合法 http/https → 用该代理（优先于全局）；
    2. URL options 为 socks/非法 → 记录 Unsupported issue，**回退到 ProxyHandle 的当前策略**（不静默直连绕过用户代理）；
    3. 否则按 `ProxyHandle` snapshot：System → 不调用 `.proxy`/`.no_proxy`（沿用 reqwest 系统/环境代理）、Direct → `.no_proxy()`、Manual(url) → `.no_proxy().proxy(Proxy::all(url)…)`。
  - 客户端缓存按 `(policy, proxy_url, generation)` 管理，`ProxyHandle::set` 后 generation 变化/清空 proxied 缓存，下一请求使用新 Client；限制缓存条目上限（如 8）防止 URL options 多代理泄漏。
  - `NetError::Proxy` 中文映射保留；诊断记录模式名（system/direct/manual，仅 host:port 脱敏或只记 manual）不记录完整 URL 凭据。

**维护页 UI 与 Binder**
- 新 `apps/reader-desktop/ui/components/NetworkSettingsCard.slint`（≤400，纯展示，`Theme` token）：
  - 标题“网络代理” + 说明“默认跟随系统代理；可改为直连或手动 http(s) 代理。”
  - 模式三选分段按钮（跟随系统 / 直连 / 手动代理），沿用 `PaperButton` 选中态；选中手动显示 URL 输入框（占位 `http://127.0.0.1:7890`）；提示“仅支持无账号密码的 http:// 或 https:// 代理地址”；
  - 保存按钮 + 当前生效摘要（“当前：跟随系统 / 直连 / 手动代理 host:port”）+ 成功/错误提示；保存中禁用避免重复（设置保存很快可同步，但遵守不阻塞策略）；不显示/回显密码。
  - 嵌入 `MaintenancePage.slint` 一个子项（放在应用外观区块之后/缓存之前，具体按原型卡片顺序；不新增 Route）；若 `MaintenancePage` 门禁行数增长受限，同时把现有应用外观块抽成独立组件保持净行数不增。
- `bindings/network_settings.rs`（新 ≤400）：注册保存/刷新回调；读取 `Host` 用例快照 → 投影到 `MaintenanceUi`/`NetworkSettingsCard`；保存成功调用共享 `ProxyHandle::set` 并刷新快照/提示；错误安全中文；打开维护页时加载当前设置，值损坏显示错误而非覆盖。
- `app_state.rs`/`composition/bootstrap.rs`：共享 `ProxyHandle` 创建并传入 `ReaderSliceHost`/各 fetcher，保存设置后无需重建 Host；测试可用可控 `ProxyHandle` 注入。

**测试/验收**
- `xy-reader-model`：NetworkSettings 默认/JSON 往返/非法 scheme/缺端口/带 userinfo 拒绝/路径拒绝/未知版本拒绝；
- Store：`"network.settings"` 保存读取/损坏拒读/与 `appearance.settings`、`reading.goal` 互不覆盖；schema v11、无迁移；
- `xy-reader-net` 回环：
  - 用 `std::net::TcpListener` 起最小本地 HTTP 代理（读取 `CONNECT`/绝对 URI 并回固定响应或转发到本地目标）验证：Manual 请求经代理收到请求；Direct 不走代理直连回环目标；System 在测试环境设置/不设置环境代理时行为符合预期（测试隔离环境变量，避免污染）；
  - 请求级 http 代理优先于全局；请求级 socks/非法 URL 产生 Unsupported issue 且仍走全局代理（不直连）；
  - `ProxyHandle::set` 新请求立即切换、Client 缓存清理、缓存上限；
  - 错误分类 proxy/timeout/dns 仍正确；诊断/错误文本不含代理凭据（测试用带 userinfo URL 验证被拒绝且不出现在错误）。
- 桌面验证：维护页模式切换/保存/重启保留/非法 URL 中文错误；`cargo check --offline --tests`；真机切换代理（可用本地/真实 http 代理）后书源搜索/订阅/封面请求路径符合预期；断网/代理不可达时最近网络失败摘要显示安全原因。

#### 6.4.2 Wave 5C：socks 代理（依赖审批门槛）

- **现状**：`RequestOptions.proxy` 对 `socks5/socks5h/socks4` 标 Unsupported 并继续直连；reqwest 未启用 `socks` feature，`Cargo.lock` 无 `tokio-socks`；设置模型现阶段拒绝非 http/https。
- **Step 0 决策**：先由用户确认是否允许修改 `Cargo.lock`；未批准则：
  - 保持 `ProxyMode` 仅 system/direct/manual(http/https)，设置页与 URL options 对 socks 给出明确中文/结构化 Unsupported；
  - 诊断摘要标注“socks 不支持（无依赖）”；不阻塞 Wave 4 收口。
- **获批后实施（独立提交/ADR 记录）**：
  1. `crates/xy-reader-net/Cargo.toml` reqwest 启用 `socks` feature；确认 `Cargo.lock` 仅新增必要传递包（`tokio-socks` 等），单独提交并写变更说明；
  2. `xy-reader-net::proxy` URL 校验允许 `socks5://` / `socks5h://`（`socks4` 按 reqwest 支持情况明确，不支持则不收）；`ProxyPolicy::Manual`/设置模型接受 socks URL（同样禁止 userinfo；socks 用户名密码/认证后置）；
  3. 测试：本地回环 mock SOCKS5（std TcpListener 接受方法协商/请求并连接本地 HTTP 服务）验证经 socks5 转发；设置保存/诊断脱敏/错误分类 Proxy；Windows 真机接本机 socks 客户端验证一次；
  4. 更新 `XY-ARCH-009`、`XY-COMPAT-001`、`XY-PLAN-023` 状态。

#### 6.4.3 Wave 5B：zstd 响应解压（依赖审批门槛）

- **现状**：`NetClient` builder 开启 gzip/brotli/deflate；未启用 `zstd` feature；无 zstd 依赖；`max_bytes` 已有读取上限（实现需确认对解压后流式字节同样生效）。
- **Step 0 语料/行为核查**：统计真实源样本（200/4458 语料或可取得的响应头样本）中 `Content-Encoding: zstd` 出现次数与站点；若为 0/极低且无用户实测失败，推荐**不在 1.0 冻结期引入依赖**，但在 `client.rs` 对响应头含 `zstd` 且未支持时返回明确 `NetError::Unsupported("zstd 响应压缩暂不支持")`/中文提示，不把压缩字节当正文。
- **获批后实施**：
  1. reqwest 开启 `zstd` feature；单独提交 `Cargo.toml`+`Cargo.lock` 并记录新增依赖/许可证/体积；
  2. 确认/测试解压后 `max_bytes` 截断（流式读取计数，不只信 `Content-Length`）；zstd 解压炸弹不突破上限；
  3. 测试：预生成小 zstd 压缩响应的本地回环 fixture（不新增测试依赖；若需生成工具则测试用固定字节），验证 `Content-Encoding: zstd` 正常返回文本、超限报错、无 zstd 时显式 Unsupported；
  4. 回归 gzip/brotli/deflate 与 `feed/article`/`source` 链路；更新证据与能力矩阵。

#### 6.4.4 Wave 5A：multipart 载荷（先证据与契约门槛）

- **现状与范围核查**：`XY-COMPAT-001` 的 URL options/`JsURL` 只定义字符串/JSON `body`；JS API 清单未定义浏览器 `FormData`；`NetRequest` 无 multipart 类型。先扫描语料/真实源脚本与 `api-list.json` 确认是否存在真实 multipart 需求（`multipart/form-data`、`FormData`、手动 boundary 字符串等）。
- **Step 0 结论分支**：
  - 若现有源均用字符串 body/手动 boundary 字符串 POST：保持现状（`body` 已可原样传字符串且自定义 `Content-Type` header 可用），文档明确“未提供 FormData 构造器，不把它列为缺口”，不新增依赖/代码；
  - 若确需结构化 multipart：按下述无新增依赖方案实施，并同步 `XY-COMPAT-001`/`api-list.json`。
- **无新增依赖实现（如需要）**：
  - `xy-reader-net`：新增 `MultipartPart { name, value: MultipartValue::Text(String) | File { filename, content_type, bytes } }`、`MultipartForm { parts }`、`NetRequest.multipart: Option<MultipartForm>`；序列化用自定义随机 boundary（`std::time`+原子计数+地址熵或用已有 `sha2` 派生，保证不在 part 内容中出现）拼接 `--boundary\r\nContent-Disposition: form-data; name="..."` 等；字段名/filename 校验禁止 CR/LF/引号注入；`Content-Type: multipart/form-data; boundary=...` 自动设置（若调用方已设冲突 header 记 issue/覆盖）；限制 part 数 ≤64、单 part/总字节 ≤ `max_bytes`（超限 `InvalidInput`/`NetError`）。
  - JS 桥（仅当契约确认需要）：在 `xy-reader-js` prelude 提供最小 `FormData` 类与 host dispatch 识别（append 文本/键值；文件二进制从 JS 传入受既有字符串/bytes 字节限制），透传为 `NetRequest.multipart`；不扩大 JS 沙箱内存/超时上限；同步 `api-list.json` 支持状态。
  - 测试：本地回环读取请求头 boundary/原始报文 parser（测试内手写解析，不加依赖）断言字段/文件名/二进制/CRLF 注入拒绝/超限；不破坏 JSON body/URL options `body` 路径；更新证据。

#### 6.4.5 Wave 5D：WebView/JS 挑战（ADR + Spike + 平台实现门槛）

- **硬门槛**：`XY-ARCH-009` 当前明确“1.0 只提供接口与降级占位、不引入 WebView、不引入 WebView2 作为 UI 基础”；任何实现必须先经用户确认扩大范围并新增 ADR（建议 `XY-ADR-0017`）与 Spike 报告，不能直接在本批次加依赖。
- **Step 0 保持现状（未获批）**：
  - `xy-reader-platform::browser::UnsupportedBrowserSolver` 保持默认；`NetClient` 挑战分类保留（`challenge.rs` 已识别挑战），`webView:true` 继续记录 Unsupported；
  - UI/诊断对挑战失败提供中文可理解提示与“该源需要浏览器验证，当前版本不支持自动验证，请稍后重试或切换书源”；不等待/不伪造页面。
- **Spike S-WV-01（Windows 先行，获批范围后）**：
  1. 候选方案对比：`WebView2` 运行时（系统自带/需检测缺失）通过 `wry` 或 `webview2-com` 绑定；评估依赖体积、许可证、构建链（MSVC/CMake?）、与 Slint/winit 事件循环/线程关系、离屏或可见窗口方案、Cookie 导出和取消能力；
  2. 安全审查：仅 `http(s)` URL、仅目标域 Cookie 回注、不执行源任意 JS 注入、不落盘 Cookie、不记录正文/Cookie、进程/窗口退出时释放、禁止 `file://`/本地文件；
  3. 可行性判定：能够启动 WebView2、等待挑战完成（DOM ready/cookie/title 轮询或用户关闭）、导出 cookies/最终 URL/HTML（仅显式 webView 规则需要）、取消后及时关闭窗口；
  4. 产出 `docs/plan/spike-reports/S-WV-01.md` 与依赖/ADR 变更清单；未通过则不进入实现，保持 Unsupported。
- **获批实现设计（Spike 通过后）**：
  - 接口层：将 `BrowserSolver` 端口放 `xy-reader-model`（或由 `xy-reader-app` 定义端口，避免 `xy-reader-net` 依赖 `xy-reader-platform`）；`BrowserSolveRequest { url, wait_ms, timeout_ms? }`、`BrowserSolveResponse { final_url, body, cookies }`、`BrowserError::{Unsupported, Cancelled, Timeout, Failed}`；
  - `xy-reader-platform::browser::windows`（`#[cfg(target_os="windows")]`，新文件 ≤400）：实现 `BrowserSolver`，专用 STA/消息循环线程（或 Spike 验证的 wry 事件循环方式），同一时刻最多 1 个求解会话（串行队列），单次总超时建议 30s、取消令牌轮询关闭窗口；只在显式源 `webView:true` 或网络请求收到挑战分类时调用；
  - Host/网络接线：`NetClient` 遇到需要浏览器求解时（经注入的 solver 回调/端口）调用一次求解，把返回 cookies 合并到该源内存 `CookieStore`（按目标域），用相同 URL/Headers 重放一次请求；最多求解 1 次/请求，防循环；求解失败返回结构化 `Challenge`/`BrowserUnavailable` 错误并写最近网络失败诊断（不含 Cookie/URL 敏感部分）；普通请求不触发 WebView；
  - 设置/UX：不新增必填配置；首次触发可选一次性提示/状态“正在通过浏览器验证…”（按现有状态条/弹窗规范，异步不阻塞 UI；不强制新增 Route）；失败中文提示安全；
  - 测试：端口 mock solver 测试“挑战→求解→Cookie 合并→重放一次→成功/失败不伪造/取消超时”；Windows 真机用受控测试页面（本地或公开挑战样例）验证不崩、可取消、Cookie 仅内存、关闭即释放；不把真实站点登录凭据写入证据/日志；
  - 多平台：Android 新壳 WebView 归 `XY-PLAN-010` 后续；macOS/Linux 需各自平台依赖与 ADR 评估，不默认为 1.0 范围。

#### 6.4.6 诊断与维护页展示（NET-07）

- `MaintenanceFeature` 最近网络失败记录扩展字段：`proxy_mode`（System/Direct/Manual）、`category`（已含 connect_timeout/dns/tls/proxy/challenge 等）、`stage`/`source`（脱敏）、`elapsed_ms`；最多 8 条缓冲、快照最近 3 条口径保持；诊断报告 `[最近网络失败摘要]` 同步格式，不含代理 URL/凭据/Cookie。
- 代理设置保存/加载错误在维护页卡片内联展示（安全中文）；不把设置错误混入最近网络失败或覆盖现有缓存/诊断卡状态；卡片高度随错误/提示自适应，不挤压滚动（参考 `network-failures-text` 现有做法）。

## 7. 实施波次、文件边界与每步核查

### 7.1 波次总览

| 波次 | 内容 | 主要改动面 | 退出条件 |
|---|---|---|---|
| Wave 0（本次已完成） | 方案落库、索引/README/登记指针同步 | 文档 | 本文件、索引 v5.51、README、022/登记指针；仅文档提交 |
| Wave 1 | `WIN-007` 收尾 + S-DnD-07 Spike | `SourceImportDialog.slint`、`SourcePanels/SourcePage/SourceRoute` 薄接线、`bindings/source_import.rs`、`features/source` 任务封装、`source.rs` 回调、`async_tasks/RequestGenerations.import` | 文件/URL 后台化、忙态/代次、解析写入后台、弹窗/错误测试、`app.slint` 不增 |
| Wave 2 | `CHAIN-02` 收尾 | `bindings/cover_loader.rs`、`cover_surface.rs`、`shelf_covers.rs` 薄化、`ui/components/CoverArt.slint`、`ContentCards/DiscoverPanels/SubscriptionPanels/BookDetailPage/ExploreBooksPage`、`explore.rs`/`book_detail.rs`/`subscription*.rs`、`page_ui.slint` | 详情/发现/订阅封面显示+占位+清理失效+开关生效；截图/单测/真机清单 |
| Wave 3 | `CHAIN-03` 完整文件端口 | `xy-reader-platform::files`（可拆模块）、`bindings/import_book.rs`、`bindings/source_import.rs`、必要时维护页另存接线、测试、能力矩阵/文档 | pick_files/save/dir/binary/atomic 测试、本地 TXT 选择器、拖拽结论、Android 契约文档 |
| Wave 4 | `CHAIN-04` 代理设置 UI + 共享全局代理 | `xy-reader-model/settings/network_settings.rs`、`SettingsRepository`、settings usecases、`xy-reader-net/proxy.rs`+`client.rs`、desktop `composition/bootstrap`/`app_state`/`bindings/network_settings.rs`、`NetworkSettingsCard.slint`、`MaintenancePage`、诊断 | 模型/仓储/回环代理/切换生效/UI 测试；无新增依赖；`Cargo.lock` 无 diff |
| Wave 5A/5B/5C/5D（按决策） | multipart / zstd / socks / WebView 挑战 | 各自独立改动面 + 依赖/ADR/Spike | 每项先有语料/Spike/用户确认门；未获批以“明确不实施/Unsupported”收口，不阻塞 Wave 1–4 |

### 7.2 每波通用步骤（必须执行）

1. **开工核查**：`git status --short` 干净；核对 `main` 最新提交；核对目标文件行数（`wc -l`）与 `app.slint=759` 余量；确认 `Cargo.lock`/schema 状态。
2. **实现**：按 §6 落位；每处修复补中文注释说明边界/合并/错误映射；新增模块 ≤400 行；存量文件优先净减/不增长。
3. **静态与门禁**：
   - `cargo fmt --all --check`；桌面 `cd apps/reader-desktop && cargo fmt --check`
   - `python3 tools/ui_gate.py`（0 errors；`app.slint` ≤760；无硬编码颜色/字号；`bindings` 无 `let _ =`）
   - `python3 tools/engine_gate.py`（v1.6 0/0；无新 crate/依赖矩阵违规）
   - `git diff --check`；`git diff -- Cargo.lock` 为空；`ls migrations` 止于 `0011`；`app.slint` 行数核对。
4. **测试**：对应 crate 单测 + 回环/集成（`xy-reader-net`/`xy-reader-app`/`xy-reader-platform`/桌面 `cargo check --offline --tests`）；本机内存不足无法链接的桌面单测/全量测试在证据写明“仅编译校验/待大内存复验”，不写通过。
5. **证据落盘**：命令、退出码、断言/截图/日志写入 `docs/test/evidence/remaining-chains-20261229/`；更新 `XY-PLAN-023` 状态、`01_issue_register.md`/`03_gap_register.md` 对应条目、`XY-ARCH-009` 能力矩阵（如涉及）、`XY-IMPL-*`（若实施）。
6. **提交/推送**：按波次拆原子提交（`fix(import): ...`/`fix(cover): ...`/`feat(files): ...`/`feat(network): ...`/`docs(...)`）；不 force push；推送 `origin main` 与 `github main`。
7. **Windows 构建复验**：按 §8.2 逐项真机复验并截图/日志；记录构建 run/版本/SHA256（未执行不写通过）。

### 7.3 文件新增/修改边界（预估）

| 文件/区域 | 约束 | 备注 |
|---|---|---|
| `ui/app.slint` | ≤760，当前 759 一行余量；本方案不新增全局属性到此 | 需要跨组件属性优先放既有 `SearchUi`/`MaintenanceUi`/`ExploreUi`/`SubUi` 或新组件属性；改前先核对 `ui_gate` |
| `ui/components/SourcePanels.slint`（649） | 拆出 `SourceImportDialog.slint` 后净减/不增长 | 只保留 import 与调用点 |
| `ui/components/SourceImportDialog.slint`（新） | ≤400，纯展示 | busy/status/error/selected-file/回调 |
| `ui/components/CoverArt.slint`（新） | ≤400，纯展示 | 图片叠层 + 纸墨文字占位；`Theme` token |
| `ui/components/ContentCards.slint`（280） | 替换内联封面为 `CoverArt`，不超 400 | `ContentBookRow/GridCard` 增 image props |
| `ui/components/DiscoverPanels.slint`（672） | 不增长（优先净减） | 只传 cover 字段；若增长则先把重复块抽到新组件 |
| `ui/components/SubscriptionPanels.slint`（646） | 不增长（优先净减） | 行/网格/详情/舞台封面替换为 `CoverArt`；可拆子组件 |
| `ui/pages/BookDetailPage.slint`（243） | ≤400 | 加封面槽位，窄屏适配 |
| `ui/pages/MaintenancePage.slint`（548） | 不增长/净减 | 引入 `NetworkSettingsCard.slint`（新 ≤400）；若门禁限制则抽出现有区块抵行 |
| `bindings/source.rs`（710） | 不增长/净减 | 导入回调移至 `source_import.rs`，不堆逻辑 |
| `bindings/source_import.rs`（90） | ≤400 | 后台任务/代次/选择/读取/抓取/错误映射 |
| `bindings/cover_loader.rs`、`cover_surface.rs`、`shelf_covers.rs` | 新文件 ≤400；`shelf_covers` 薄化 | 共享 loader/刷新；`bindings/subscription.rs` 不增行（投影调用 helper） |
| `bindings/network_settings.rs`（新） | ≤400 | 只做维护页代理卡片投影/回调 |
| `crates/xy-reader-platform/src/files*` | 新文件 ≤400；`cfg(target_os)` 只在此 crate | 对话框/IO/错误分离；无新依赖 |
| `crates/xy-reader-net/src/{proxy.rs,client.rs,request.rs,...}` | 新文件 ≤400；现有文件不失控增长 | 共享 ProxyHandle/缓存；不动无关抓取逻辑 |
| `Cargo.lock` / `migrations` | 默认不变；Wave 5 变更需单独批准与提交 | 任何意外 diff 即停止回报 |

## 8. 测试、门禁与 Windows 真机验收

### 8.1 自动化与门禁矩阵

| 范围 | 测试/检查 | 通过标准 |
|---|---|---|
| WIN-007 | 输入判定/后台任务/代次单测或 Binder 测试；平台文件失败路径；桌面 `cargo check --tests`；真机四路径 | 文件/URL 不卡 UI；忙态/取消/错误安全；成功关闭、失败保留输入 |
| CHAIN-02 | cover loader/surface 单测；绑定投影测试；清理失效测试；截图；真机 | 三页真实封面显示；加载/失败占位；关闭开关不下载；清理后失效重载 |
| CHAIN-03 | platform files 单测（异常/边界/原子写/命令参数）；接入点回归；真机对话框 | 选择/保存/目录/受限读写/原子写通过；Android 明确 Unsupported/契约；拖拽结论明确 |
| CHAIN-04 Wave 4 | model/store/use case 单测；net 本地代理回环；桌面 `check --tests`；真机 | 设置持久化/校验/共享 ProxyHandle 生效；回环请求路径正确；无凭据泄露；无依赖变更 |
| CHAIN-04 Wave 5A | 语料/契约核对记录；若实施则本地回环 multipart 测试 | 先有证据与契约更新；不加依赖；测试通过或明确不实施 |
| CHAIN-04 Wave 5B/5C | 语料统计；若实施则依赖变更单独提交 + 回环 zstd/socks 测试 | 未获批保持显式 Unsupported；获批则 `Cargo.lock` 说明、测试/真机通过 |
| CHAIN-04 Wave 5D | ADR/Spike 报告；若实施则 mock solver 测试 + Windows 受控页面真机 | 未获批保持 Unsupported；获批后求解/重放/取消/安全均通过 |
| 全局 | `cargo fmt` 根/桌面、`ui_gate.py`、`engine_gate.py`、`git diff --check`、Cargo.lock、schema | 全部 exit 0 / 0 errors；schema v11；`app.slint` ≤760 |
| 文档 | 索引/README/登记/能力矩阵/证据同步 | 路径与版本一致，无失效链接 |

### 8.2 Windows 真机复验清单（新 exe，逐项截图/日志）

1. 书源导入：粘贴 JSON、选择 `.json`、输入本地路径、输入 `http(s)` 各一次成功；选择文件/URL 慢/失败时忙态正确、可关闭取消、不重复提交；错误中文安全；若拖拽未实现则 UI 明确注记且不误导。
2. 详情页：真实书源封面加载显示；加载中/失败/无封面显示纸墨文字占位；窄屏不挤压标题/简介/按钮；关闭显示封面后不下载。
3. 发现/分类书单：行卡/网格卡真实封面显示，切换分类后旧图不串位，失败占位；滚动/加载更多正常。
4. 订阅：源列表进入文章列表后行/网格封面显示；选中不同文章详情/舞台封面切换不串位；失败不阻塞打开正文；关闭封面开关占位。
5. 本地 TXT 导入：点击选择文件、取消、选中真实 TXT 成功加入书架；手输路径原流程回归。
6. 维护页代理：默认跟随系统；切换直连保存生效；手动填本地/真实 http 代理保存后重启仍保留；非法 URL/带账号密码 URL 被拒绝并中文提示；代理不可达时书源/订阅/封面失败但 UI 不崩、最近网络失败摘要安全；导出诊断不含代理 URL 凭据。
7. 缓存清理：清理 Image 缓存后当前页面封面消失、再次进入可重新下载；其他缓存/设置/书架/订阅数据不受影响。
8. 全流程冒烟：搜索→详情→发现→订阅→书源管理导入→设置与维护→阅读；无崩溃、无新增控制台、无空白界面。
9. 若 Wave 5 某项获批实施：按对应验收清单追加（zstd 站点/代理 socks/WebView 挑战受控页），未获批不测不宣称。

## 9. 风险、回退与待确认

### 9.1 风险与回退

| 风险 | 缓解 | 回退 |
|---|---|---|
| WIN-007 后台化引入竞态/旧结果覆盖 | `RequestGenerations.import` + 三态状态机 + 关闭清代次 + 测试快速连点 | 保持原粘贴 JSON 路径；文件/URL 异步失败只影响导入弹窗，不回退核心书源存储 |
| 封面控件改动页面多、可能与原型/窄屏冲突 | 共享 `CoverArt` 不改占位尺寸；宽/窄屏截图；逐页小提交 | 按页面回退投影/组件替换，保留书架已有能力；不删占位 |
| 封面内存缓存增长/清理不生效 | 128 条 LRU + 关闭即清 + 清 Image 同步清内存 | 回退为仅保留书架封面（其余显示原文字占位），不影响阅读数据 |
| 文件对话框平台差异（Windows PowerShell 编码/UNC/超时） | 参数数组、UTF-8 输出、取消/错误区分、真机测试、慢路径留证 | 回退到“粘贴路径/文本”路径；端口保留但 UI 可关闭选择按钮（不伪造） |
| 原子写 Windows 替换失败/断电 | 同目录临时文件+sync+替换/回滚；单测模拟失败保留旧文件 | 失败保留旧目标并中文报错，不覆盖丢失用户文件 |
| 全局代理切换影响全部客户端/漏传共享 handle | 只创建一个 `ProxyHandle` 注入所有生产 fetcher；测试覆盖切换；grep 检查构造点 | 恢复 `System` 默认策略即回到原行为；设置保存失败保留旧策略 |
| 代理凭据进入普通设置/日志 | 模型校验拒绝 userinfo；错误/诊断仅模式/host 或脱敏；测试断言 | 拒绝保存带凭据 URL；待平台安全存储方案再支持认证代理 |
| zstd/socks/WebView 引入依赖导致构建/体积/安全边界变化 | 独立 ADR/Spike/用户确认/单独依赖提交；未批维持 Unsupported 明确提示 | 每项均可单独不合并；不影响 Wave 1–4 已交付能力 |
| WebView 线程/卡死/安全风险 | 单会话串行、30s 超时、取消释放、只 http(s)、不执行第三方脚本注入、Cookie 内存 | 默认保持 `UnsupportedBrowserSolver`；出问题可移除平台模块回退占位 |
| 行数门禁（`app.slint=759`、存量文件 546/646/672 等） | 新组件拆文件；替换时净减；每步先 `ui_gate`/`engine_gate` | 不抬高基线；超限先拆旧内容再继续 |

### 9.2 待用户确认

1. **Wave 5 依赖范围**：是否允许为 zstd、socks、WebView 修改 `Cargo.lock`/引入依赖？建议先做 Wave 1–4（无新增依赖）；Wave 5 先看语料/Spike 报告再逐项批准。若全部维持不改依赖，则对应项以明确 Unsupported/文档边界收口。
2. **封面显示开关语义**：是否确认沿用现有 `appearance.show_covers` 统一控制书架/详情/发现/订阅所有图片封面（推荐，避免新增设置项）？若希望书架单独控制、其他页面常显，需要新增设置字段并同步 `XY-DESIGN-006`。
3. **拖拽实现**：S-DnD-07 Spike 证明 Slint 1.19.1 无法无依赖传外部文件路径时，是否接受“选择文件+粘贴路径，拖拽注记后续完善”作为 WIN-007/CHAIN-03 收口？（推荐接受，不为拖拽引入新窗口/依赖；如必须拖拽则需评估平台窗口集成依赖）。
4. **本地 TXT 导入接入范围**：Wave 3 是否同时给“本地 TXT 导入”加“选择文件”按钮（推荐）？备份/诊断导出是否增加“另存为”系统对话框（可选，按原型/体验决定）。
5. **代理认证**：在平台安全存储（P-01）未落地前，代理设置是否接受“只支持无账号密码的 http(s)（及获批后的 socks）代理，带认证代理后续安全存储再做”？（推荐，符合 `XY-ARCH-011 §8`；如必须支持认证需先做平台安全存储方案）。
6. **multipart 需求**：若语料核对没有真实 `FormData`/multipart 需求，是否同意不实现结构化 multipart，仅保留现有字符串 body + 自定义 header（并可手工构造 boundary 字符串）？

## 10. 文档同步与提交清单

| 文档/文件 | 变更 |
|---|---|
| `docs/plan/XY-PLAN-023_剩余链路缺口与平台能力修复方案_v1.0.md` | 新增本方案（本次） |
| `docs/plan/XY-PLAN-022_Windows真机问题与网页到前端链路缺口统一修复方案_v1.0.md` | §1.2/§6/§9 增加本方案指针：剩余收尾与后续独立项见 `XY-PLAN-023`；更新已执行状态口径 |
| `docs/test/evidence/windows-real-machine-20261228/01_issue_register.md` | 顶部增加本方案指针；`WIN-006/WIN-007` 剩余口径指向本方案，不改已完成状态 |
| `docs/test/evidence/ui-backend-audit-20261227/03_gap_register.md` | 顶部增加本方案指针与剩余项编号说明（不占原 GAP，不改已关闭项） |
| `00-项目文档总索引.md` | 版本 v5.50→v5.51；顶部新增本方案快照；文档地图增加 `XY-PLAN-023` 行；`XY-PLAN-022` 行状态同步为“已执行首轮·剩余见 023”；当前执行计划补指针 |
| `README.md` | 顶部/文档表增加 `XY-PLAN-023` 摘要行；更新 `XY-PLAN-022` 状态 |
| 后续实施时同步 | `XY-ARCH-005`（文件/代理/浏览器端口职责）、`XY-ARCH-009`（能力矩阵：文件选择/封面/代理/WebView 状态）、`XY-ARCH-011`（代理脱敏/安全边界）、`XY-DESIGN-006`（封面/导入/维护页网络卡片口径）、`XY-COMPAT-001`/`api-list.json`（若 multipart/WebView 进入实现）、`XY-SPEC-003`（端口签名）、`docs/plan/spike-reports/S-DnD-07.md`、`S-WV-01.md`、`docs/test/evidence/remaining-chains-20261229/`、`XY-IMPL-*` 实现记录 |

提交建议：`docs(plan): 制定 WIN-007/CHAIN-02/03/04 剩余修复方案`（仅本文件与索引/指针/README），推送 `git push origin main` 与 `git push github main`（禁止 force push）。

## 11. 自查记录（落库前）

| 检查项 | 执行方式 | 结果 |
|---|---|---|
| 方案基线 | `git status --short`；`git log -1 --oneline`；门禁命令 | 工作树干净，`main @ 4f240f4`；`ui_gate` 759 行 0/0；`engine_gate` v1.6 0/0；schema 止于 `0011`；`Cargo.lock` 无 `zstd`/`tokio-socks`/`mime_guess` |
| 范围覆盖 | 对照上一轮遗留清单与本文件 §1.2/§2.2 | WIN-007 收尾、CHAIN-02 收尾、CHAIN-03 完整文件工具、CHAIN-04 代理 UI/socks/zstd/multipart/WebView 全覆盖；CHAIN-05 明确排除 |
| 文档约束覆盖 | 核对 `XY-ARCH-005/007/008/009/010/011`、`XY-DESIGN-005/006`、`XY-COMPAT-001`、`XY-SPEC-001/002/003/006`、`XY-ENG-001/002`、`XY-PLAN-015/016/017/022` 与现行原型 | 均在 §3 有落点；§6 设计与 §7 文件边界/门禁一一对应 |
| 代码定位复核 | 读取 `source_import.rs`、`source.rs`、`SourcePanels.slint`、`shelf_covers.rs`、`book_detail.rs`、`explore.rs`、`subscription.rs`、`ContentCards/DiscoverPanels/SubscriptionPanels/BookDetailPage/MaintenancePage`、`files.rs`、`xy-reader-net/{request,client,error,challenge}.rs`、`browser/mod.rs`、`dispatch_state.rs` | 与 §2.3/§2.2 一致；未修改业务代码/UI/schema/依赖 |
| 关键约束检查 | `wc -l`；`grep` Cargo.lock；migrations 列目录 | 关键行数已记录（§2.1）；`app.slint` 余量 1 行已标明不新增；依赖门槛项已单列 Wave 5 且未声称已实现 |
| 文档引用存在性 | 脚本提取本文件 `docs/*` 路径并检查存在 | 共 8 个引用：6 个既有文档（`XY-COMPAT-001`、`XY-PLAN-015/016/017/022`、现行整合原型 HTML）均存在；2 个为实施阶段计划产出（`docs/plan/spike-reports/S-DnD-07.md`、`S-WV-01.md`），本方案已标明为后续产出路径，不声称已存在 |
| 表格/编号一致性 | 脚本检查 Markdown 表格列数，人工核对编号映射 | 表格列数问题 0；总账 `WIN-007-R1～R3`、`CHAIN-02-R1～R4`、`CHAIN-03-P1～P4`、`CHAIN-04-N1～N7` 在 §6/§8/§9 均有对应落点；CHAIN-05 明确排除 |
| 索引/README 同步 | 更新 `00-项目文档总索引.md` v5.51、文档地图/README 表行、`XY-PLAN-022`/登记指针 | 已同步（见提交 diff） |
| 提交前静态检查 | `git diff --check`；`git diff --stat` 确认仅文档改动 | 待提交前检查 |

## 12. 执行提示词（可直接转发/执行）

```text
基于 XY-PLAN-023（docs/plan/XY-PLAN-023_剩余链路缺口与平台能力修复方案_v1.0.md）推进星阅剩余链路缺口与平台能力修复。
基线：main @ 本方案落库提交；开工前确认 git status/git log 与工作树干净，核对当前目标文件行数。
硬约束：遵守 XY-ARCH-005/007/008/009/010/011、XY-DESIGN-005/006、现行整合原型、XY-COMPAT-001、XY-SPEC-001/002/003/006、XY-ENG-001/002 与 XY-PLAN-015/016/017/022；app.slint≤760（当前 759 一行余量）、新文件≤400 行；不改 Cargo.lock、不新增 crate/依赖（Wave 5B/5C/5D 需先经用户批准并单独立项）；schema v11 无 0012+；CHAIN-05 不做；真实失败不伪造成功，不改历史不 force push。
执行顺序：Wave 1 WIN-007 收尾（后台读取/抓取、解析写入后台、忙态/代次、S-DnD-07 拖拽 Spike）→ Wave 2 CHAIN-02 收尾（共享 cover_loader/cover_surface + 详情/发现/订阅封面控件与清理失效）→ Wave 3 CHAIN-03 完整文件端口（pick_files/pick_save_path/pick_directory/read_binary_limited/write_atomic + 本地 TXT 接入 + Android SAF 契约 + 拖拽结论）→ Wave 4 CHAIN-04 代理设置 UI + 共享 ProxyHandle 全局代理（system/direct/manual，无新依赖）→ Wave 5A/5B/5C/5D 逐项按语料/Spike/依赖审批决定是否实施或明确 Unsupported 收口。
每波：实现（补中文注释）→ 根/桌面 cargo fmt --check、cargo check --offline（含 --tests）、ui_gate.py、engine_gate.py、git diff --check、对应单测/回环集成 → 证据落盘 docs/test/evidence/remaining-chains-20261229/ → 更新登记/XY-ARCH-009/索引/README/XY-IMPL → 原子提交并推送 origin main 与 github main；未执行全量/Windows 构建/真机复验的项标“已实现·待真机复核”，不得写通过。每波开始前先向用户汇报范围/文件边界与待确认项（尤其代理认证、封面开关语义、拖拽与 Wave 5 依赖）。
```

## 13. 实施记录（2026-12-29，Wave 1–4 首轮）

> 证据：`docs/test/evidence/remaining-chains-20261229/verification.md`。所有项均为“已实现·待真机复核”，未执行 Windows 真机/ release 构建/全量 cargo test，不宣称关闭。

| 波次 | 状态 | 交付摘要 |
|---|---|---|
| Wave 1 WIN-007 | 已实现·待真机复核 | 导入任务后台读取（文件/路径/http(s) URL，共享 ProxyHandle 注入）+ 解析写入；独立 `source_import` 代次/忙态/取消；新增 `SourceImportDialog.slint`；本地 TXT 导入页接“选择文件”；拖拽按 `S-DnD-07` 结论本轮不实现，仅注记“拖拽文件暂未支持”。 |
| Wave 2 CHAIN-02 | 已实现·待真机复核 | 新增 `CoverArt.slint` 共享占位/图片控件，接入书架、发现/书单、详情主卡、订阅列表/网格/详情/舞台；`ExploreBookItem`/SearchUi/SubscriptionUi 与路由投影封面；`cover_surface.rs` 承接 Pending 调度/回填/刷新/内存失效，清理图片缓存同步失效，内存缓存上限 128 并保留磁盘缓存。 |
| Wave 3 CHAIN-03 | 已实现·待真机复核（Android SAF 仅契约） | `xy-reader-platform::files` 新端口（多选/单选/保存/目录/受限二进制/原子写）+ `files_dialogs.rs`（Windows PowerShell STA/macOS osascript/Linux zenity，Android 显式 Unsupported）；3 项 `files_tests` 通过；SAF 契约见 `XY-ARCH-012`。 |
| Wave 4 CHAIN-04 | 已实现·待真机复核 | 新增 `NetworkSettings/ProxyMode/normalize_http_proxy_url` 模型、持久化键 `network.settings`、应用层 Load/Save usecase 与 `NetworkSettingsFeature`、`xy-reader-net::ProxyHandle/ProxyPolicy` 共享全局代理（System/Direct/Manual，非法 Manual 清洗回退、凭据脱敏、代次切换）+ 维护页 `NetworkSettingsCard.slint` 与绑定；桌面壳所有生产 fetcher（封面/源/词典/订阅/字体下载/书源导入）注入同一 handle。4 项回环 `proxy_settings` 测试通过。 |
| Wave 5A | Step 0 完成（不实施） | 语料/API 清单无 FormData/multipart 命中，按方案分支不提供 FormData 构造器、不列为缺口。 |
| Wave 5B | 已实现·待真机复核 | reqwest 启用 `zstd`；响应自动解压后仍受 `max_bytes` 流式上限；固定 zstd 帧回环测试 2/2。`Cargo.lock` 新增 zstd/zstd-safe/zstd-sys/jobserver。 |
| Wave 5C | 已实现·待真机复核 | reqwest 启用 `socks`；模型/设置/请求级代理接受无凭据 socks5/socks5h，socks4 显式 Unsupported 并回退全局；mock SOCKS5 回环测试通过。 |
| Wave 5D | WebView2 sidecar 已实现·待真机复核 | 平台 `assist.rs`/`assist_control.rs`（组件管理、sidecar、共享开关、Windows loader 同装）+ 模型 `ChallengePageSolver` + 网络 `with_challenge_solver`（挑战求解一次→Cookie→重放一次，失败保留原挑战）；桌面组合根注入 Native/订阅/词典/封面；独立 crate `apps/browser-assist` 实现 WebView2 隐藏宿主/提取/清理（`XY-ADR-0017`/`XY-IMPL-065`/`XY-ARCH-013`）；Windows target check 通过。待做：Windows 真机复核（Release 构建/链接、真实挑战、内存/CPU/退出回收）、官方签名/哈希组件包。 |
| CHAIN-05 | 已实现并接入阅读页·部分限制待后续（`XY-IMPL-066`） | 按 `XY-PLAN-024` 完成正文图片引用提取/缓存信封/锚点排版注入/PNG 解码与资源指纹合成/桌面图片服务/阅读页异步接线、切章取消、失败中文提示与纸墨占位；`XY-ADR-0018` 记录复用已锁定 `png 0.18`、首期仅 PNG（JPEG/WebP 占位）、限额 1.5MiB/8192/16M 像素；`resourceRule`/`imageStyle` 首期仅诊断或读取基础宽高，过滤净化改文本时锚点仅 clamp；桌面 `image_assets` 单测受内存限制未运行，Windows 真机/真实站点待复核。 |

**未完成/待用户确认**：Windows 真机复验与 release 构建（含 Wave 5D 与 CHAIN-05 阅读页内嵌图片）；官方签名/哈希组件包；备份/诊断“另存为”入口是否接入（可选）；CHAIN-05 后续 JPEG/WebP 解码、`resourceRule`/`imageStyle` 完整执行与锚点精确重映射；桌面大内存测试补跑。


## 14. Wave 5 Step 0 核查记录（2026-12-29）

证据：`docs/test/evidence/remaining-chains-20261229/wave5_step0.md`。

| 项 | Step 0 结论 | 是否改代码/依赖 |
|---|---|---|
| 5A multipart | 可得语料/API 清单无 `FormData`/`multipart` 命中；`body` 字符串 + 自定义 `Content-Type` 已覆盖手动 boundary POST，不列为 1.0 缺口。 | 不改代码、不改 `api-list.json`、不新增依赖 |
| 5B zstd | 未获依赖批准前不引 zstd；`NetClient` 对 `Content-Encoding` 含 `zstd` 显式 `Unsupported("zstd 响应压缩暂不支持")`，不把压缩字节当正文。 | 新增 `content_encoding.rs` 守卫与 3 项测试（2 集成 + 1 单元）；不改 `Cargo.lock` |
| 5C socks | 保持 `UrlOptionIssue` 显式 Unsupported + 回退全局代理策略，不静默直连；设置仅 http/https。 | 不改依赖 |
| 5D WebView 挑战 | 维持 `UnsupportedBrowserSolver`/degraded 与 `webView:true` Unsupported；Challenge 用户文案改为“站点要求浏览器验证，当前版本不支持自动验证，请稍后重试或切换书源”。 | 仅文案/测试，不改依赖 |

**用户已批准（2026-12-29）**：5B `zstd` feature、5C `socks` feature、5D 按可选组件方案、CHAIN-05；5B/5C/5D 协议与自动回注已实现，5D Windows WebView2 sidecar 本体已实现（Windows target check 通过，真机待做）；CHAIN-05 已于后续提交实现并接入阅读页（`XY-IMPL-066`/`XY-ADR-0018`，首期仅 PNG，差异与真机验证见记录）。
