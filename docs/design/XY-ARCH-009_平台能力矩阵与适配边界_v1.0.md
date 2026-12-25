# XY-ARCH-009：平台能力矩阵与适配边界 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-ARCH-009 |
| 版本 | v1.0 |
| 日期 | 2026-12-24 |
| 状态 | 现行；平台能力声明、适配边界与降级依据 |
| 适用范围 | 新基线 `crates/xy-reader-*`、`apps/reader-slice` 及后续 `apps/<platform>`；旧 `apps/android`、旧 `xy-*` 仅作迁移来源 |
| 上位依据 | `XY-ARCH-003 v1.1`、`XY-ARCH-004 v1.0` §10.5、`XY-ARCH-005 v1.2`、`XY-ARCH-007 v1.2`、`XY-ARCH-008 v1.0` |
| 同步依据 | `XY-DESIGN-005 v1.0`（W1）、`XY-SPEC-003 v1.4`（UI 契约）、`XY-PLAN-006 v1.0`（切片） |

---

## 0. 目的与原则

`XY-ARCH-004 §10.5` 要求“每个平台维护一份能力矩阵”。本文把该要求落成唯一现行矩阵，回答三个问题：

1. 某个平台当前**真正支持什么、缺少什么**；
2. 缺失能力由哪一层提供**明确降级**；
3. 新平台、新切片如何更新矩阵并验收。

固定原则：

> **能力差异只能停留在 Platform 实现与 App Shell；Feature/Core 只依赖端口和语义能力，不写平台判断；未实现能力不得伪装为已支持。**

- **必须**：能力矩阵是平台能力现状与降级口径的唯一来源；
- **应当**：每个平台壳、每个依赖平台能力的切片同步更新本文；
- **禁止**：在 Feature/Core 中写 `cfg(target_os = ...)`、包名判断或静默降级；
- **禁止**：把旧 `apps/android` 的已有功能直接记为新基线已支持，除非新基线有实现与测试证据。

状态图例：

| 标记 | 含义 |
|---|---|
| ✅ | 新基线已有实现与测试/启动证据 |
| 🟡 | 骨架或部分能力已有；仍缺关键路径或跨平台验证 |
| ⬜ | 规划中；未实现，界面不得暴露死入口 |
| ❌ | 该平台明确不提供；必须有降级或错误提示 |
| — | 尚未立项的平台，不承诺 |

---

## 1. 当前平台能力矩阵

> 基线快照：2026-12-25。新基线五个 crate **171 项**测试通过（Core 32 / Data 16 / Platform 30 / Feature 10 / Host 83），根 workspace **309 项**通过；`apps/reader-slice` 在 Linux 开发主机构建通过、16 项单测通过；`XY-PLAN-008` P1～P4 全部落地（Platform `source_bridge` 生产注入 `QuickJsEvaluator`、`RealDictionaryExecutor`、`RealFeedFetch`；Host 双轨发现/三路正文/词典与订阅双轨及搜索失败提示已接入切片；本地回环端到端 + P3 Xvfb 1280×800/720×520 实测通过；真实外网/自签证书未验证，UI 主线程同步调用在线路径的异步化待补）。Windows 实机与 Android 新壳未立项/未验证；iOS/Web 未承诺。

| 能力域 | Linux 开发主机（`apps/reader-slice`） | Windows 桌面（W1） | Android 新基线壳 | macOS / iOS / Web | 归属层 | 说明与降级 |
|---|---|---|---|---|---|---|
| 分层核心与业务用例 | ✅ | ✅（Rust 可移植） | ✅（Rust 可移植） | — | Core / Data / Feature / Host | 平台无关；跨平台行为由测试与契约保证 |
| SQLite 持久化 | ✅ `rusqlite` bundled | ⬜ 随 W1 验证 | ⬜ 需平台驱动验证 | — | Platform 实现 Data Store | 无数据库即不可用；启动返回结构化 `Storage` 错误 |
| 文件内容缓存 | ✅ `FileBlobStore` | ⬜ 随 W1 验证 | ⬜ 需应用私有目录/SAF 策略 | — | Platform | 缓存失败不得删除用户数据；降级为仅数据库元数据/空缓存 |
| 本地 TXT 读取与分章 | ✅ `xy-local` / `LocalTxtParser` | ⬜ | ⬜ | — | Platform + Data | 无文件权限或路径不可读时返回明确错误 |
| 正文排版与分页 | ✅ `TextChapterLayout`（`xy-text`） | 🟡 W1 宽屏/窗口变化需验证 | ⬜ 移动端渲染与输入需另验 | — | Platform（平台岛） | 只共享排版模型与窄契约；失败时提供纯文本降级 |
| Slint 桌面窗口 | ✅ 开发壳（固定窗口） | ⬜ W1：自适应/双栏/快捷键 | — | — | App Shell | 不共享页面代码；窗口能力缺失时保持单栏 |
| 移动触控/软键盘/手势 | — | — | ⬜ | — | 平台 Shell | 桌面不模拟移动手势 |
| 文件选择/导入导出 | 🟡 本地路径输入与文件导入已有 | ⬜ 系统文件对话框待接 | ⬜ SAF/权限待接 | — | Platform + Host | 无选择器时允许“粘贴 JSON/路径”；不得在 Feature 直接拼路径 |
| 网络 HTTP/编码/重试 | 🟡 `xy-reader-platform::source_bridge` 经旧 `xy-net` `HttpClient::new()` 接入 HTTP；Host 已通过 `CompositeBookDiscovery`/`HostChapterSourceRouter` 双轨接入并完成 `127.0.0.1` 本地回环端到端（搜索→详情→加书架→更新目录→正文→换源失败保留旧源）与 1280×800/720×520 桌面实测（`XY-IMPL-029`）；P4 起 `RealDictionaryExecutor`/`RealFeedFetch` 与 Host `CompositeDictionaryExecutor`/`CompositeFeedFetch` 已接（本地回环词典与 RSS/Atom 测试，`XY-IMPL-030`）；**真实外网/自签证书未验证；UI 主线程仍同步调用在线路径（异步化待补）** | ⬜ | ⬜ | — | Platform 实现 Core 端口；Host 路由 | 真实外网失败/超时/取消映射为 `SourceFailure`（`Network`/`Timeout`/`Cancelled`）与 `ReadingError::SourceFailed`，UI 仅展示 `kind` 友好文案、不展示 snippet；无启用真实源/夹具书仍走夹具；离线功能保持可用 |
| 书源规则与 JS 引擎 | 🟡 Linux 开发环境已接规则与 JS：`LegacySourceDiscovery`/`LegacyChapterSource` 包装旧 `xy-source` 规则链，生产路径注入 `QuickJsEvaluator`（每任务隔离 Runtime、3s/64MB），支持 `@js:` 搜索 URL/字段/正文、脚本异常映射 `Script`、取消中断规则钩子内死循环；Host 已双轨接入（真实文本源走规则/JS，否则夹具），本地回环集成测试与桌面实测验证搜索/详情/正文 `@js:` 链路；P4 起真实词典规则（`{q}`/`{{key}}` URL 模板 + 旧 `xy-rule` 显示规则 + QuickJS `@js:`）经 `RealDictionaryExecutor` 接入，`fixture://dict` 仍走夹具（`XY-IMPL-030`）；**真实外网站点脚本/词典规则完整方言/HTTPS/跨平台 Runtime 未验证；UI 主线程仍同步调用（工作线程内执行 JS，但等待会阻塞 UI 事件循环）** | ⬜ | ⬜ | — | Platform 实现 `RuleEngine`/源端口；Host 路由 | JS 异常/超时/取消返回结构化失败且不泄漏 snippet/规则/请求；无真实源时夹具行为保持；词典显示规则仅支持旧规则子集，失败压成可读短句、不伪造释义 |
| 订阅抓取（RSS/Atom/媒体） | 🟡 `RealFeedFetch` 经旧 `xy-net` HTTP + `xy_net::parse_feed` 抓取解析 RSS 2.0/Atom 1.0/RDF，Host `CompositeFeedFetch` 对 `fixture://` 走夹具、其余走真实（失败不回落），本地回环测试覆盖刷新/相对链接/正文/500 与坏 XML 保留旧条目/已读进度（`XY-IMPL-030`）；**真实外网/HTTPS/自签证书与 Windows/Android 未验证；UI 主线程仍同步调用；`enclosure`/`media:*` 未映射（`cover_url`/`media_url=None`）** | ⬜ | ⬜ | — | Platform (`FeedFetchPort`) + Host 路由 | 真实抓取失败映射 `SourceFailed` 并保留旧条目/已读/进度，界面显示友好更新状态、不回落夹具；媒体扩展未映射前媒体条目仅展示文字说明，播放降级为占位/外部打开 |
| 媒体播放/TTS/朗读 | ⬜ | ⬜ | ⬜ | — | 平台岛 | 能力缺失时不显示播放按钮；保留内容模型与阅读进度 |
| 后台任务/通知/下载 | ⬜ | ⬜ | ⬜ | — | Platform / Shell | 无后台能力时前台执行并提示；关闭即停止，不承诺离线抓取 |
| 应用内安全存储（登录态 Token/凭据） | ⬜ | ⬜ | ⬜ | — | Platform | 未实现前不存敏感凭证；P2 登录态能力不得开放。**按源会话 CookieJar**（`enabledCookieJar`，新引擎内存 `CookieStore`，含挑战 clearance）1.0 仅存内存、不落盘、不入备份/诊断（`XY-ARCH-010 v1.1 §7`、`XY-ARCH-011 v1.1 §8`）；登录态凭证仍归 P-01 安全存储、1.0 不开放 |
| 系统分享/外部浏览器/剪贴板 | ⬜ | ⬜ | ⬜ | — | Platform / Shell | 缺失时隐藏入口或复制文本提示 |
| 深链/文件关联 | ⬜ | ⬜ | ⬜ | — | App Shell | 缺失时仅内部路由 |
| 系统主题检测 | 🟡 `DesktopSystemThemeSource` 非 Windows 返回 `Unknown`→浅色（映射/降级单测） | 🟡 已写注册表 `AppsUseLightTheme` 读取（`windows-sys`），本环境未在 Windows target 实编/实机验证 | ⬜ 未接，按 `Unknown`→浅色 | — | Platform 实现 `SystemThemeSource` | 跟随系统仅在系统明确 `Dark` 时深色，`Light/Unknown` 浅色；不监听系统主题事件，启动/打开维护页/恢复备份时刷新 |
| 本地日期/时区偏移 | 🟡 `DefaultLocalDateProvider`（`chrono::Local`）；测试用固定偏移实现 | 🟡 同一 `chrono::Local` 代码路径，本环境未在 Windows 实机验证时区切换/跨午夜 | ⬜ 未接 | — | Platform 实现 `LocalDateProvider` | 只提供 `local_date(at_ms)` 与 `current_offset_minutes()`；读取失败/时区未知时由 Host 标记校验与重建策略处理；不监听系统时区/午夜事件，启动/恢复备份/进入或刷新首页为检查点 |

### 1.1 平台结论

- **Linux 开发主机**：新基线主验收环境；只用于开发/测试，不等于已交付 Linux 桌面安装包。
- **Windows**：W1 目标平台；核心代码可移植，但窗口、文件对话框、SQLite/渲染、快捷键需按 `XY-DESIGN-005` 逐项验收。
- **Android**：旧 `apps/android` 仍在仓库中，但**不属于新基线能力证据**；新基线 Android 壳需求独立评估，不得把旧壳能力回填成 ✅。
- **macOS / iOS / Web**：未立项、不承诺；不创建无实现的目录和契约。

---

## 2. 适配边界与依赖规则

### 2.1 各层能做什么

| 层 | 可以做 | 不可以做 |
|---|---|---|
| Core | 定义能力语义、端口、UseCase、结构化错误 | 平台判断、SDK/FFI/UI/SQL/HTTP 类型 |
| Data | 能力相关的数据编排、缓存、降级结果归一化、能力查询缓存 | 直接调用平台 SDK；按 `target_os` 分支 |
| Platform | 实现 Core/Data 定义的能力端口；封装 SDK、权限、文件、数据库、网络、JS、媒体 | 写业务编排、持有 Feature 状态、决定页面跳转 |
| Feature | 消费端口、输出业务快照/错误、按结果决定可呈现的业务状态 | 判断平台、复制平台能力矩阵、绕过 Host |
| Host / App Shell | 组装平台实现、查询能力、把能力缺失映射到 UI 提示/隐藏入口 | 把平台对象泄漏进共享快照 |

### 2.2 依赖口径澄清

`XY-ARCH-004 §6.1` 的依赖表把 `platform → data` 标为严格档禁止，但 `XY-ARCH-003 §5.1`、`XY-ARCH-007 §2.3` 以及新基线实现要求：**Platform 需要引用 Data 定义的数据源/Store 端口并提供实现**（例如 `SqliteReaderStore` 实现 Data 的 `BookStore` 等 trait）。

统一执行口径如下：

- `xy-reader-platform → xy-reader-data` **允许**，但仅限实现 Data 定义的数据源端口与窄适配器；
- Platform **不得**调用或依赖 `Default*Repository`、业务 UseCase、Feature 状态或跨域写表；
- 依赖方向不得形成 `data → platform` 反向边；
- 上述口径在 `XY-ENG-002` 门禁中按“crate 边允许 + 代码级禁用 Repository 实现”检查。该说明不改变 `XY-ARCH-004` 的分档决策，作为其表格的口径补充。

### 2.3 能力语义契约（规划）

需要跨层判断能力时，使用**语义能力枚举/查询**，而不是平台名或 `cfg`：

```rust
// 规划契约：当前未强制代码使用；需要跨层能力判断的切片再落地到 Host/SPEC-003。
pub enum PlatformCapability {
    Network,
    RuleEngine,
    FilePicker,
    BackgroundTask,
    MediaPlayback,
    TextToSpeech,
    SecureStorage,
}

pub enum CapabilitySupport {
    Supported,
    Degraded { reason: String },
    Unsupported,
}
```

- 能力查询归 Host/App Shell；Feature 只消费查询结果或端口返回的结构化错误；
- 平台内部可用 `cfg` 选择实现，但不得把 `cfg` 结果写入共享业务类型；
- 尚未实现的能力默认 `Unsupported`，不得默认 `Supported`。

### 2.4 已落地：系统主题端口（VS-19）

- Core 端口 `SystemThemeSource::current_theme() -> SystemTheme { Light, Dark, Unknown }` 与纯函数 `resolve_dark_mode(ThemeMode, SystemTheme) -> bool`：仅 `ThemeMode::System` 且 `SystemTheme::Dark` 判为深色；`Light/Unknown` 一律浅色。
- Platform 实现 `DesktopSystemThemeSource`：Windows 读取 `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme`（`0 => Dark`、非 0 `=> Light`），读取失败/非 Windows 返回 `Unknown`；Android 暂未接，按 `Unknown` 浅色。
- Feature `AppearanceFeature` 持有 `system_theme` 与 `effective_dark`，仅在启动、打开维护页、恢复备份后 `refresh_system_theme()`；Core/Feature/Host 不写 `cfg(target_os)`，不直接读注册表；UI 只接收 `theme-dark: bool` 并映射 `Theme` token。
- 不监听系统主题变化事件；跨端能力未达 ✅ 前，对应平台在能力矩阵中保持 🟡/⬜，不得宣称全平台实时跟随。

### 2.5 已落地：本地日期端口（VS-20）

- Core 端口 `LocalDateProvider { local_date(at_ms) -> "YYYY-MM-DD"; current_offset_minutes() -> i32 }`；Platform `DefaultLocalDateProvider` 用 `chrono::Local` 实现；测试注入 `FixedOffsetLocalDateProvider { offset_minutes }` 纯算术归日。
- `SqliteReaderStore` 构造持有 `Arc<dyn LocalDateProvider>`，`insert_session`、两套日汇总重建与 `backup_store::restore_snapshot` 共用该 provider；`LoadReadingHome` 与 Host 也注入同一 provider/clock，避免统计重建与读模型归日不一致。
- 不监听系统时区/午夜事件；Host 的 `ensure_local_date_summaries()` 在启动、备份恢复、打开/刷新首页时比较当前偏移与 `app_settings["stats.local_date_offset_min"]`，缺失/损坏/越界/不一致则全量重算，失败保留旧标记重试；跨午夜按会话 `start_at` 本地日期归属。
- Core/Feature/UI 不直接调用系统时区 API；Windows/Android 真实时区切换与跨午夜待实机/真机验证前，平台矩阵保持 🟡/⬜，不得宣称全平台全时区已验收。

---

## 3. 降级与错误规则

1. **先判断，再暴露入口**：未实现能力对应页面/按钮默认隐藏或禁用，并给出可理解原因；不得点入后崩溃或空白。
2. **明确失败优于静默空结果**：在线能力缺失时返回 `Unsupported` / `CapabilityUnavailable`，不得伪装成“没有搜索结果”。
3. **离线能力优先保留**：网络/JS 缺失不影响书架、阅读、书签、统计、本地设置、本地备份。
4. **部分可用要标注范围**：例如真实订阅抓取已接但媒体扩展/跨平台未验证时，只展示已解析的标题/链接/正文与真实刷新状态，不宣称媒体播放可用；夹具源与真实源结果不得混淆。
5. **降级可恢复**：网络恢复、权限授予或平台能力变更后，下一次操作重新查询能力，不永久缓存失败（词典/订阅刷新失败保留旧条目与已读进度，恢复后下次刷新即恢复）。

错误分类至少区分：

| 分类 | 例子 | UI 行为 |
|---|---|---|
| `Unsupported` | 平台无 TTS/后台任务 | 隐藏入口或说明“当前平台不支持” |
| `PermissionDenied` | 文件权限/通知权限被拒 | 引导授权，可重试 |
| `Unavailable` | 无网络、JS 引擎未接入 | 保留旧数据，提示重试/离线 |
| `PlatformFailure` | SDK/FFI/数据库失败 | 显示错误与诊断入口 |

---

## 4. 平台专项边界

### 4.1 Windows（W1）

- 窗口、尺寸记忆、断点、双栏、键鼠交互按 `XY-DESIGN-005 v1.0`；
- 系统文件选择器、路径编码、DPI 缩放、字体回退、SQLite 文件锁需单独验收；
- W1 验收至少覆盖：启动/关闭、库打开失败、窗口缩放跨断点、文件导入、阅读续读、备份恢复、最小窗口布局；
- 不引入 WebView2 作为 UI 基础。

### 4.2 Android（新基线壳）

- 新壳立项前先做平台决策 ADR；不得因旧 `apps/android` 存在而跳过；
- 必须明确：UI 技术栈、数据库驱动、JS 引擎、SAF/权限、后台限制、进程被杀后的恢复；
- 旧壳已有的书源/阅读能力只能作为功能参考，不能直接标为新基线 ✅；
- 移动端手势、软键盘、分页/翻页与桌面共用业务模型但不共用页面代码。

### 4.3 Linux 开发主机

- 用于测试和开发预览，不承诺发行版打包；
- 所有跨平台能力以“Rust 可移植”标记，不等于已在其他平台验证。

---

## 5. 更新与验收

每个新平台壳或涉及平台能力的切片必须：

1. 更新 §1 对应格子与证据（测试名、命令、构建/启动结果）；
2. 明确归属层与降级路径；
3. 若引入新能力，先检查 `XY-ARCH-004` 分档、`XY-ARCH-007` 目录和 `XY-SPEC-003` 契约；
4. 新增平台判断必须只出现在 Platform/Shell，并在评审中说明；
5. 运行相关单测/集成测试；未真机/未目标平台验证的只能标 🟡，不得写“已完成”。

评审检查单：

- [ ] 矩阵状态是否有测试/构建/启动证据；
- [ ] Feature/Core 是否出现平台名、`cfg(target_os)` 或 SDK 类型；
- [ ] 未实现能力是否有死入口；
- [ ] 降级是否保留用户数据与离线主路径；
- [ ] 平台差异是否由端口/能力查询封装，而非散落各页。

---

## 6. 非目标

- 不要求所有平台功能完全等价；
- 不承诺 iOS/Web 能力；
- 不把旧 `apps/android` 的现状当作新基线平台矩阵；
- 不在此文档定义具体平台 SDK 调用方式、安装包流程或测试脚本。

---

## 7. 变更记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-24 | v1.0 | 初版：基于 `XY-ARCH-004 §10.5` 建立新基线平台能力矩阵、归属层、降级规则、`platform → data` 口径澄清与验收清单
| 2026-12-25 | v1.0（补充） | VS-19 系统主题同步：§1 能力矩阵新增「系统主题检测」行（Linux 🟡/Windows 🟡 未实机/Android ⬜）；§2.4 登记 `SystemThemeSource`/`resolve_dark_mode`、`DesktopSystemThemeSource` 注册表读取与 `Unknown`→浅色降级、不监听系统事件 |
| 2026-12-25 | v1.0（补充） | VS-20 本地日期同步：§1 能力矩阵新增「本地日期/时区偏移」行（Linux 已用 `chrono::Local`/Windows 同路径未实机/Android 未接）；§2.5 登记 `LocalDateProvider`/`DefaultLocalDateProvider`/固定偏移测试实现、Store/Host 共用 provider 与偏移标记重算检查点、不监听时区/午夜事件边界 |
| 2026-12-25 | v1.0（补充） | 真实源接入准备 P1/P2 同步：基线快照更新为五 crate 163/根 workspace 301/切片 16；「网络 HTTP/编码/重试」改为 Linux 🟡（`source_bridge` 经 `xy-net` 仅 mock 验证、Host 未切换、Windows/Android 仍 ⬜）；「书源规则与 JS 引擎」改为 Linux 🟡（无 JS HTML/JSON 规则链已适配并测试，`@js:`/QuickJS 为 P2b、真实词典执行器为 P4）；真实外网/跨平台仍不标 ✅ |
| 2026-12-25 | v1.0（补充） | 真实源接入准备 P2b 同步：「书源规则与 JS 引擎」Linux 🟡 更新为生产适配器已注入 `QuickJsEvaluator`（3s/64MB、`@js:` 全阶段成功/异常→`Script`/短注入超时/取消），Host/App 仍未切换（P3）；五 crate 166/根 workspace 304/切片 16；真实外网、Windows/Android 仍不标 ✅ |
| 2026-12-25 | v1.0（补充） | 真实源接入准备 P3 同步：「网络 HTTP/编码/重试」「书源规则与 JS 引擎」Linux 保持 🟡，更新为 Host/UI 已双轨接入、本地回环端到端 + 1280×800/720×520 实测、UI 仅展示 `kind` 友好文案且不展示 snippet；明确真实外网/证书/Windows/Android 未验证、UI 主线程同步调用在线路径的异步化边界（`XY-IMPL-029 §8`）；五 crate 169/根 workspace 307/切片 16；跨平台仍未实机，不标 ✅ |
| 2026-12-25 | v1.0（补充） | 真实源接入准备 P4 同步：「网络」行补真实词典/订阅回环与 `XY-IMPL-030`；「书源规则与 JS 引擎」补真实词典规则接入与方言边界；「订阅抓取」改为 Linux 🟡（真实 RSS/Atom 本地回环、失败保旧不回落、媒体扩展未映射）；§3 降级口径同步；基线 171/309/16；真实外网/证书/Windows/Android 仍未验证，不标 ✅ |
| 2026-12-25 | v1.0（补充） | E1 文档闸门（张3）：§1「应用内安全存储」行改为登录态 Token/凭据，补按源会话 CookieJar（`enabledCookieJar`，新引擎内存 `CookieStore`）1.0 仅内存、不落盘、不入备份/诊断；登录态凭证仍归 P-01 |
