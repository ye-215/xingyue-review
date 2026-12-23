# Phase 0 技术验证计划（Spike Plan）

| 项目 | 内容 |
|---|---|
| 文档编号 | XY-PLAN-001 |
| 版本 | v1.1（S0 反馈修订版） |
| 日期 | 2026-12-22 |
| 状态 | 已定稿（v1.1 修订项已确认；v1.0 评审通过） |
| 周期 | 15 个工作日（2–3 周，含缓冲） |
| 关联文档 | XY-DESIGN-001 §7.1 / §8 / §9；XY-PLAN-003 §2.2；XY-SPIKE-S0；XY-COMPAT-001 v0.2；XY-PLAN-002；XY-DOC-00 |
| v1.1 变更 | 按 S0 实测（XY-SPIKE-S0、XY-COMPAT-001 v0.2）修订 S2：① 语料配额 JSON/WEBVIEW 目标由 ≥25/≥20 下调为 ≥5/≥5（全量各仅 7 条，S2 所需 3/2 条可满足）；② S2-B 的 TOP20 名单锁定为 COMPAT-001 v0.2 §2.3 实测名单（含 7 个 AnalyzeRule 上下文方法与 4 个原 P2 方法），B 档 `importScript` 可后置；③ S2 最小实现范围补"上下文扩展"（`java` 按阶段绑定 AnalyzeRule / AnalyzeUrl，同名 `get` 分派）；④ S2 选源排除 `no_search_and_explore` 警告源（347 条）并给候选；⑤ S0 产出路径与实际工具对齐（`tools/cmd`、`tools/internal`，仅标准库），标注 S0 已完成 |
| 用法 | 每个 Spike 的通过标准都已量化。评审通过后即按本计划执行；任何阈值变更需按 PLAN-003 §3.4 走变更并记录 |

---

## 1. 验证目标与前置假设

Phase 0 不交付产品功能，只回答"这套架构能不能成立、代价多大"。所有工作围绕 6 个假设展开：

| 假设 | 内容 | 若被证伪的后果 | 对应 Spike |
|---|---|---|---|
| H1 | Slint 1.19.x 在目标 Android 真机上能承载"页图展示 + 手势翻页 + 输入法 + 生命周期"的阅读器交互，性能可接受 | Android UI 需改 Kotlin/Compose，Rust 核心经 JNI 复用；桌面 Slint 不变 | S1 |
| H2 | `rquickjs` + 自写宿主垫片能在 20 个真实书源上达到分层通过门槛，A 档 API 足够，WebView 回退通道可用 | 需扩兼容专项或调整 C2 承诺；极端情况启用 Rhino 边车（需 ADR） | S2 |
| H3 | 自研排版（Parley 整形 + 自写断行分页 + CPU 光栅）在双端达到首屏/翻页/内存预算，锚点稳定，跨端断行一致 | 降低首发目标（先滚动模式/减少字号档位）或追加 GPU 后端验证 | S3 |
| H4 | TXT/EPUB 最小解析可控，安全防护有效，`ebook-rs` 是否引入可下结论 | EPUB 延后至 Phase 2，MVP 只做 TXT；或改用现成解析库 | S4 |
| H5 | 性能基线可复现，且 Phase 0 原型读数与 1.0 目标之间的差距可归因、可收敛 | 调整并评审 1.0 目标值（记录 ADR），不是失败 | S5 |
| H6 | 构建链可行（cargo-ndk + Gradle、Windows、CI），Go 工具链能产出分层语料与 API 统计 | 提前暴露构建风险，换工具链或调整 CI | S0 |

---

## 2. 量化通过标准总表

> 所有耗时类指标：取 30 次样本，报告 P50 / P90；内存类取稳定态 5 分钟采样的峰值；涉计真机指标同时记录设备型号、系统版本、构建配置（release、LTO 状态）、commit 哈希。

| ID | 指标 | 通过阈值 | 测量方法 |
|---|---|---|---|
| **S1-A** | 真机可用性 | 至少 1 台中端 Android 真机（Android 12+，2021–2023 年机型，8GB RAM 档）；可选第二台低端机作为记录项 | 设备信息写入 S1 报告 |
| **S1-B** | 页图切换性能 | 预渲染命中时，手势抬起 → 新页图上屏端到端延迟 P95 ≤ 33ms；连续 50 次翻页无 ANR、无卡死、无撕裂 | 埋点时间戳；`perfetto` 抽查 |
| **S1-C** | 输入法 | 8 个用例全部通过：弹出、中文输入、删除、光标移动、收起、二次弹出、键盘弹出时列表可滚动、键盘打开时旋转屏幕 | 真机手工用例表 |
| **S1-D** | 生命周期 | 切后台/回前台 20 次位置不丢；旋转 5 次状态保持；进程被杀后重开恢复到最近进度；分屏/小窗（设备支持时）可恢复 | 用例执行记录 |
| **S1-E** | 返回与手势 | 5 个用例全部通过：返回手势不退出阅读页；有浮层时先关浮层；书架页返回退出；预测性返回预览正常（Android 13+）；侧边返回不误触翻页 | 真机手工用例表 |
| **S1-F** | 原型启动与内存（记录项，软门槛） | 冷启动到首帧 ≤ 1.5s；原型 PSS ≤ 80MB | `am start -W`；`adb shell dumpsys meminfo` |
| **S1-G** | 原型包体（记录项，软门槛） | arm64 release APK ≤ 15MB | 构建产物 |
| **S2-A** | 语料分层通过数 | 20 源（5 STATIC + 8 JS + 3 JSON + 1 ENCODING + 2 WEBVIEW + 1 LOGIN）：纯静态规则 5 源 ≥ 5/5 通过；非 WebView JS/JSON/编码源 12 源 ≥ 10/12 通过；WebView 依赖源 2 源 ≥ 1/2（Android 回退通道，Windows 只记录）；登录/Cookie 源 1 源通过。**v1.1 注**：语料配额目标 JSON/WEBVIEW 下调为各 ≥5（S0 全量各 7 条）；20 源构成不变 | 每源执行"搜索 → 详情 → 目录 → 正文前 3 段"，对照原版 Legado 结果人工判定 |
| **S2-B** | API 覆盖 | A 档 API（67 项；全清单 92 项 = A 67 / B 18 / C 7，见 `docs/compat/api-list.json`）实现率 100%；S0 统计出的 TOP20 高频 `java.*` 方法可用率 20/20（名单 = XY-COMPAT-001 v0.2 §2.3：`ajax`、`put`、`get`、`getString`、`timeFormat`、`log`、`getElements`、`base64Decode`、`md5Encode`、`aesBase64DecodeToString`、`setContent`、`getElement`、`encodeURI`、`getStringList`、`base64DecodeToByteArray`、`base64Encode`、`toast`、`post`、`refreshTocUrl`、`toNumChapter`）；B 档清单实现率 ≥ 80%（`importScript` S0 语料 0 源，可后置验证） | 清单逐项勾选 + 单测 |
| **S2-C** | 配额与取消 | 死循环脚本 ≤ 3s 被中断；内存炸弹脚本被内存上限拒绝且宿主存活；取消任务 ≤ 200ms 生效；连续 20 次执行后宿主进程 RSS 增长 ≤ 10% | 自动化用例 |
| **S2-D** | 宿主开销 | 空脚本启动+执行 ≤ 5ms；典型 `java.ajax` 脚本除网络外的宿主开销 ≤ 10ms（桌面参考机） | criterion 微基准 |
| **S2-E** | 失败可解释性 | 20 个失败样本（人为构造 + 真实失败）100% 能返回：失败阶段、脚本行号或规则原文、堆栈、原始响应摘要（前 2KB） | 用例检查输出结构 |
| **S3-A** | 排版正确性 | 20 条以上黄金用例全部通过：避头尾（行首不出现 `，。、；：？！）】》」』〉…—～`，行尾不出现 `（【《「『〈`）、标点挤压、两端对齐、首行缩进 2em、段距不跨页、标题不孤行；换字号/行距后锚点命中字符偏移，误差 0 字符（容差 ≤ 1 段） | `xy-text` 黄金用例（输入文本 + 参数 → 期望断行/分页）逐条断言 |
| **S3-B** | 首屏排版耗时 | 3000 字章节：Windows 参考机 ≤ 150ms；中端 Android ≤ 250ms（从拿到文本到 PageScene 就绪，不含 IO 与光栅） | 埋点 span；criterion + 真机 |
| **S3-C** | 单页光栅耗时 | 1080×2400 文字页：Windows ≤ 15ms；Android ≤ 30ms；预取下一页不与当前页竞争导致掉帧 | 渲染线程埋点，30 次取 P90 |
| **S3-D** | 长文内存 | 20 万字章节连续阅读 10 分钟：布局+页缓存增量 ≤ 60MB；无 OOM；每 100 页内存增长 ≤ 2MB | `dumpsys meminfo` / Windows 工作集采样 |
| **S3-E** | 跨端一致性 | 使用同一内置测试字体、同一参数时，Windows 与 Android 的断行点与每页字符区间 100% 一致 | 对比两端导出的 PageIndex JSON |
| **S3-F** | 后端选型 | `tiny-skia + swash` 与 `vello_cpu` 各做 1 天原型对比，按 S3-C、API 稳定性、内存、许可四项给出结论并写入 ADR-0005 | 对比记录 + ADR |
| **S4-A** | TXT | 20 个样本解码正确 20/20；有章节标记的样本分章正确率 ≥ 95%（对照人工标注）；100MB 文件打开到目录：桌面 ≤ 2s、中端 Android ≤ 3s；索引内存增量 ≤ 20MB | 样本集自动化 + 人工标注对照 |
| **S4-B** | EPUB | 10 个样本：9 个正常可读；1 个非法包被明确拒绝并给出原因；书名/作者/目录数/spine 顺序 10/10 正确；zip 炸弹与路径穿越样本 100% 拦截且不崩溃 | 样本集自动化 |
| **S4-C** | 解析路线决策 | 给出 `ebook-rs` 引入/不引入的结论与理由，写入 ADR（EPUB 解析路线） | ADR |
| **S5-A** | 基线完整性 | 产出基线报告：覆盖设计 §7.1 全部 8 项指标，每项含 P50/P90 或峰值、设备信息、commit、复现脚本；30 次采样 | `docs/plan/spike-reports/S5-baseline.md` |
| **S5-B** | 差距归因 | 原型读数与 1.0 目标的每一项差距都有归因与优化方向（至少给出 3 项主要差距的行动项、负责人、截止日） | S5 报告 |
| **S5-C** | 评审完成 | G1 评审表逐项填写，结论明确（通过 / 带条件通过 / 不通过） | XY-DOC-00 §5 记录 |

**总判定规则（G1）**：S1、S3、S4、S5 必须通过；S2 必须达到 S2-A 分层阈值且 S2-B 的 A 档与 TOP20 为 100%。带条件通过只允许针对软门槛（S1-F/G、S2-D）或 S2 的单项缺口，且必须满足：有量化数据、有缓解计划、有截止日，并记入评审记录。任何硬门槛不通过 → 启动 §6 对应退路，不得带病进入 Phase 1。

---

## 3. 各 Spike 的最小实现范围（做什么 / 不做什么）

### S1 · Slint Android 真机原型

- **做**：一个最小 Slint 应用（3 个页面：书架占位、以 `slint::Image` 展示 1080×2400 测试页图的阅读页、含输入框的搜索页）；手势左/中/右点击分区与左右滑动；页面图双缓冲切换；返回键与预测性返回处理；横竖屏与分屏的配置变更处理；`am start -W` 与 PSS 采样脚本。
- **不做**：真实排版与文字绘制（S3 负责）、数据库、书源逻辑、MD3 全套组件、发布签名。
- **产出**：`spikes/s1-slint-android/` 原型 + `spike-reports/S1.md`（含 8+5 用例表、性能数据、问题清单）。

### S2 · JS 宿主 20 源验证

- **做**：Rust CLI harness：读入书源 JSON + 目标（搜索词/书 URL）→ 最小规则求值（默认规则的 `class./id./tag./text/textNodes/href/src/ownText/html` 与索引、`!` 排除、`%` 末项；`@js` 与 `<js>` 直出；`@json` 简单路径）→ `rquickjs` 运行时池（超时/内存/中断）→ A 档 API 实现 + TOP20 高频方法 → `java.ajax/ajaxAll/connect` 同步桥 → 文件缓存 API（仅沙箱）→ WebView 回退接口（Android 真机走 Kotlin WebView 壳；Windows 走 WebView2）。
- **上下文扩展（v1.1，按 COMPAT-001 §3.8）**：`java` 按阶段注入——规则求值时绑定 `AnalyzeRule` 上下文（`put`、`getString`、`getElements`、`getElement`、`getStringList`、`setContent`、`refreshTocUrl`、`get`），`searchUrl`/`exploreUrl` 求值时绑定 `AnalyzeUrl` 上下文（`put`/`get`）；同名 `get` 按参数形态分派（1 参取变量、2 参 HTTP）。
- **不做**：完整 `@css` / `@xpath`、图片解密、TTF 反爬、账号登录 UI、书源编辑器。
- **语料（v1.1）**：从 S0 快照 `20261222-200` 中按 S2-A 分层取 20 源（5 STATIC + 8 JS + 3 JSON + 1 ENCODING + 2 WEBVIEW + 1 LOGIN）；**配额目标**：JSON、WEBVIEW 各 ≥5（S0 全量各 7 条，原 ≥25/≥20 不可达，对应快照 `shortfalls` JSON 18 / WEBVIEW 13）；**排除 `no_search_and_explore` 警告源（347 条）**；候选参考：WEBVIEW——SRC-4350、SRC-1946、SRC-0291，Rhino——SRC-4451。记录其 URL、类型、用到的 API 与语法特征；随报告一并提交清单。
- **产出**：`spikes/s2-js-host/` + `spike-reports/S2.md`（20 源结果表、API 覆盖表、失败归因、配额用例结果）。

### S3 · 排版纵向切片

- **做**：`xy-text` 最小实现（Block 模型：段落/标题/图片/分隔线；样式：字号、行高、段距、缩进、对齐、字距；Parley 整形 + UAX #14 断行 + 避头尾 + 标点挤压 + 两端对齐 + 分块分页 + 锚点映射）；`xy-render` CPU 后端两选一对比；Slint 页图显示（桌面与 S1 原型复用）；黄金用例 20 条；跨端一致性导出（PageIndex JSON）。
- **不做**：EPUB HTML/CSS 解析、选区与笔记、翻页动画、表格/脚注/竖排、内联图片环绕。
- **产出**：`crates/xy-text` 初版 + `spikes/s3-render` 对比原型 + `spike-reports/S3.md` + `XY-SPEC-002` 草案（规则表 + 黄金用例）。

### S4 · 本地书解析可行性

- **做**：TXT：编码检测（BOM 识别 / UTF-8 校验 / GB18030 / Big5 兜底）、章节切分（内置规则 + 自定义正则）、100MB 文件分块索引与按需读取；EPUB：zip 容器 → `container.xml` → OPF → 元数据/封面/manifest/spine → NCX/Nav 目录 → XHTML 抽文本；安全防护（解压大小与条目上限、路径规范化、实体禁用）；`ebook-rs` 评估（跑同一套样本，比较覆盖度/依赖/许可/维护度）。
- **不做**：图片与 CSS 渲染、插图排版、CFI、MOBI/AZW3/FB2/PDF。
- **样本集**：TXT 20 个（编码 UTF-8 / UTF-8 BOM / UTF-16LE / GB18030 / Big5 / 无 BOM / 100MB 大文件 / 无章节标记等）；EPUB 10 个（EPUB2、EPUB3、纯文字、图文、NCX、Nav、中文 CSS 多样、1 个故意非法包）。均为公共领域或自制文件，随仓库 `assets/testdata/` 提交（大文件用生成脚本）。
- **产出**：`spikes/s4-local-books/` + `spike-reports/S4.md` + ADR（EPUB 解析路线）。

### S0 · Go 工具链与语料 v0（最先启动，供 S2 用）

- **做**：语料采集/抽样 CLI：读取公开可获取的书源清单（遵循来源站点规则，限速、不绕过任何访问控制），按"纯静态 / 含 JS / 含 `java.webView` 或 `startBrowser` / 是否依赖登录 / 编码特征 / JSON API"打标并分层抽样 ≥200 条，输出快照（文件 + 哈希 + manifest）；静态兼容扫描器 v0：提取 `java.*` 调用频次、Rhino 扩展语法命中、脚本长度，输出 JSON 与 Markdown 报告。
- **不做**：差分回归器、批量校验器的完整版（归 PLAN-002 后续迭代）；不把语料库提交进仓库（只提交快照清单与哈希）。
- **产出**：`tools/cmd/corpus/`、`tools/cmd/compat-scan/`（实现位于 `tools/internal/corpus/`、`tools/internal/scan/`，仅 Go 标准库）、语料快照 v0（≥200 条）、API 频次表（回填 `XY-COMPAT-001` v0.2 的优先级与上下文方法）。**状态：已完成（2026-12-22，见 XY-SPIKE-S0，验收 PASS）。**

---

## 4. 设备、环境与工具清单

| 项 | 要求 | 备注 |
|---|---|---|
| Android 真机 | 1 台中端机（Android 12+，2021–2023 年，8GB RAM 档） | 记入 S1 报告；低端机可选 |
| Windows 参考机 | 一台目标下限机器（4 核 CPU / 8GB RAM / 集显，2019–2021 年档）或等效限频环境 | 用于 S3/S5；不可得时在报告注明模拟方式 |
| Android 工具链 | Android Studio 稳定版、JDK 17、最新稳定 NDK、`cargo-ndk`、`adb`、`perfetto` | 版本记录在 S1 报告 |
| 桌面工具链 | Rust stable（记录版本）、MSVC 工具链、`cargo` | Cargo.lock 提交 |
| 关键库版本 | Slint 1.19.x、rquickjs 0.15、Parley/HarfRust、tiny-skia、swash、vello_cpu（对比用）、zip、quick-xml、unicode-linebreak 类 | 以 Phase 0 启动时最新稳定版为准并锁定 |
| 工具侧 | Go 稳定版（S0 工具） | 不进入 App 产物 |
| 测量 | 埋点 span + criterion；Android `am start -W`、`dumpsys meminfo`、`gfxinfo`、`perfetto`；Windows 用 `GetProcessMemoryInfo` 采样脚本 | 所有原始数据随报告提交 |
| 测试字体 | 1 套 OFL 许可的中文字体（用于 S3 跨端一致性对比与黄金用例） | 许可证随仓库保存 |

**报告模板（每个 Spike 一份，放 `docs/plan/spike-reports/`）**：结论（通过/带条件/不通过）→ 验证问题 → 实现范围与耗时 → 用例表（通过/失败）→ 指标表（P50/P90/峰值 + 设备）→ 与阈值的对照 → 发现的问题与归因 → 对设计文档的修改建议 → 附件（日志、截图、脚本）。

---

## 5. 日程安排（15 个工作日）

假设为单人开发；若多人协作，S1 与 S3/S4 可并行，周期可压到约 2 周。

| 工作日 | S0 工具链 | S1 Slint 安卓 | S2 JS 宿主 | S3 排版切片 | S4 本地书 | S5 |
|---|---|---|---|---|---|---|
| D1–D2 | 语料采集 + 打标开始 | 环境搭建、最小 Slint 应用上真机 | harness 骨架 | Block 模型 + Parley 接通 | 样本集准备 | — |
| D3–D5 | 快照 v0（≥200）+ API 频次表交付 | 页图/手势/输入法/生命周期用例跑完 | 最小规则 + A 档 API 前 10 个 | 断行 + 避头尾 + 分页 v0 | TXT 编码 + 分章 | — |
| D6–D7 | 扫描报告定稿；回填 COMPAT v0.1 | 补测、出结论（D7 关单） | 20 源初跑；补齐 API | 黄金用例 10 条 | TXT 大文件 + 性能 | — |
| D8–D10 | — | — | 20 源复跑、配额与取消用例、出结论（D10 关单） | 光栅接入 + CPU 后端对比 | EPUB 最小解析 | — |
| D11–D12 | — | — | — | 跨端一致 + 20 万字压测、出结论（D12 关单） | 安全样本 + 出结论（D12 关单） | — |
| D13–D14 | — | — | — | — | — | 汇总全部数据、写基线报告、填 G1 评审表 |
| D15 | — | — | — | — | — | G1 评审会 + 缓冲 |

**时间盒规则**：每个 Spike 到关单日必须给出"通过 / 带条件通过 / 不通过"之一，不得静默延期；若 D7 时 S1 或 S2 明显无法达标，立即冻结其余非关键 Spike、集中排查并在 D10 前召开退路评审。

---

## 6. Go / No-Go 评审表与退路

**G1 评审表（D15 填写，存入 XY-DOC-00 §5）**

| 项 | 结论（通过/带条件/不通过） | 关键数据 | 备注 |
|---|---|---|---|
| S1 Slint Android |  |  |  |
| S2 JS 宿主 20 源 |  |  |  |
| S3 排版切片 |  |  |  |
| S4 本地书解析 |  |  |  |
| S5 基线 |  |  |  |
| 总判定 |  |  |  |

**退路触发矩阵（任一硬门槛不通过即执行，并写 ADR）**

| 触发 | 退路 | 对计划的影响 |
|---|---|---|
| S1 不通过（输入法/生命周期/性能任一项硬门槛失败且 2 天内无法定位修复） | A：Android UI 改用 Kotlin + Jetpack Compose，Rust 核心经 JNI/UniFFI；桌面仍用 Slint | Phase 1 重新拆分为"核心 + 两端壳"，+1–2 周重规划 |
| S2 不通过（分层通过数不足或 API 覆盖不足） | B：设 1–2 周兼容专项，先补 TOP API 与失败归因；复评仍不达标 → 调整 C2 目标口径，或（最后手段）Android 提供 Rhino 兼容边车 | Phase 1 延长或调整对用户的兼容承诺；需 ADR |
| S3 不通过（首屏/光栅/内存） | C：先上滚动模式、收敛字号档位；或追加 1 周 GPU/`vello` 后端验证；或简化页面规格 | Phase 1 排版范围缩减；需 ADR |
| S4 不通过（EPUB） | D：MVP 仅保留 TXT，EPUB 移到 Phase 2；或引入 `ebook-rs` | Phase 1 范围调整 |
| S5 不通过（基线差距过大） | E：按实测重设 1.0 目标值（记录 ADR），不是失败 | 更新 DESIGN-001 §7.1 与 §1.4 |

---

## 7. Phase 0 自身风险与应对

| 风险 | 应对 |
|---|---|
| 目标真机/参考机不可得 | 阶段 0 先确认设备；不可得时用可获得的设备并如实标注，结论按"待补测"处理，不得用模拟数据冒充真机数据 |
| 工具链阻塞（NDK/Slint/rquickjs 编译失败） | 每个 Spike 第一天先打通"最小构建 + 上机/运行"，问题当天记录；准备 1 天缓冲 |
| 语料获取受限或涉合规 | 只使用公开可获取的清单，遵守来源站点规则（限速、不绕过访问控制、不抓取受保护内容）；只入库清单与统计，不随仓库分发书源内容 |
| 单人并行过载 | 优先级固定：S1 ＞ S2 ＞ S3 ＞ S4 ＞ S0 首切；S0 只需在 D5 交出快照与频次表 |
| Spike 代码被直接当生产代码 | 原型放 `spikes/`，不追求生产质量；进入主干前必须按正式规格重写并评审 |
| 阈值定得不合理 | 本计划阈值在评审时一次性锁定；执行中只允许按 §6 退路流程调整并记录，不临时改口径 |

---

## 8. 交付物清单

| 交付物 | 位置 | 验收 |
|---|---|---|
| S0 工具与语料快照 v0（≥200 条，哈希 + manifest） | `tools/cmd/{corpus,compat-scan}/`、`tools/internal/{corpus,scan}/`、`docs/compat/corpus/20261222-200/` | ✅ 已完成（XY-SPIKE-S0）：可复现采样（seed 20261222，`valid: true`）；扫描 0.06 s；扫描报告可读 |
| S1 原型与报告 | `spikes/s1-slint-android/`、`docs/plan/spike-reports/S1.md` | 用例表 + 性能数据齐全 |
| S2 原型与报告 | `spikes/s2-js-host/`、`docs/plan/spike-reports/S2.md` | 20 源结果表 + API 覆盖表 |
| S3 切片、对比原型与报告 | `crates/xy-text/`（初版）、`spikes/s3-render/`、`docs/plan/spike-reports/S3.md` | 黄金用例 20 条 + 跨端一致性证据 |
| S4 原型与报告 | `spikes/s4-local-books/`、`docs/plan/spike-reports/S4.md`、`assets/testdata/` | 样本集结果 + 安全样本结果 |
| S5 基线报告 | `docs/plan/spike-reports/S5-baseline.md` | 覆盖 §7.1 全部指标 + 差距归因 |
| 更新文档 | `XY-DESIGN-001` §7.1；`XY-COMPAT-001` v0.2（API 全清单 92 项 = A 67 / B 18 / C 7 + 频次 TOP20 + §3.8 上下文语义；S2 后升 v0.3）；`XY-SPEC-002` 草案；`XY-ADR`（Slint、JS 引擎/垫片、渲染后端、EPUB 路线）；`XY-DOC-00` §5/§6 | 与代码一致 |
| G1 评审表 | `XY-DOC-00` §5 | 结论明确，退路（如有）已记录 |

---

## 9. 变更记录

| 日期 | 版本 | 变更内容 | 变更人 |
|---|---|---|---|
| 2026-12-22 | v1.0 | 初版：6 个假设、S0–S5 量化通过标准、最小实现范围、设备清单、15 日日程、G1 评审表与退路矩阵、Phase 0 风险、交付物清单 | 项目负责人 |
| 2026-12-22 | v1.1 | 按 S0 反馈修订（已确认）：S2 语料配额 JSON/WEBVIEW ≥25/≥20 → ≥5/≥5；S2-B 锁定 TOP20 实测名单（4 个原 P2 方法进入必测）与 A 档 67 项（全清单 92 项），`importScript` 可后置；S2 最小实现补上下文扩展（AnalyzeRule / AnalyzeUrl）与同名 `get` 分派；选源排除 `no_search_and_explore` 并给候选；S0 产出路径对齐实际 tools 结构并标注已完成 | 项目负责人 |