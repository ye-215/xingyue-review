# XY-ARCH-009：平台能力矩阵与适配边界 v1.5

| 项目 | 内容 |
|---|---|
| 编号 | XY-ARCH-009 |
| 版本 | v1.5（文件名沿用 v1.0 以保持既有链接稳定；2027-01-02 按 `XY-ADR-0026` 补充媒体播放内核联网边界；2026-12-29 增补文件端口/代理矩阵、缓存后台/数据目录/SAF 能力） |
| 日期 | 2026-12-29（增补文件端口/代理矩阵、缓存体系平台能力；2027-01-02 增补媒体播放边界） |
| 状态 | 现行；平台能力声明、适配边界与降级依据（M5-6 壳改名/`xy-doctor`/门禁 v1.6 后现状；`XY-PLAN-025 v1.1` 新增能力均未验证，保持 ⬜/🟡） |
| 适用范围 | 新基线 `crates/xy-reader-*`、`apps/reader-desktop` 及后续 `apps/<platform>`；旧 `apps/android`、旧 `xy-*` 仅作迁移来源 |
| 上位依据 | `XY-ARCH-003 v1.1`、`XY-ARCH-004 v1.0` §10.5、`XY-ARCH-005 v1.2`、`XY-ARCH-007 v2.0`、`XY-ARCH-008 v1.0` |
| 同步依据 | `XY-DESIGN-005 v1.0`（W1）、`XY-SPEC-003 v1.5`（UI 契约）、`XY-PLAN-006 v1.0`（切片）、`XY-PLAN-014 v1.0（补充 2）` §5 M5-4、`XY-IMPL-055` |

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

> 基线快照：2026-12-27（E6-M5-4，`XY-IMPL-055`，代码提交 `b8b163a`）。旧 `xy-text`/`xy-local`/`xy-render` 已迁入 `xy-reader-text`/`xy-reader-local`/`xy-reader-render`（旧目录删除，归档 tag `archive-e6-m5-4-text-local-render`@`4581b51`）；`xy-reader-store` 的 `compat-ports` 与 `src/compat/` 已删除，恢复纯存储定位；`xy-reader-platform` 正常依赖为 `xy-reader-model` + `xy-reader-text`，不再依赖旧 `xy-text`/`xy-local`/`xy-render`；`PageFrame`/`ReaderSurface` 与 `LocalBookStore` trait 已上移 `xy-reader-model`。生产壳层仍 Native-only，Legacy 仅 `xy-reader-app/test-support` 回退对照（M5-5 删除）；`xy-reader-app` 默认仍只依赖 `xy-reader-model`。根 workspace **484 passed**（106 test-result 目标，不含 `xy-reader-local`；`xy-reader-local` 独立 15 passed）；`apps/reader-slice` `cargo check --tests` 通过，8 GiB 主机基于 `a1c8a89` 补跑全量 `cargo test` 通过（24 passed / 2 ignored，`7fd2c3c`）；`engine_gate` **v1.4**（22 members，9 个引擎 crate：model/text/local/render/rule/js/net/source/store，0/0）；`ui_gate` `app.slint=741` 0/0；Android 11 个核心 crate `aarch64-linux-android` check rc=0；schema 仍 v11、无 `0012+`；旧四件与 app `test-support` 的 `Legacy` 回退待 M5-5 退场（`platform::source_bridge` 已于 M5-3 删除）。

| 能力域 | Linux 开发主机（`apps/reader-desktop`） | Windows 桌面（W1） | Android 新基线壳 | macOS / iOS / Web | 归属层 | 说明与降级 |
|---|---|---|---|---|---|---|
| 分层核心与业务用例 | ✅ | ✅（Rust 可移植） | ✅（Rust 可移植） | — | `xy-reader-model` / `xy-reader-app` / `xy-reader-store` | 平台无关；`app` 只依赖 `model`，`store` 默认只依赖 `model`；跨平台行为由测试与契约保证 |
| SQLite 持久化 | ✅ `rusqlite` bundled（`xy-reader-store::SqliteReaderStore`，M5-3 迁入） | ⬜ 随 W1 验证 | ⬜ 需平台驱动验证 | — | `xy-reader-store` 实现 Data 端口 | 无数据库即不可用；启动返回结构化 `Storage` 错误；迁移序列 `0001`～`0011` 与 schema v11 不变 |
| 文件内容缓存 | ✅ `xy-reader-store::FileBlobStore`（M5-3 自 platform 迁入） | ⬜ 随 W1 验证 | ⬜ 需应用私有目录/SAF 策略 | — | `xy-reader-store` | 缓存失败不得删除用户数据；降级为仅数据库元数据/空缓存；备份归档与诊断同由 store 承接 |
| 本地 TXT 读取与分章 | ✅ `xy-reader-local::{LocalTxtParser,LocalTxtFileSource}`（M5-4 自 `xy-reader-store::compat` 迁入；M5-3/4 行为等价） | ⬜ | ⬜ | — | `xy-reader-local`（`xy-reader-model` 端口/模型） | 无文件权限或路径不可读时返回明确错误；M5-4 不改本地导入行为；本地文件选择/SAF 仍待平台后续 |
| 正文排版与分页 | ✅ `xy-reader-text::{TextChapterLayout,LayoutOptions,ParleyChapterAdapter,PageRenderSnapshot}`（M5-4 自 `xy-reader-store::compat` 迁入；Parley 单一真源；`viewport`/页图缓存经 `xy-reader-render`） | 🟡 W1 宽屏/窗口变化需验证 | ⬜ 移动端渲染与输入需另验 | — | `xy-reader-text` 排版 + `xy-reader-render` 渲染（`xy-reader-model` 端口/类型） | 只共享排版模型与窄契约；系统默认字体缺失返回明确 `LayoutFailed`；M5-4 不改 UI 分页/布局实现 |
| Slint 桌面窗口 | ✅ 开发壳（固定窗口） | ⬜ W1：自适应/双栏/快捷键 | — | — | App Shell | 不共享页面代码；窗口能力缺失时保持单栏；M5-3 生产壳层通过 `xy-reader-platform::Lifecycle` 生成 `AppScope` 注入 Native 引擎（窗口事件接线随 W1） |
| 移动触控/软键盘/手势 | — | — | ⬜ | — | 平台 Shell | 桌面不模拟移动手势 |
| 文件选择/导入导出 | ✅ `xy-reader-platform::files`（多选/单选/保存/目录/受限二进制/原子写；Linux zenity；`XY-IMPL-061`） | 🟡 PowerShell STA 对话框已接·待真机复核 | 🟡 仅契约（`XY-ARCH-012` SAF）与显式 Unsupported | — | Platform + Host | 无选择器时允许“粘贴 JSON/路径”；不得在 Feature 直接拼路径；拖拽未实现（`S-DnD-07`） |
| 网络代理设置与共享代理 | ✅ 维护页 `NetworkSettingsCard.slint` + `network.settings` 持久化 + `ProxyHandle` 全局策略（System/Direct/Manual http(s)、无凭据 socks5/socks5h，socks4 显式 Unsupported，非法清洗回退与脱敏；`XY-IMPL-061/062`） | 🟡 待真机复核（含 socks/zstd） | ⬜ 随新壳 | — | Model/Store/App/Net/Desktop Host | zstd 响应解压已启用且受 `max_bytes` 上限；multipart 按 5A Step 0 结论不列为 1.0 缺口；WebView/JS 挑战由默认关闭的可选 `browser-assist` WebView2 sidecar 处理（真机待复核；官方签名/哈希组件包未做）；不得在日志/UI 泄露代理凭据 |
| 网络 HTTP/编码/重试 | 🟡 新引擎最终路径：`xy-reader-net`（`NetClient`/`NetHttpFetcher` 异步核心 + 同步端口适配；`roxmltree`+`chrono` 订阅解析）、`xy-reader-rule`/`xy-reader-js`/`xy-reader-source` 已由壳层组合根装配；`xy-reader-rule::RealDictionaryExecutor` 经 `NetHttpFetcher`+`JsPool` 执行词典规则，`xy-reader-net::feed::RealFeedFetch` 抓取 RSS/Atom/RDF；本地回环词典与 RSS/Atom/错误语义测试通过（`XY-IMPL-039`）；M5-1 真实外网 R-1 已通过并支撑 G0-A Go；UI 在线路径已异步化（`XY-IMPL-031/032`）；**自签证书、M5-7 全量 R-1 复跑、Windows/Android 未验证** | ⬜ | ⬜ | — | `xy-reader-net`/`xy-reader-rule`/`xy-reader-js`/`xy-reader-source` 实现端口；壳层组合根注入 | 真实外网失败/超时/取消映射结构化 `SourceFailure`（`Network`/`Timeout`/`Cancelled` 等）与 `ReadingError::SourceFailed`，UI 仅展示 `user_message`/友好文案、不展示 snippet；`platform` 不再承载网络/HTTP；离线功能保持可用 |
| 书源规则与 JS 引擎 | 🟡 生产组合根只装配 Native：`xy-reader-source` 调度与五段管线 + `xy-reader-rule` XY-IR 执行 + `xy-reader-js` 线程池（`JsPool`，每任务隔离、超时/内存上限）+ `xy-reader-net` 网络；旧 `LegacySourceDiscovery`/`LegacyChapterSource` 已移出 platform，仅留在 `xy-reader-app/test-support` 回退对照（M5-5 删除）；词典真实执行器 `xy-reader-rule::RealDictionaryExecutor`（URL `{{key}}/{{q}}/{q}`、`@js:` 显示规则、固定可读错误不泄露 snippet），`fixture://dict` 仍走夹具；M5-1 真实外网 R-1 已通过并支撑 G0-A Go，UI 在线路径已异步化；**真实外网站点脚本完整覆盖/词典完整方言/HTTPS/自签证书/跨平台 Runtime 未验证** | ⬜ | ⬜ | — | `xy-reader-source`/`xy-reader-rule`/`xy-reader-js` + 壳层组合根 | JS 异常/超时/取消返回结构化失败且不泄漏 snippet/规则/请求；无真实源时夹具行为保持；词典显示规则失败压成可读短句、不伪造释义；`platform` 不再含 `source_bridge/` |
| 订阅抓取（RSS/Atom/媒体） | 🟡 `xy-reader-net::feed::RealFeedFetch`（M5-3 自 platform `source_bridge` 迁入新网络层）使用 `NetHttpFetcher::fetch_net` + 新解析器 `RSS 2.0/Atom 1.0/RDF/OPML`，20s/8MB/2 attempts/Accept 头；Host `CompositeFeedFetch` 对 `fixture://` 走夹具、其余走真实（失败不回落）；`feed_fetch` 本地回环测试覆盖成功解析/相对链接/标题兜底/Image→Article、4xx 不重试、坏 XML 安全错误、非 http(s) 拒绝；UI 在线路径已异步化（`XY-IMPL-031`）；**真实外网/HTTPS/自签证书与 Windows/Android 未验证；`enclosure`/`media:*` 未映射（`cover_url`/`media_url=None`）** | ⬜ | ⬜ | — | `xy-reader-net` 实现 `FeedFetchPort` + 壳层组合根 | 真实抓取失败映射 `SourceFailed` 并保留旧条目/已读/进度，界面显示友好更新状态、不回落夹具；媒体扩展未映射前媒体条目仅展示文字说明，播放降级为占位/外部打开 |
| 媒体播放/TTS/朗读 | ⬜ | ⬜ | ⬜ | — | 平台岛 | 能力缺失时不显示播放按钮；保留内容模型与阅读进度。规划口径见 `XY-ADR-0025`/`XY-ADR-0026` 与 §5.1：libmpv/FFmpeg 仅作平台媒体适配，内核自身 HTTP(S) 传输仅限播放会话，不替代 `xy-reader-net`；实现与实机验证前保持 ⬜ |
| 后台任务/通知/下载 | 🟡 `xy-reader-platform::background` 已实现自动/手动缓存平台路由与通知权限降级策略，`xy-reader-app::ChapterCacheService` 提供进程内工作池（默认 2 线程）、手动批次/暂停取消恢复/失败重试；桌面 UI 尚未接 Host 门面、退出回收未真机验证 | 🟡 共享工作池代码路径，待 Windows 真机验证；窗口前后台/关闭接线未做 | ⬜ 未接 Android 实际 ForegroundService/通知渠道/权限请求；`background.rs` 仅策略契约（`XY-IMPL-069`，实际服务归 `XY-PLAN-010`） | — | Platform 策略 + App 服务 + Shell | 无系统后台能力时前台执行并提示；关闭即停止，不承诺离线抓取；`lifecycle.rs` 提供前后台/停止与 `AppScope` 取消驱动。`XY-PLAN-025 v1.1` 口径：自动预取仅应用前台活跃（后台暂停、回前台恢复，不引入 WorkManager 常驻）；Android 手动批量缓存使用前台服务+持续通知（进度/暂停/取消），通知权限被拒降级仅前台；进程被杀保留已缓存章节、不恢复队列；Windows 用进程内工作池、退出停未完成任务并保留已缓存正文。共享层已实现策略/队列，Android 系统能力仍未实现，不得标 ✅ |
| 应用内安全存储（登录态 Token/凭据） | ⬜ | ⬜ | ⬜ | — | Platform | 未实现前不存敏感凭证；P2 登录态能力不得开放。**按源会话 CookieJar**（`enabledCookieJar`，新引擎内存 `CookieStore`，含挑战 clearance）1.0 仅存内存、不落盘、不入备份/诊断（`XY-ARCH-010 v1.1 §7`、`XY-ARCH-011 v1.1 §8`）；登录态凭证仍归 P-01 安全存储、1.0 不开放 |
| 系统分享/外部浏览器/剪贴板 | ⬜ | ⬜ | ⬜ | — | Platform / Shell | 缺失时隐藏入口或复制文本提示 |
| 深链/文件关联 | ⬜ | ⬜ | ⬜ | — | App Shell | 缺失时仅内部路由 |
| 系统主题检测 | 🟡 `DesktopSystemThemeSource` 非 Windows 返回 `Unknown`→浅色（映射/降级单测） | 🟡 已写注册表 `AppsUseLightTheme` 读取（`windows-sys`），本环境未在 Windows target 实编/实机验证 | ⬜ 未接，按 `Unknown`→浅色 | — | Platform 实现 `SystemThemeSource` | 跟随系统仅在系统明确 `Dark` 时深色，`Light/Unknown` 浅色；不监听系统主题事件，启动/打开维护页/恢复备份时刷新 |
| 本地日期/时区偏移 | 🟡 `DefaultLocalDateProvider`（`chrono::Local`）；测试用固定偏移实现 | 🟡 同一 `chrono::Local` 代码路径，本环境未在 Windows 实机验证时区切换/跨午夜 | ⬜ 未接 | — | Platform 实现 `LocalDateProvider` | 只提供 `local_date(at_ms)` 与 `current_offset_minutes()`；读取失败/时区未知时由 Host 标记校验与重建策略处理；不监听系统时区/午夜事件，启动/恢复备份/进入或刷新首页为检查点 |
| 应用生命周期与根取消作用域 | ✅ `xy-reader-platform::Lifecycle`（`Running/Background/Stopped`、`start/enter_background/enter_foreground/set_offline/shutdown`）驱动 `xy-reader-model::AppScope`；2 项单测覆盖前台/后台/离线/停止幂等与取消传播；壳层组合根创建 `Lifecycle` 并将 `scope()` 注入 Native 引擎 | 🟡 同代码路径，窗口事件接线随 W1 验收 | ⬜ 未接 | — | Platform 实现生命周期控制；`AppScope` 归 model | 前台才接收新任务，后台保留在途任务且失败不计源健康度，停止取消根作用域并为不可复活终态；不承诺系统后台任务；壳层当前未把窗口前后台/关闭事件接到 `Lifecycle`（留给 W1/壳层后续） |
| 浏览器挑战回注（L2）/WebView | 🟡 默认关闭的可选 Windows WebView2 sidecar：`apps/browser-assist`（独立 workspace，不在根 workspace，不改根 `Cargo.lock`）实现隐藏宿主加载/URL/HTML/Cookie 提取与挑战等待；`xy-reader-platform::browser` 组件管理/开关/JSON 协议，`NetClient` 挑战时调用求解器一次、合并 Cookie 后只重放一次，失败保留原挑战（`XY-IMPL-064/065`、`XY-ADR-0017`、`XY-ARCH-013`）；未启用/缺失返回 Unsupported 降级 | 🟡 已接组件管理与自动回注·待 Windows 真机 Release 构建/链接与真实挑战/退出回收复核 | ⬜ 不提供（非 Windows 不启用） | — | Platform `browser/` + 独立 sidecar | 默认关闭，仅维护页显式开启；无组件时明确失败降级，不伪装成功；官方签名/哈希组件包未做；sidecar 仅负责挑战验证，不成为 UI 基础、不引入根 workspace 依赖 |
| 数据目录选择/指针/目录锁/单实例 | 🟡 已实现桌面核心（`xy-reader-platform::paths`/`single_instance`，`XY-IMPL-067`）：`XINGYUE_DATA_DIR` > 平台指针 > 默认；`.xingyue.lock` 文件锁；`XINGYUE_SLICE_DATA_DIR`/`XINGYUE_DESKTOP_DATA_DIR` 仅 debug 开发测试；指针损坏/目录不可用不建空库；单测通过 | 🟡 代码已接入：`%APPDATA%\XingYueReader\storage.json` 指针、`instance.lock` 单实例、第二实例 `FindWindowW("星阅")` 唤醒并退出、写指针前检查目录锁；待 Windows 真机验证 | ⬜ 规划：应用私有固定目录、主进程/前台服务/Worker 共用 `AppScope` 与目录锁；未来导出/备份入口 | — | Platform + App Shell；`xy-reader-store` 接收已解析的数据根 | Phase 1 已完成桌面路径/锁/设置；从 UI 更改数据位置、环境变量锁定提示与 Android 能力尚未实现（Phase 6/`XY-PLAN-010`），当前 UI 不暴露死入口；锁冲突/目录不可用时明确报错；实验阶段不支持多数据目录多实例同时运行 |
| Android SAF/持久 URI/本地 TXT 降级 | —（开发主机走路径读取） | —（Windows 走系统文件选择器，见文件选择行） | ⬜ 规划：TXT 可随机读则原地索引，否则复制到私有 `books/` 或导入目录建索引，复制失败流式读取；持久化 URI 权限；权限失效不删已缓存正文且已有正文缓存仍可读；TXT 索引 LRU ≤4 本；封面键 `uri + size + mtime + 目标尺寸`（mtime 不可靠时降级并清理） | — | Platform 提供 SAF/URI 能力；`xy-reader-local`/Data 实现索引与缓存 | 随机读探测失败/复制失败/URI 权限失效分别降级并提示；不得伪造成功；新壳能力待 `XY-PLAN-010` 与真机验证 |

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
| Model（`xy-reader-model`） | 定义能力语义、端口、关键模型/错误、`AppScope` 根取消作用域 | 平台判断、SDK/FFI/UI/SQL/HTTP 类型 |
| App（`xy-reader-app`） | 用例/Feature/Host 门面、消费端口、输出业务快照与结构化错误 | 依赖实现 crate；判断平台；直接访问 SQL/网络/JS |
| Store（`xy-reader-store`） | 数据仓储编排、SQLite 实现、备份/恢复、文件 blob、诊断；M5-4 起为纯存储定位，不再承接排版/本地 TXT 适配 | 直接调用平台 SDK 能力（系统时钟/日期/主题由调用方注入或回退）；按 `target_os` 分支 |
| 排版/本地/渲染实现（`xy-reader-text`/`xy-reader-local`/`xy-reader-render`） | 实现正文排版/分页/连续布局（Parley 适配）、本地 TXT 读取分章、页图/滚动瓦片渲染；只依赖 `xy-reader-model`（render 另依赖 text），不感知平台/UI | 旧 `xy-*` 依赖、平台判断、写业务数据库 |
| Engine 实现（`xy-reader-net/rule/js/source`） | 实现网络/规则/JS/调度端口，不感知平台与 UI | 旧 `xy-*` 依赖、写库（经 `SourceCache`/`CacheStore` 端口）、平台判断 |
| Platform（`xy-reader-platform`） | 实现系统能力端口：时钟、本地日期、系统主题；驱动生命周期 `Lifecycle`→`AppScope`；`browser/` 接口与降级占位 | 写业务编排、持有 Feature 状态、决定页面跳转；承载数据库/网络/JS/`source_bridge` |
| App Shell（`apps/reader-desktop/src/composition`） | 组装 model/app/store/rule/js/net/source/platform 实现、查询能力、把能力缺失映射到 UI 提示/隐藏入口 | 把平台对象泄漏进共享快照 |

### 2.2 依赖口径澄清

E6-M5-3 起依赖口径按目标架构收口（取代此前 `platform → data` 实现数据源端口的过渡解释）：

- `xy-reader-store` 独立承接 SQLite/迁移/备份/blob/诊断实现，默认（非 optional）内部依赖**只允许** `xy-reader-model`；它实现 Data 数据源端口与仓储编排，不再存在 `xy-reader-data`；
- `xy-reader-platform` 默认内部依赖为 `xy-reader-model` + `xy-reader-text`，只放系统能力（`clock/local_date/system_theme`）、`lifecycle.rs`、`browser/` 接口占位与字体管理（使用 `xy-reader-text` 字体注册）；**不得**再依赖旧 `xy-*`、数据库、网络/规则/JS 实现或 UI/业务用例，也不再含 `source_bridge/`；
- `xy-reader-app` 默认正常依赖仅 `xy-reader-model`；具体实现全部由壳层组合根（`apps/reader-slice/src/composition/`，M5-6 改名 `apps/reader-desktop`）经 `ReaderAppParts` 注入；
- 新引擎实现 `xy-reader-rule/js/net/source` 与 `xy-reader-text/local/render` 不依赖旧 `xy-*`、不按 `target_os` 分支；平台判断只允许出现在 `xy-reader-platform`；
- 过渡例外只剩一处并登记门禁：`xy-reader-app` 的 `test-support` 可选 feature 暂带旧引擎依赖用于 `legacy_bridge` 回退对照（M5-5 删除），不得进入默认依赖；M5-4 已删除 `xy-reader-store` 的 `compat-ports` 过渡 feature；
- `tools/engine_gate.py` **v1.4** 已按上述口径检查（9 个引擎 crate：model/text/local/render/rule/js/net/source/store；G3 矩阵允许 `text→model`、`local→model`、`render→model+text`；G5 迁移旧文件超 400 行按不增长棘轮；G7 对 app 仅允许 optional `test-support` 旧依赖且 default 不得启用）。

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

- Core 端口 `LocalDateProvider { local_date(at_ms) -> "YYYY-MM-DD"; current_offset_minutes() -> i32 }`；Platform `DefaultLocalDateProvider` 与 `xy-reader-store` 打开库时的 `DefaultLocalDateProvider` 回退均用 `chrono::Local` 实现（M5-3 后 store 不依赖 platform）；测试注入 `FixedOffsetLocalDateProvider { offset_minutes }` 纯算术归日。
- `xy-reader-store::SqliteReaderStore` 构造持有 `Arc<dyn LocalDateProvider>`，`insert_session`、两套日汇总重建与 `backup_store::restore_snapshot` 共用该 provider；`LoadReadingHome` 与 Host 也注入同一 provider/clock，避免统计重建与读模型归日不一致。
- 不监听系统时区/午夜事件；Host 的 `ensure_local_date_summaries()` 在启动、备份恢复、打开/刷新首页时比较当前偏移与 `app_settings["stats.local_date_offset_min"]`，缺失/损坏/越界/不一致则全量重算，失败保留旧标记重试；跨午夜按会话 `start_at` 本地日期归属。
- Core/Feature/UI 不直接调用系统时区 API；Windows/Android 真实时区切换与跨午夜待实机/真机验证前，平台矩阵保持 🟡/⬜，不得宣称全平台全时区已验收。

### 2.6 已落地：M5-3 存储/平台收口与执行器迁移（2026-12-26，`XY-IMPL-039`）

- **`xy-reader-store`**：由原 `xy-reader-data` 全部仓储/源码与 `xy-reader-platform` 的 `database/`、`backup/`、`blob/`、`diagnostics.rs` 以 git mv 级迁入；`lib.rs` 导出原 data 公开面与 `SqliteReaderStore`/`FileBackupArchive`/`FileBlobStore`/`DiagnosticService`；迁移 `0001`～`0011` 与 `mod.rs` 逐文件字节一致，schema 仍 v11、无 `0012+`；原 data 的 `git mv` 保留历史，源内 `xy_reader_data::` 改 `crate::`。
- **平台收口**：`crates/xy-reader-platform` 删除 `source_bridge/`、`layout/`、`local/`、`database/`、`backup/`、`blob/`、`diagnostics.rs`；`Cargo.toml` 仅保留 `xy-reader-model`、`chrono` 与 Windows 目标 `windows-sys`；`lib.rs` 仅导出 `clock`、`local_date`、`system_theme`、`lifecycle`、`browser`。`AppScope` 从 `xy-reader-source::scope` 迁至 `xy-reader-model::scope`，`xy-reader-source` 保留兼容重导出。
- **`lifecycle.rs`**：`LifecyclePhase::{Running,Background,Stopped}`；`Lifecycle::new/scope/phase/can_accept_work/start/enter_background/enter_foreground/set_offline/shutdown`；后台置 `AppScope.set_background(true)`，停止取消根作用域且为不可复活终态（幂等 `shutdown()` 返回 `false` 已由测试锁定）；2 个单测通过。
- **`browser/`**：`BrowserSolveRequest/Response`、`BrowserError::{Unsupported,Cancelled}`、`BrowserSolver` trait、`UnsupportedBrowserSolver`、`degraded_browser_solver()`；不引入 WebView 依赖、不实现 L2；2 个单测通过。
- **真实词典执行器**：`xy-reader-rule::dictionary::RealDictionaryExecutor`（≤400 行）实现 `xy_reader_model::DictionaryRuleExecutor`（trait 上移 model，store 重导出并保留 `FixtureDictionaryExecutor`）；URL 模板 `{{key}}/{{q}}/{q}` 与 UTF-8 Java URLEncoder 风格编码、空 `show_rule` 的 JSON/HTML 分支、`@js:` 经注入 `JsPool`+`HostRuleBridge`；错误固定可读文案且不泄露响应/URL；2 个单测通过。壳层/app test-support 通过 `build_real_dictionary_executor()` 注入 `NetHttpFetcher` + `JsPool`。
- **订阅解析/抓取**：`xy-reader-net::feed`（`mod.rs` 解析 RSS 2.0/Atom 1.0/RDF、`html.rs` HTML→文本、`opml.rs` OPML 2.0 导入导出、`fetch.rs` `RealFeedFetch`）；`NetHttpFetcher::fetch_net(&NetRequest,&SourceCancel)` 复用内部网络线程，订阅请求 20s/8MB/2 attempts/Accept 头，非 2xx 与解析失败映射固定 `SourceFailure`（query/fragment 去除，不泄露响应）；2 个解析单测 + 4 个本地回环抓取集成测试通过。
- **装配切换**：`apps/reader-slice` 与 `xy-reader-app(test-support)` 导入切到 `xy-reader-store`（`compat-ports`）、新 `xy-reader-rule`/`xy-reader-net` 与 platform 系统能力；生产壳层 `EngineBackend::Legacy` 分支改为显式报错（仅 Native），`Legacy...` 迁至 `xy-reader-app/src/test_support/legacy_bridge/`；壳层 Native 引擎通过 `build_native_engine_with_cache_and_scope` 共享 `Lifecycle::scope()`（窗口事件接线留 W1）。
- **门禁**：`tools/engine_gate.py` 升 **v1.3**：`ENGINE_CRATES` 加入 `xy-reader-store`，G3 矩阵 `store→model`，G2 对 store 仅放行 `compat-ports` 可选 `xy-text`/`xy-local`，G5 对迁入的两个超 400 行旧文件应用不增长棘轮（`explore/repository.rs` 508、`database/stores/book_group_store.rs` 444），G7 对 `xy-reader-app` 仅允许 optional `test-support` 旧引擎依赖且 default 不启用；仍锁定 G9（app 默认依赖仅 model）。

### 2.7 已落地：M5-4 文本/本地/渲染迁移（2026-12-27，`XY-IMPL-055`，`b8b163a`）

- **新三 crate**：旧 `xy-text`/`xy-local`/`xy-render` 以 git mv 级迁入 `crates/xy-reader-text`/`crates/xy-reader-local`/`crates/xy-reader-render`；`parley_adapter.rs`、`text_layout.rs`、`text_layout_tests.rs` 从 `xy-reader-store::compat` 迁入 `xy-reader-text/src/`，`local_txt.rs` 迁入 `xy-reader-local/src/`；旧目录删除并归档 tag `archive-e6-m5-4-text-local-render`@`4581b51`。
- **store 收口**：删除 `compat-ports` feature、旧可选依赖与 `src/compat/`；`PageFrame`/`ReaderSurface` 上移 `xy-reader-model::reader::render_surface`，`LocalBookStore` trait 上移 `xy-reader-model::library::ports` 并保留 store 兼容重导出；store 正常依赖仅 `xy-reader-model`。
- **消费者切换**：`xy-reader-platform` 字体管理改用 `xy-reader-text`；`xy-reader-app`（含 `test-support`）、`apps/reader-slice`、旧 `xy-reader`、`xy-cli`、`spikes/s3-render`、`spikes/p015-typography` 改用新三 crate；旧 `apps/android` 与 excluded `spikes/s1-slint-android` 保持不动。
- **门禁**：`engine_gate.py` 升 **v1.4**（9 引擎 crate；text→model、local→model、render→model+text；迁移旧文件棘轮；删除 store `compat-ports` 放行；切片 G7 禁止旧三 crate）；`ui_gate.py` 禁止切片依赖/引用旧三 crate。
- **验证与边界**：根 484/106 目标（不含 `xy-reader-local`）+ `xy-reader-local` 15 通过；`apps/reader-slice` 全量 24 passed / 2 ignored（8 GiB 主机基于 `a1c8a89` 补跑，`7fd2c3c` 合入）；`xy-reader-platform`/`store` 依赖树符合目标；Android 11 个核心 crate `aarch64-linux-android` check rc=0；UI/`layout.rs` 零 diff、`app.slint=741`、`ui_gate` 0/0；schema v11 无 `0012+`。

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
- `XY-PLAN-025 v1.1` 补充：数据目录指针 `%APPDATA%\XingYueReader\storage.json`、全局单实例、数据根 `.xingyue.lock`、选新空目录前检查锁与可用性、环境变量 `XINGYUE_DATA_DIR` 优先并锁定 UI 修改；进程内缓存工作池退出即停未完成任务但保留已缓存正文。未实机验证前保持 ⬜；
- W1 验收至少覆盖：启动/关闭、库打开失败、窗口缩放跨断点、文件导入、阅读续读、备份恢复、最小窗口布局；
- 不引入 WebView2 作为 UI 基础。

### 4.2 Android（新基线壳）

- 新壳立项前先做平台决策 ADR；不得因旧 `apps/android` 存在而跳过；
- 必须明确：UI 技术栈、数据库驱动、JS 引擎、SAF/权限、后台限制、进程被杀后的恢复；
- `XY-PLAN-025 v1.1` 已给出共享层/平台层待验收口径：自动预取仅前台活跃；手动批量用前台服务+通知，通知权限被拒降级仅前台；进程被杀保留已缓存章节、不恢复队列；SAF 随机读探测/复制/流式降级与持久 URI 权限；主进程/前台服务/Worker 共用 `AppScope` 与目录锁；**Android UI 技术栈与真机验证仍是前置条件，未验证前不得标 ✅**；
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

## 5.1 媒体播放边界补充（2027-01-02，`XY-ADR-0026`）

1. **定位**：媒体播放属于平台岛；首期桌面候选引擎为 `libmpv + FFmpeg`，适配放在 `xy-reader-platform::media`，以 `XY-PLAN-040` Phase 0 Spike 为前置条件；能力矩阵在实现与 Linux/Windows 实机验证前保持 ⬜。
2. **内核传输例外**：libmpv/FFmpeg 为拉取媒体主清单、分片、密钥而发起的 HTTP(S) 请求属于**播放内核自身传输**，仅限 `xy-reader-platform::media` 的播放会话使用；它不是平台层通用网络/HTTP 能力，不得对外提供通用 HTTP 客户端接口，不得替代 `xy-reader-net`，也不得让 App/Feature 直接访问播放器网络栈。
3. **会话隔离**：请求头、Cookie、代理只按播放会话受限传递；Cookie 临时文件权限收紧，并在退出/切换会话时清理；不落库、不进备份、不进日志；不同源会话互不串头；不关闭 TLS 校验。HTTPS 代理限制按 Phase 0 实测结论处理，未通过前不得宣称全局代理可用。
4. **端口边界**：`MediaPlaybackPort` 由 `xy-reader-model` 定义，不携带 HWND/Slint/OpenGL 类型；原生渲染面挂载由平台扩展与桌面 composition 在内部完成；平台层不承载播放 Feature 状态、路由或业务编排。
5. **依赖边界**：`xy-reader-platform` 不因媒体适配新增通用网络职责；`xy-reader-app` 默认仍只依赖 `xy-reader-model`；平台 `cfg` 继续只允许出现在 `xy-reader-platform`（`ARCH-PLAT-001`）。

## 6. 非目标

- 不要求所有平台功能完全等价；
- 不承诺 iOS/Web 能力；
- 不把旧 `apps/android` 的现状当作新基线平台矩阵；
- 不在此文档定义具体平台 SDK 调用方式、安装包流程或测试脚本。

---

## 7. 变更记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-24 | v1.0 | 初版：基于 `XY-ARCH-004 §10.5` 建立新基线平台能力矩阵、归属层、降级规则、`platform → data` 口径澄清与验收清单 |
| 2026-12-25 | v1.0（补充） | VS-19 系统主题同步：§1 能力矩阵新增「系统主题检测」行（Linux 🟡/Windows 🟡 未实机/Android ⬜）；§2.4 登记 `SystemThemeSource`/`resolve_dark_mode`、`DesktopSystemThemeSource` 注册表读取与 `Unknown`→浅色降级、不监听系统事件 |
| 2026-12-25 | v1.0（补充） | VS-20 本地日期同步：§1 能力矩阵新增「本地日期/时区偏移」行（Linux 已用 `chrono::Local`/Windows 同路径未实机/Android 未接）；§2.5 登记 `LocalDateProvider`/`DefaultLocalDateProvider`/固定偏移测试实现、Store/Host 共用 provider 与偏移标记重算检查点、不监听时区/午夜事件边界 |
| 2026-12-25 | v1.0（补充） | 真实源接入准备 P1/P2 同步：基线快照更新为五 crate 163/根 workspace 301/切片 16；「网络 HTTP/编码/重试」改为 Linux 🟡（`source_bridge` 经 `xy-net` 仅 mock 验证、Host 未切换、Windows/Android 仍 ⬜）；「书源规则与 JS 引擎」改为 Linux 🟡（无 JS HTML/JSON 规则链已适配并测试，`@js:`/QuickJS 为 P2b、真实词典执行器为 P4）；真实外网/跨平台仍不标 ✅ |
| 2026-12-25 | v1.0（补充） | 真实源接入准备 P2b 同步：「书源规则与 JS 引擎」Linux 🟡 更新为生产适配器已注入 `QuickJsEvaluator`（3s/64MB、`@js:` 全阶段成功/异常→`Script`/短注入超时/取消），Host/App 仍未切换（P3）；五 crate 166/根 workspace 304/切片 16；真实外网、Windows/Android 仍不标 ✅ |
| 2026-12-25 | v1.0（补充） | 真实源接入准备 P3 同步：「网络 HTTP/编码/重试」「书源规则与 JS 引擎」Linux 保持 🟡，更新为 Host/UI 已双轨接入、本地回环端到端 + 1280×800/720×520 实测、UI 仅展示 `kind` 友好文案且不展示 snippet；明确真实外网/证书/Windows/Android 未验证、UI 主线程同步调用在线路径的异步化边界（`XY-IMPL-029 §8`）；五 crate 169/根 workspace 307/切片 16；跨平台仍未实机，不标 ✅ |
| 2026-12-25 | v1.0（补充） | 真实源接入准备 P4 同步：「网络」行补真实词典/订阅回环与 `XY-IMPL-030`；「书源规则与 JS 引擎」补真实词典规则接入与方言边界；「订阅抓取」改为 Linux 🟡（真实 RSS/Atom 本地回环、失败保旧不回落、媒体扩展未映射）；§3 降级口径同步；基线 171/309/16；真实外网/证书/Windows/Android 仍未验证，不标 ✅ |
| 2026-12-25 | v1.0（补充） | E1 文档闸门（张3）：§1「应用内安全存储」行改为登录态 Token/凭据，补按源会话 CookieJar（`enabledCookieJar`，新引擎内存 `CookieStore`）1.0 仅内存、不落盘、不入备份/诊断；登录态凭证仍归 P-01 |
| 2026-12-26 | v1.1 | E6-M5-3 存储/平台收口（`XY-IMPL-039`，`618605f`）：基线更新为根 436 / 切片 18 / engine_gate v1.3 21 members；矩阵 SQLite/blob 改归 `xy-reader-store`，排版/本地 TXT 标过渡 `store::compat`（M5-4 迁出），网络/规则 JS/订阅改为新引擎最终现状（`xy-reader-net/rule/js/source`，生产壳层 Native-only，Legacy 仅 app test-support），新增「应用生命周期与根取消作用域」「浏览器挑战回注（L2）/WebView」行；§2.1/§2.2 改为 model/app/store/engine/platform/shell 口径并登记两处 optional 过渡例外；§2.5 更新 store 本地日期回退；新增 §2.6 记录 M5-3 实施细节 |
| 2026-12-27 | v1.2 | E6-M5-4 文本/本地/渲染迁移（`XY-IMPL-055`，`b8b163a`）：矩阵本地 TXT 与正文排版/分页改为 `xy-reader-local`/`xy-reader-text` + `xy-reader-render` 最终路径；§2.1/§2.2 更新 platform 依赖与 store 纯存储定位、删除 `compat-ports` 过渡例外、门禁升至 v1.4；新增 §2.7 记录 M5-4 实施细节；基线更新为根 484 / local 15 / engine_gate v1.4 22 members 9 引擎 crate / UI 741 / Android 11 crate check 通过 |
| 2026-12-27 | v1.2（补充） | 合入 M5-4 切片全量补跑 `7fd2c3c`（8 GiB 主机基于 `a1c8a89`）：`apps/reader-slice` 全量 `24 passed / 2 ignored` 通过，证据 `docs/test/evidence/collab/20261227/remote-m5-4-slice-test.md`；矩阵基线与 §2.7 验证口径更新为全量通过 |
| 2026-12-27 | v1.2（补充 2） | 文档一致性复核：§1「网络 HTTP」「书源规则与 JS 引擎」「订阅抓取」三行清除“UI 主线程同步调用未改”旧口径，同步 UI 异步化完成、M5-1 真实外网 R-1 已通过并支撑 G0-A Go、M5-3 删除 `source_bridge`，保留自签证书/完整外网覆盖/M5-7 复跑与 Windows/Android 未验证边界 |
| 2026-12-27 | v1.2（补充 3） | M5-5 旧引擎与 Legacy 退场当前状态同步（`XY-IMPL-056`，`f98d456`，`remote-m5-5.md`）：§2.2「过渡例外只剩 app `test-support` 旧引擎依赖」已随 `legacy_bridge` 删除而清零，11 个旧 crate 与 `EngineBackend::Legacy` 退场，`xy-reader-platform` 仅系统能力 + `lifecycle.rs` + `browser/` 占位；`engine_gate` v1.5 旧 `xy-*` 边 0、Android NDK check 因无 NDK 未执行，历史矩阵数字不改写 |
| 2026-12-27 | v1.2（补充 4） | M5-6 壳改名与 `xy-doctor` 同步（`XY-IMPL-057`，`task/m5-6-8fe4252`）：矩阵/组合根路径统一为 `apps/reader-desktop`（M5-6 由旧切片壳改名，UI 49 文件哈希一致、`app.slint=741`）；新增根 workspace 成员 `apps/xy-doctor`（只读 env/schema/migrations/cache/sources/diagnostics，不改业务库，7 项冒烟）；`cfg(target_os)` 字体选择器迁入 `xy-reader-platform::fonts`，平台外平台判断归零；`engine_gate` v1.6（11 crate + 2 壳，members=15，0/0）、`ui_gate` 741 0/0；根 88 目标 403 passed / 0 failed（root 1 项 `nobody` 复验） |
| 2026-12-29 | v1.4 | `XY-PLAN-025 v1.1` / `XY-ADR-0019` 缓存体系平台能力补充：后台任务/通知行补自动预取仅前台、Android 手动批量前台服务+通知及权限拒绝降级、进程被杀不恢复队列、Windows 工作池；新增「数据目录选择/指针/目录锁/单实例」「Android SAF/持久 URI/本地 TXT 降级」两行（均保持 ⬜ 待实施/验证）；§4.1/§4.2 补 Windows 指针/单实例/锁与 Android 前置条件；未验证能力不得标 ✅；同时将浏览器挑战回注/WebView 行从旧“仅占位/不引入 WebView”口径同步为 Wave 5D 可选 sidecar 已实现、真机待复核现状（`XY-IMPL-064/065`、`XY-ADR-0017`、`XY-ARCH-013`） |
| 2026-12-29 | v1.4（补充） | `XY-IMPL-067` / `XY-PLAN-025` Phase 1：数据目录/指针/`.xingyue.lock`/单实例/`cache.settings` 桌面核心落地，行状态由 ⬜ 规划改为 🟡 桌面已实现（待 Windows 真机）；Android 保持 ⬜ |
| 2026-12-29 | v1.4（补充 2） | `XY-IMPL-069` / `XY-PLAN-025` Phase 3：后台任务/通知行更新为共享策略与进程内工作池已实现（Linux 🟡、Windows 🟡 待真机、Android ⬜ 未接实际前台服务/通知）；新增 `background` 路由函数与通知拒绝降级策略登记；UI 未接、真机未验证边界保留 |
| 2027-01-02 | v1.5 | 按 `XY-ADR-0026` 补充 §5.1 媒体播放边界：libmpv/FFmpeg 播放内核传输仅限平台媒体会话、非通用网络能力、会话级请求头/Cookie/代理与端口/依赖边界；媒体播放能力状态仍保持 ⬜，待实现与实机验证 |
