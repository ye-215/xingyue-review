# XY-PLAN-004：Phase 1 迭代计划与任务拆解（1a 核心闭环）v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-004 |
| 版本 | v1.1（Android 优先修订） |
| 状态 | 评审中（1a-1 产出） |
| 关联 | XY-PLAN-003 §2.3；XY-DESIGN-001 §3/§4/§8；XY-SPEC-001 v0.5；XY-SPEC-003 v0.5；XY-COMPAT-001 v0.4；XY-PLAN-001 基线；用户 2026-12-22 决定「先以安卓端为主」 |

## 1. Phase 1a 目标与退出标准（G2a）

**目标（Android 优先）**：红米 K40（arm64 Android 12–13）跑通「导入书源 → 搜索 → 详情/目录 → 阅读正文 → 保存进度」核心闭环，阅读 TXT 本地书，复用 Phase 0 已验证的 Slint Android + `xy-text` + vello_cpu 技术栈，形成可安装的 Android alpha APK。开发期可在 Linux 主机上跑单测与 CLI 冒烟，但不交付桌面安装包。

**G2a 判定（对照 PLAN-003 §2.3）**：
1. 50 源冒烟五链路（搜索/详情/目录/正文/发现）跑通并形成报告；每源失败可定位到阶段/字段/规则片段（站点侧失败单列，不混入回归）。
2. Android alpha APK（arm64，`cargo-apk2` + NDK r30 + JDK 17，debug 签名可安装）在 K40 可安装运行，主链路无阻断缺陷（P0/P1 清零）；包体目标 ≤25MB。
3. 不劣于 Phase 0 基线：3000 字布局 P90 ≤250ms、20 万字布局 ≤3s / PageScene ≤60MB、阅读页切图 P50 ≤33ms 的主机/Android 代理指标（以 Phase 0 Linux 与 K40 数据为基线）。
4. 已实现范围与延期清单明确（1b/Phase 2 项列清）。

**明确不在 1a 范围（避免范围漂移）**：
- **Windows 桌面壳/安装包**：移出 1a（不阻塞 G2a）；列为 Phase 1b 后/并行 backlog（可先用 Linux 桌面做内部开发视图）；1a 只做 Android 壳 + 共享核心。
- XY-IR 规则引擎：实施时点待定（项目完成后，ADR-0008 v1.1），1a 只把 S2 harness 已验证的 Legado 规则子集迁入 `crates/xy-rule`，不引入新语法。
- WebView 通道/登录态、TTF 反爬、RAR、非对称签名（C3，Phase 1b 起按需）；EPUB（Phase 2）；书签/高亮/TTS；WebDAV/深链/1122 服务（Phase 3）。

## 2. 节奏与依赖

- 周期：5 周（W1–W5），每任务 ≤1 天，按「接口/骨架 → 规则与 JS → 五链路 → 本地书与排版 → Android 壳与 K40 冒烟」推进。
- **Android 构建约束（全阶段）**：核心 crate 避免 native-tls/系统 OpenSSL，HTTP 统一 rustls；SQLite 用 bundled 并过 NDK；每个周末至少跑一次 `cargo check --target aarch64-linux-android`（核心 crate）；真机安装/验收由用户在 K40 回传（当前构建环境无 adb）。
- 依赖链：T01 → T02/T03 → T04/T05 → T06–T10 → T11/T12 → T13/T14 → T15–T18 → T19/T20。
- 每个任务完成定义：代码 + 单测/集成测试通过 + 对应文档/台账更新；跨 crate 接口改动先改 XY-SPEC-003 再改代码。

## 3. 任务拆解（≤1 天粒度）

### W1：任务冻结与基础骨架

| ID | 任务 | 产出 / 关键文件 | 依赖 | 完成定义（DoD） |
|---|---|---|---|---|
| T01 | 评审并冻结三份规范 | XY-SPEC-001 v0.5、XY-SPEC-003 v0.5、本计划 | — | 接口/数据表/任务无未决阻塞项，索引登记 |
| T02 | 建 workspace 与空 crate（Android 可编） | 根 `Cargo.toml` 增加 members：`crates/xy-{domain,storage,net,rule,js,source,library,local,render}`（`xy-text` 已有）；核心 crate 统一 `edition.workspace`/license | T01 | `cargo check --workspace` 通过；`cargo check -p xy-domain --target aarch64-linux-android` 通过；模块边界注释引用 SPEC-003 |
| T03 | `xy-domain` 实体与错误 | `BookSource/Book/Chapter/Anchor/Progress`、`XyError`、`SourcePhase`、`CancelToken`、trait 定义（SPEC-003 §2–3） | T02 | 单测覆盖错误序列化/锚点边界；`JsEvaluator/PlatformBridge/ReaderSurface` 可 mock |
| T04 | `xy-storage` 迁移与 DAO v0 | `0001_init` DDL、WAL 设置、书源/书架/章节/进度/设置 DAO | T03 | 临时目录建库与 CRUD 测试通过；`schema_migrations` 幂等；FTS5 可用性探测（不支持则降级不阻塞） |
| T05 | 书源 JSON 导入/导出（纯存储层） | Legado `bookSource` 数组解析→`book_sources`；`raw_json` 保留与往返 | T04 | 样本 20 源导入→导出字段等价；未知字段保留；非法 JSON 返回可读错误 |

### W2：网络、规则与 JS 宿主

| ID | 任务 | 产出 / 关键文件 | 依赖 | 完成定义（DoD） |
|---|---|---|---|---|
| T06 | `xy-net` HTTP 客户端（rustls，Android 可编） | reqwest(rustls) 客户端、重定向、字符集（encoding_rs/chardetng）、gzip、Cookie 罐、超时/重试、取消接入 | T03 | 本地 stub 单测覆盖 gzip/GBK/重定向/超时/取消；`java.ajax` 可复用；`cargo check --target aarch64-linux-android` 通过 |
| T07 | `xy-rule` 迁移（Legado 子集，不引入 XY-IR） | 迁入 S2 `rule.rs/html_dom.rs/jsonpath.rs` 核心：默认规则、CSS、XPath 子集、JSONPath、`##`、`||`/`&&`、`{{}}`、`@put/@get`、`@js:`/`<js>` | T03 | 复用 S2 `selftest` 19 项等价用例全部通过（先全部迁为 cargo test） |
| T08 | `xy-js` 宿主池 | 迁入 S2 `host.rs/js.rs/t2s_data.rs`：rquickjs、超时/取消/内存上限、Rhino-lite、zip/7z/文件 API（沙箱目录） | T06 | 池化并发 3 测试；死循环/内存炸弹被拦；取消 ≤200ms；宿主 API 清单对齐 COMPAT v0.4 |
| T09 | `xy-rule` ↔ `xy-js` 经 trait 联通 | `JsEvaluator` 默认实现接 `xy-js`；规则 JS 段/模板表达式可调用 | T07/T08 | 规则含 `<js>` 的离线用例通过；错误含阶段/规则/2KB 摘要 |
| T10 | `xy-source` 阶段基座 | `SourcePhase` 上下文、变量注入、`AnalyzeUrl`（URL 模板 + options）、错误诊断结构、阶段默认值（COMPAT §10.7） | T04/T06/T09 | 单阶段（搜索 URL 构造/正文清洗）单测通过；错误 JSON 含 stage/field/rule/snippet |

### W3：书源五链路与替换净化

| ID | 任务 | 产出 / 关键文件 | 依赖 | 完成定义（DoD） |
|---|---|---|---|---|
| T11 | Search / Explore 链路 | 搜索词编码、分页、发现 `exploreUrl` 解析与回退；并发限流（每源/全局） | T10 | 3 个离线 fixture 源（STATIC/JS/ENCODING）搜索+发现通过；失败可归因 |
| T12 | Detail / Toc 链路 | 详情页字段提取、目录分页/回退、章节 options 透传 | T11 | 3 个 fixture 源详情+目录通过；目录空结果给明确错误 |
| T13 | Content 链路与缓存 | 正文抓取、去标签/换行/实体、正文清洗最小集、有效字数阈值、章节缓存 | T12 | 3 个 fixture 源正文通过；缓存命中不重复请求；取消可中断 |
| T14 | 编排器与替换净化最小集 | `SourceEngine`：单源/多源搜索编排、超时与取消、结果合并去重；替换规则（正则/非正则、标题/正文/全部） | T13 | 命令行调试入口可跑通 5 链路；替换规则单测通过；已有 S2 语料离线回放回归 |

### W4：本地书、排版与渲染接入

| ID | 任务 | 产出 / 关键文件 | 依赖 | 完成定义（DoD） |
|---|---|---|---|---|
| T15 | `xy-local` 迁入 TXT | 迁入 `spikes/s4-local-books`：编码检测、流式索引、分章、100MB 样本；EPUB 留接口不实现 | T03 | S4 黄金样本 TXT 19/19 解码、69/69 分章通过；100MB Linux ≤3s |
| T16 | `xy-text` 迁移与锚点 | 把 `spikes/s3-render` 对 `xy-text` 用法固化为公共 API；按 `char_offset` 恢复/定位；`LayoutOptions` 基本设置（字号/行距/字体） | T03 | 黄金用例 25/25 仍通过；锚点往返与换字号恢复单测通过 |
| T17 | `xy-render` crate | vello_cpu 光栅、页面缓存（LRU）、`ReaderSurface` 实现；脱离 spike 依赖 | T16 | 1080×2400 单页光栅 P90 ≤30ms（Linux 代理）；指纹与 Phase 0 参考一致 |
| T18 | 阅读/排版服务 + 进度 | 章节打开→布局→分页→光栅事件流；进度保存/恢复（500ms 合并 + 退出 flush）；测试用 ViewModel 数据 | T04/T14/T17 | 20 万字连续阅读章节切换无泄漏；杀进程后进度恢复（CLI/集成测试） |

### W5：Android 壳与 G2a 冒烟

| ID | 任务 | 产出 / 关键文件 | 依赖 | 完成定义（DoD） |
|---|---|---|---|---|
| T19 | Android Slint 壳（1a 最小，Android 优先） | 基于 `spikes/s1-slint-android` 升级为 `apps/android`（或 `apps/mobile` + Android 构建脚本）：书架 / 阅读 / 搜索 / 书源导入 / 设置最小页；复用 S1 安全区/输入法/返回手势修复与 S3 基准；ViewModel 纯数据 | T05/T14/T18 | K40 可运行；阅读页完整、搜索输入法可弹出、返回手势按 S1 规则工作；主链路无阻断缺陷 |
| T20 | Android 构建与 alpha APK | `apps/android` 构建脚本（cargo-apk2 + NDK r30 + JDK 17 + debug 签名，沿用 Phase 0 流水线）；产物放入 `dist/`；版本号/署名/NOTICE | T19 | K40 覆盖安装/新装启动成功；APK 体积记录（目标 ≤25MB）；构建步骤写入 RUNBOOK 初稿 |
| T21 | 50 源冒烟与 G2a 评审（Android 真机 + Linux CLI） | `docs/test/XY-TEST-001` 冒烟脚本/模板 + 报告；Linux CLI 跑 50 源离线/在线五链路，K40 APK 做导入/搜索/阅读主链路人工复核并截图；评审记录 | T20 | 50 源五链路报告产出；失败逐源归因（站点侧单列）；K40 主链路截图回传；G2a 结论写入索引 |

## 4. 周末检查点

| 周末 | 检查内容 | 不通过处置 |
|---|---|---|
| W1 | workspace/domain/storage/导入可用；`cargo test` 全绿 | 缩减非关键字段，优先保 5 链路表结构 |
| W2 | 规则 19 项等价用例 + JS 宿主池 + 网络 stub 全过 | 先完成 STATIC/JS/ENCODING 主路径，C3 明确不做 |
| W3 | 3 个 fixture 源五链路端到端 + 失败归因 | 砍发现/多源并行等非阻断项，保搜索/详情/目录/正文 |
| W4 | TXT 100MB、排版 25 黄金用例、光栅达标 | 降低 UI 视觉打磨优先级，保阅读主链路 |
| W5 | Android 壳 + alpha APK + 50 源冒烟 | 若 Slint Android 新页面遇阻断，先保留 S1 壳挂接核心只读页（搜索/阅读）保主链路；Windows 不进 1a |

## 5. 风险与缓解

| 风险 | 影响 | 缓解 |
|---|---|---|
| 当前执行环境无 adb，真机验收依赖用户回传 | 影响 K40 截图/安装验证 | 延续 Phase 0 模式：每轮只发一个 APK + 清单，用户一次安装回传；核心逻辑优先用 Linux 单测/CLI 冒烟覆盖 |
| Android 交叉编译依赖受阻（rusqlite/rquickjs/reqwest） | 阻塞 T04/T06/T08 | W1 起持续跑 `cargo check --target aarch64-linux-android`；HTTP 用 rustls、SQLite bundled、rquickjs 编译参数沿用 S2 spike 验证配置 |
| Slint Android 新页面输入/返回/软键盘回归 | 影响阅读/搜索可用性 | 复用 S1 已通过的 FocusScope 返回拦截、IME 重试、`adjustResize`、安全区与浅色 Palette；T19 首日先做回归冒烟 |
| S2 harness 代码迁入 `xy-rule/xy-js` 回归 | 规则行为漂移 | 以 S2 19 项 selftest 与用户库离线回放为回归门禁；先搬后改 |
| 公网书源站点不稳定 | 50 源冒烟受干扰 | 冒烟分层：离线 fixtures 必过；公网源失败按站点侧归因；核心是引擎可解释失败 |
| 手机屏幕/字体与 Linux 基准差异 | 排版/指纹不一致 | 复用 Phase 0 `XingYueDeviceSans.otf`（K40 v2 已验证指纹一致）与 vello_cpu 0.75x 备选；每周跑 `cargo test -p xy-text` 与 Phase 0 黄金用例 |
| 范围膨胀（提前做 XY-IR/EPUB/WebView） | 拖慢 G2a | 按 §1 排除清单执行；新需求先入 backlog 待 G2a 后评审 |

## 6. 文档与产物

> 修订说明（v1.1，2026-12-22）：按用户「先以安卓端为主」，将 1a 交付目标从 Windows alpha 改为 Android alpha（K40），Windows 桌面壳移出 1a；任务 T02/T06/T19/T20/T21 与风险同步调整。

- 本阶段必需文档：XY-SPEC-001 v0.5（本步）、XY-SPEC-003 v0.5（本步）、XY-PLAN-004 v1.0（本步）；后续产出 XY-TEST-001 初稿（T21）、XY-RUNBOOK-001 初稿（T20）。
- 代码产物：`crates/xy-*`、`apps/android`（Android 优先）；Linux CLI 冒烟工具可选放 `tools/` 或 `crates/xy-cli`；Windows 桌面壳列入 1b backlog；不引入 AGPL 代码（`legado-rust-engine` 仅参考思想）。
- 变更记录：任何范围变化同步 `00-项目文档总索引.md` §3/§6 与 G2a 评审表。