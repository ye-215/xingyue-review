# 星阅 · 项目文档总索引（文档管理台账）

| 项目 | 内容 |
|---|---|
| 文档编号 | XY-DOC-00 |
| 版本 | v1.43 |
| 当前阶段 | **Phase 1a 完成 · G2a 带条件通过 → Phase 1b 进行中（T22 🟡 已实现，Alpha.2 待 K40 确认；下一任务 T23）**：核心 11 个 crate 已落地，`cargo test --workspace` **131 通过 / 0 失败**；`apps/android` 主机测试 **11 通过**；T22 完成暖纸/MD3 Token、新五页签（书架/发现/订阅/设置/首页）、阅读独立全屏、`show_home` 持久化与隐藏回退；Alpha.2 APK `dist/星阅Alpha-v0.1.0-alpha.2-arm64.apk`（20.87 MiB，sha256 `ddb3dc2e…`）；T21 50 源 PASS 18 / PARTIAL 11 / FAIL 21；G2a 条件：K40 完整手工复核补录、23 条引擎缺口进 1b backlog |

| 建立日期 | 2026-12-22 |
| 维护方式 | 每次文档新增、定稿、改版或废弃时同步更新本台账 |
| 主设计文档 | 《星阅跨平台阅读器-项目设计文档-v2.2.md》（XY-DESIGN-001） |

---

## 0. 当前状态速览（2026-12-23，v1.43）

- **当前阶段**：**Phase 1a 完成，G2a 带条件通过；Phase 1b 进行中——T22 🟡 已实现/Alpha.2 待 K40 确认，下一任务 T23 书架**。核心 11 个 crate 已落地，`cargo test --workspace` **131 通过 / 0 失败**；`apps/android` 主机测试 **11 通过**；用户 2026-12-23 已确认 Alpha.1 安装/启动/图标/版本正常。
- **T22 关键产出**：`apps/android/ui/tokens.slint`（暖纸/MD3 Token：primary `#355685`、surface `#F7F4EE` 等）；`ui/app.slint` 新五页签（书架/发现/订阅/设置/首页，首页可隐藏）、阅读页独立全屏不占页签、发现/订阅/首页占位、设置含显示首页开关/主题/T27 前书源与搜索入口；`app_core::NavState{tab, reader_open, show_home}` 与 `ui_show_home` 持久化、隐藏回退；版本 `0.1.0-alpha.2`，构建 `dist/星阅Alpha-v0.1.0-alpha.2-arm64.apk`（21,882,266 字节 / 20.87 MiB，sha256 `ddb3dc2ec3da5164fea9a2d541bd4119652631183e827b2cb1981c43e072292d`）；真机清单 `apps/android/PHASE1B-T22-DEVICE-CHECKLIST.md`。
- **T20 关键产出**：`apps/android/scripts/build-alpha.sh`、版本 `0.1.0-alpha.1`、图标资源 `apps/android/res/`、`NOTICE` 发行物说明、`dist/星阅Alpha-v0.1.0-alpha.1-arm64.apk`（21,833,114 字节 / 20.82 MiB，sha256 `3346c086…`，apksigner 校验通过）；`docs/runbook/XY-RUNBOOK-001 v0.1`。
- **T21 关键产出**：`tools/t21_smoke.py`；固定种子 `20261223` 从 S2 v3 可达 399 源分层抽 50（JS 26 / STATIC 17 / ENCODING 7）；实测 **PASS 18 / PARTIAL 11 / FAIL 21（36.0%）**，搜索 29、详情 25、目录 19、正文 18；发现配置 34 源中 PASS 20；失败归因**引擎/规则 23、站点 9、网络 0**。修复：AnalyzeUrl `@js:`/相对 URL、`@put` 多变量/`@get` 直取、CSS 多索引/`:contains`/多 class。报告 `XY-TEST-002 v1.0`，原始数据 `corpus/reports/t21/final2/`。
- **UI 原型（已定稿）**：`docs/design/ui-prototype-phase1b.html` **v0.7**（commit `551be2a`）；阅读页窄屏空白修复已提交 `a2fe3ee` 并重新发布；12 屏看板 `assets/design/ui-prototype-phase1b-board.png`；1b 按 T22–T28 落地五页签新壳。
- **UI 规范**：`XY-DESIGN-002` v0.2（已定稿），对齐原型 v0.7：暖纸色系 Token、五页签 IA（首页第 5 页可隐藏）、12 屏规格、阅读页三主题、验收清单。
- **范围确认**：**RSS/Atom 订阅、阅读统计进 1.0**（设计文档 v2.2 G7；PLAN-003 v1.3、PLAN-004 v1.5 同步）；WebDAV 是否随 1.0 待拍板（暂 Phase 3）；XY-IR 待定；EPUB 属 Phase 2；WebView/TTF/非对称签名/RAR 为 C3。
- **文档现状**：设计 v2.2、UI 规范 v0.2、PLAN-003 v1.3、**PLAN-004 v1.5**、SPEC-001 v0.6、**OVERVIEW-001 v1.3**、RUNBOOK-001 v0.1、**TEST-001 v0.2**、**TEST-002 v1.0**；待创建 XY-SPEC-004、XY-GUIDE-001/002。
- **G2a 结论**：**带条件通过**。条件：① 1b 首轮真机回归补录 K40 阅读/搜索/进度恢复/返回手势截图；② 23 条引擎缺口进 1b backlog，G2 前收敛；③ 不新增 1a 范围外功能。
- **下一步**：先让用户按 `PHASE1B-T22-DEVICE-CHECKLIST.md` 在 K40 确认 Alpha.2（五页签顺序、隐藏首页回退、深/浅色、阅读/搜索/导入回归，并补录 G2a 手工复核）→ T22 转 ✅ → **T23 书架列表/网格与 ⋮ 菜单** → T24 发现/分类书单 → T25 订阅 → T26 首页/统计 → T27 设置/书源/搜索/详情 → T28 阅读页与三主题。
- **流程主线**：阶段 0 ✅ → Phase 0 ✅（G1）→ **Phase 1a ✅（G2a 带条件通过）** → **Phase 1b 🟡 进行中：T22 待确认（G2）** → Phase 2（G3：1.0）→ Phase 3（G4）→ Phase 4。
- **已验证基线**：S0–S4 ✅；S5 v4 短时探针基线（30 分钟复测延后）；根 workspace **131**；apps/android 主机 11；Alpha.2 APK 20.87 MiB；T21 50 源 18 PASS。

### 0.1 Phase 1 任务进度（XY-PLAN-004 v1.5，T01–T21 完成；1b T22 🟡 待 K40 确认，T23–T28 待开始）

| 周 | 任务 | 状态 | 落地摘要 |
|---|---|---|---|
| W1 | T01 规范冻结 | ✅ | XY-PLAN-004 v1.5、XY-SPEC-001 v0.6 为现行（XY-SPEC-003 现行 v1.2）；旧版已被替代 |
| W1 | T02 workspace 与 crate 骨架 | 🔶 部分 | 已有 `xy-domain/storage/net/rule/js/source/text/cli/local/render/reader`；`xy-library` 待书架/导入阶段按需再建（T18 阅读服务由 `xy-reader` 承接） |
| W1 | T03–T05 领域/存储/错误与取消 | ✅ | 8 + 5 测试；SQLite 全表、WAL、FTS5、书源导入导出 |
| W2 | T06–T09 网络/规则/JS | ✅ | 8 + 2 + 6 测试；S2 selftest 等价、离线 fixture、脚本取消/内存上限 |
| W2–W3 | T10–T12 阶段基座与搜索/发现/详情/目录 | ✅ | `StageContext`、`AnalyzeUrl`、清洗；`SourceEngine` 搜索/发现+回退、详情、目录分页；T11 并发限流在 T14 补齐 |
| W3 | T13 正文链路与缓存 | ✅ | `SourceEngine::content`：title/content/nextContentUrl 多页拼接（上限 10）、章节 options 透传、清洗+50 字阈值；`ContentCache`/`MemoryContentCache` 命中不重复请求；4 项新测试 |
| W3 | T14 编排器与替换净化 | ✅ | `search_batch` 单/多源并发（默认 4）、单源 30s 超时、父取消传播、按源顺序合并按 `book_url` 去重；`search_keys` 拆分关键词/发现回退；`replaceRegex`（`##`/JS）与全局替换规则（正则/字面量、标题/正文/全部）；`xy-cli` 6 命令 + 离线回放 manifest；`xy-source` 29 测试、`xy-cli` 2 测试；S2 SRC-0272 录制页离线 5 链路回放通过；T15 轮复查修正「已超时源迟到结果覆盖超时报告」竞态并补回归测试（`xy-source` 30 测试） |
| W4 | T15 `xy-local` 迁入 TXT | ✅ | 新增 `crates/xy-local`（15 测试）：编码检测 BOM/UTF-8/GB18030/Big5、内置+自定义目录规则分章（非法规则返回 `Rule` 不 panic）、2MiB 流式阈值、64KiB 有界分块扫描（UTF-8 跨块校验、超长行跳过、标题跨块识别）、按需区间读取（换行规范化、256MiB 上限）；`LocalParser`/`LocalDocument` 统一入口，`EpubParser` 接口占位返回 `Unsupported`；S4 黄金样本 TXT 19/19 解码 SHA 一致、69/69 分章一致，Linux release 100MB 流式索引 394.3ms / 1200 章；`aarch64-linux-android` check 通过 |
| W4 | T16 `xy-text` 迁移与锚点 | ✅ | `LayoutOptions` 链式基本设置（字号/行距/字体/viewport/margins/alignment）与 `validate`；`LayoutEngine::try_layout`、`layout_chapter`、`with_family` 单字体族注册覆盖、`LayoutError::InvalidOptions`；`ChapterDoc::char_len/plain_text/anchor_for_char_offset/char_offset_for_anchor` 全偏移往返；`LayoutResult::locate_char_offset/locate_anchor` + `AnchorLocation`/`LineLocation`（块末/章末/空文档/非文本块、换字号与行距后恢复到正确页/行）；黄金 G01–G25 25/25 + `anchors.rs` 5/5；`aarch64-linux-android` check 通过 |
| W4 | T17 `xy-render` 光栅与页面缓存 | ✅ | 新增 `crates/xy-render`（10 测试）：`vello_cpu` 0.5 消费 `PageScene` → RGBA8 `PageFrame`，复用 `RenderContext`/`Resources`/`Pixmap`；`RenderTheme` paper/sepia/dark（默认与 Phase 0/S3 配色逐像素一致）；`PageCache` 40MiB LRU（场景+主题+页码键、超容量不缓存）+ `get_or_render`；`CpuReaderSurface` 实现 `xy_domain::ReaderSurface`；布局指纹 `e7b294a6…` 与 S3 第 1/2 页像素 SHA-256 一致；Linux release 1080×2400 P50 3.74ms/P90 3.79ms（≤30ms）；`aarch64-linux-android` check 通过；无 Slint/无 spike 依赖 |
| W4 | T18 阅读/排版服务与进度 | ✅ | 新增 `crates/xy-reader`（12 测试）：`ReadingService` 章节打开→`xy-text` 布局分页→`xy-render` 光栅事件流（`ChapterOpened`/`PageRendered`）、`LocalBookSource`（TXT 入库 + 0 章「正文」兜底）与 `MemoryBook`、`ProgressManager` 500ms trailing debounce + 切章/`shutdown`/`Drop` flush、`MemoryProgressStore`/`Storage` 实现、`ReaderViewModel` fixture；SQLite 重启 `open_resumed`；20 万字（40 章×5000 字）切章 12MiB 缓存始终 ≤1 页；`xy-cli read` 真实双进程进度恢复（+1 测试）；workspace 129 通过；`aarch64-linux-android` check（`xy-reader`/`xy-cli`）通过 |
| W5 | T19 Android Slint 壳（1a 最小，旧五页签；新版 UI 在 1b T22 起落地） | ✅ 用户确认 K40 可安装启动 | 新增 `apps/android`（独立 `[workspace]`，包名 `com.xingyue.reader`，应用名「星阅」）：5 页签（书架/阅读/搜索/书源/设置），真实接入 `xy-reader`/`xy-storage`/`xy-source`/`xy-js`/`xy-net`；首次生成示例 TXT 并入库、书架进度、`open_resumed`、真实 `PageFrame`→`slint::Image`、翻页/切章、500ms tick+切页/暂停/返回 flush；搜索 `search_batch` 后台线程 + `mpsc` 轮询；书源 JSON 导入计数；主题 paper/sepia/dark 持久化并重绘；S1 安全区/IME JNI 0-120-280ms 重试/返回状态机；`app_core` 8 + `UiContext`/页图 2 = 10 主机测试、clippy 通过、`aarch64-linux-android` check 通过、release APK 产出（`dist/星阅T19-shell.apk`，21,484,004 字节 / 20.5 MiB / sha256 `def54f88…`）；K40 真机清单 `apps/android/PHASE1A-T19-DEVICE-CHECKLIST.md` 待回传 |
| W5 | T20 Android 构建与 alpha APK | ✅ K40 安装/启动/图标/版本确认通过 | `apps/android/scripts/build-alpha.sh`；版本 `0.1.0-alpha.1`；`res/` 墨底白书自适应图标；`NOTICE` 补字体/发行物；`dist/星阅Alpha-v0.1.0-alpha.1-arm64.apk` 21,833,114 字节 / 20.82 MiB，sha256 `3346c086695bea846afc2df37dbaf8df610e41738570cb7b94c233f9159bfa0b`，versionCode 16777472，apksigner 校验通过；RUNBOOK-001 v0.1、TEST-001 v0.1；主机测试 10、clippy 通过 |
| W5 | T21 50 源冒烟与 G2a | ✅ 完成（G2a 带条件通过） | 固定种子 50 源（JS 26/STATIC 17/ENCODING 7）：PASS 18 / PARTIAL 11 / FAIL 21（36.0%）；搜索 29、详情 25、目录 19、正文 18；发现 34 源中 PASS 20；归因引擎 23 / 站点 9 / 网络 0；修复 AnalyzeUrl/CSS/@put/@get；`tools/t21_smoke.py`、`XY-TEST-002 v1.0`；K40 完整手工复核转 1b 首轮 |
| 1b | T22 UI Token 与导航壳 | 🟡 已实现，Alpha.2 待 K40 确认 | `ui/tokens.slint` 暖纸/MD3 Token；底栏 书架/发现/订阅/设置/首页；阅读页独立全屏；`show_home` 持久化与隐藏回退；发现/订阅/首页占位，设置暂留书源/搜索；主机测试 11；`dist/星阅Alpha-v0.1.0-alpha.2-arm64.apk` 21,882,266 字节 / 20.87 MiB，sha256 `ddb3dc2e…`；验收清单 `PHASE1B-T22-DEVICE-CHECKLIST.md` |
| 1b | T23–T28 UI 页面落地 | ⬜ 待开始（T22 确认后从 T23 起） | T23 书架；T24 发现/分类书单；T25 订阅；T26 首页/统计；T27 设置/书源/搜索/详情；T28 阅读页布局与三主题 |

### 0.2 文档体系现状

- **入口**：`00-项目文档总索引.md`（XY-DOC-00 v1.43）→ `docs/guide/XY-OVERVIEW-001_项目总览_架构流程与文档地图_v1.3.md`（总览）。
- **已定稿/生效**：XY-DOC-00 v1.43、XY-OVERVIEW-001 v1.3、XY-DESIGN-001 v2.2、XY-DESIGN-002 v0.2、XY-PLAN-001 v1.1、XY-PLAN-002 v1.1、XY-PLAN-003 v1.3、XY-ADR-0000 v1.2 及 ADR-0001/0002/0005/0006/0008/0009、S0–S4 报告；交互原型 v0.7（HTML + 看板 PNG）。
- **执行中/评审中（随实现同步）**：XY-PLAN-004 v1.5（1a 完成、G2a 带条件通过、T22 🟡 待 K40 确认）、XY-SPEC-001 v0.6、XY-SPEC-002 v0.2、XY-SPEC-003 v1.2、XY-COMPAT-001 v0.4、XY-RUNBOOK-001 v0.1、XY-TEST-001 v0.2。
- **报告**：XY-TEST-002 v1.0（T21 50 源冒烟与 G2a 评审，定稿）。
- **待定/备查**：XY-SPEC-005 v0.1（XY-IR，项目完成后实施）。
- **待创建**：XY-SPEC-004（功能需求与验收清单，1b 启动前）、XY-GUIDE-001（贡献者指南）、XY-GUIDE-002（用户帮助）。
- **本轮新增/升版（v1.43，T22）**：PLAN-004 v1.4→v1.5、OVERVIEW-001 v1.2→v1.3、索引 v1.42→v1.43；新增 `apps/android/ui/tokens.slint`、`PHASE1B-T22-DEVICE-CHECKLIST.md`、`dist/星阅Alpha-v0.1.0-alpha.2-arm64.apk`（+ `.sha256`/`.info.txt`）；`app.slint`/`app_core.rs`/`lib.rs` 改造并新增 `home_toggle_and_hidden_fallback` 等测试。

---

## 1. 用途与使用规则

这份台账是项目文档的**唯一入口**：查文档、看状态、认领待写文档、追溯变更都从这里开始。

1. **先登记，后撰写**：新文档先在 §3 台账中占一行（编号、名称、状态"计划中"），成稿后改为"评审中 / 已定稿"并填版本与日期。
2. **编号唯一**：文档编号一经分配不复用；废弃文档保留编号并在备注中说明去向。
3. **单一事实来源**：同一主题只保留一份现行文档；旧版本在"备注"中标注被哪个版本取代，不并行维护。
4. **改文档必记变更**：任何版本号变化都要在 §6 变更记录加一行。
5. **状态口径**：`计划中` → `起草中` → `评审中` → `已定稿`；被取代的标 `已废弃`。
6. **外部资料**：书源生态、竞品、技术参考等外部链接统一记在 XY-DESIGN-001 的附录 B，不在此重复维护。

---

## 2. 编号与存放规范

| 类别 | 编号前缀 | 存放目录（建议） | 说明 |
|---|---|---|---|
| 总索引 | `XY-DOC-00` | 项目根目录 | 本文件 |
| 顶层设计 | `XY-DESIGN-xxx` | `docs/design/` | 总体设计、子系统设计、UI 设计规范 |
| 计划与验证 | `XY-PLAN-xxx` | `docs/plan/` | Phase 0 验证计划、工具链规划、里程碑计划 |
| 验证简报 | `XY-SPIKE-Sxx` | `docs/plan/spike-reports/` | Phase 0 各假设（S0–S5）的验证简报，与 XY-PLAN-001 对应 |
| 兼容性契约 | `XY-COMPAT-xxx` | `docs/compat/` | JS 宿主 API 矩阵、规则用例集、兼容性报告 |
| 规格书 | `XY-SPEC-xxx` | `docs/spec/` | 数据模型、排版引擎规格、内部接口契约 |
| 架构决策 | `XY-ADR-xxxx` | `docs/adr/` | 一条决策一个文件，编号递增 |
| 测试与质量 | `XY-TEST-xxx` | `docs/test/` | 测试计划、周回归模板、验收清单 |
| 运维手册 | `XY-RUNBOOK-xxx` | `docs/runbook/` | 构建、发布、故障处置 |
| 用户/贡献文档 | `XY-GUIDE-xxx` | `docs/guide/` | 贡献者指南、用户帮助 |

- **文件命名**：`编号_文档名称_v主版本.次版本.md`（如 `XY-SPEC-002_排版引擎规格书_v1.0.md`）。
- **过渡说明（已结束）**：阶段 0 步骤 0.2 已执行——设计文档按评审结论升 v2.1 并归档到 `docs/design/`（v2.0 评审稿已被替代；现行版本为 `星阅跨平台阅读器-项目设计文档-v2.2.md`）；根目录只保留本索引与仓库级文件（`README.md`、`LICENSE`、`NOTICE`、`.gitignore`）；`docs/` 八个子目录已建齐，`assets/testdata/rules/` 与 `docs/plan/spike-reports/` 已预留。

---

## 3. 文档台账

### 3.1 已建立

| 编号 | 文档名称 | 文件 | 版本 | 状态 | 主要内容 | 关联设计章节 | 更新日期 |
|---|---|---|---|---|---|---|---|
| XY-DOC-00 | 星阅 · 项目文档总索引（文档管理台账） | `00-项目文档总索引.md` | v1.43 | 已定稿 | §0 当前状态速览（阶段门禁、1a 任务进度、文档体系）；§4 文档地图与当前工作入口；文档台账、编号规范、评审与门禁记录、变更记录 | 全文 | 2026-12-23 |
| XY-OVERVIEW-001 | 星阅 XingYue 项目总览：架构、流程与文档地图 | `docs/guide/XY-OVERVIEW-001_项目总览_架构流程与文档地图_v1.3.md` | v1.3 | 已定稿 | T22 回填：1b 启动、T22 🟡 Alpha.2 待 K40 确认、测试 131/Android 11、五页签/Token/阅读独立全屏/首页开关、下一步 T22 确认→T23；架构/流程/文档地图/9 项待拍板 | XY-DOC-00 v1.43；XY-DESIGN-001 v2.2；XY-DESIGN-002 v0.2；XY-PLAN-003 v1.3；XY-PLAN-004 v1.5；XY-TEST-001 v0.2；XY-TEST-002 v1.0 | 2026-12-23 |
| XY-DESIGN-001 | 星阅 · 跨平台开源阅读器 项目设计文档 | `docs/design/星阅跨平台阅读器-项目设计文档-v2.2.md` | v2.2 | 已定稿 | 定位与竞品、C0–C4 兼容契约、系统架构、核心子系统、MD3 体系、平台工程、性能/安全/许可、路线图、风险表；附录 A 术语 / B 参考来源 / C 文档约定。**v2.2 回填**：新增 G7，RSS/Atom 订阅与阅读统计进 1.0（删除 RSS 非目标、Phase 2 纳入、Phase 3 移除统计）；§5.1 阅读色板改纸张/暖米黄护眼/深色；§5.2 重写五页签 IA（首页第 5 页可隐藏、书架列表+继续阅读卡、发现手风琴+状态筛选、分类书单、订阅、统计详情）；§5.3 标注挖孔/音量键待定；§8 同步路线图与 WebDAV 待定；§3.2 增当前 crate 落地映射、§6.1 注当前仓库 | 全文 | 2026-12-23 |
| XY-DESIGN-002 | 星阅 · UI 视觉与交互规范（Android 优先） | `docs/design/XY-DESIGN-002_UI视觉与交互规范_v0.2.md` | v0.2 | 已定稿（对齐原型 v0.7；替代 v0.1） | 目的/范围与已确认决策；开源参考取舍；设计原则与五页签 IA（书架/发现/订阅/设置/首页，首页第 5 页可隐藏）；Token（`#355685` 暖纸色系、阅读三主题纸张/暖米黄 `#EADCC4`/深色）；组件清单；12 屏页面规格（书架列表/网格/⋮ 菜单、发现手风琴/8 项状态筛选、分类书单、订阅、首页/统计详情、阅读页满宽与浮层、阅读设置、搜索、详情、书源/设置）；触控/窗口/全屏/无障碍；Slint 落地映射；验收清单；待确认项；修订记录 | XY-DESIGN-001 v2.2 §5/§6；`docs/design/ui-prototype-phase1b.html` v0.7；`assets/design/ui-prototype-phase1b-board.png`；XY-PLAN-004 v1.3 §7 | 2026-12-23 |
| XY-PLAN-003 | 项目流程与文档地图 | `docs/plan/XY-PLAN-003_项目流程与文档地图_v1.3.md` | v1.3 | 已定稿 | 阶段 0–4 步骤/文档/门禁；Android 优先；**v1.3**：Phase 1b 加入 UI 原型 v0.7 落地、Phase 2 纳入 RSS/阅读统计、Phase 3 移除统计并标注 WebDAV 待定；§2.3 新增 1b-0；§3.1 增补 UI 原型先行流程与文档重构/审计流程；§4 矩阵加 XY-OVERVIEW-001；§5.1 记录本轮 6 项冲突处理 | XY-OVERVIEW-001 v1.1；XY-DESIGN-001 v2.2 §8；XY-PLAN-004 v1.2 | 2026-12-23 |
| XY-PLAN-001 | Phase 0 技术验证计划（Spike Plan） | `docs/plan/XY-PLAN-001_Phase0技术验证计划_v1.1.md` | v1.1 | 已定稿 | 6 个假设；S0–S5 量化通过标准、最小实现范围、设备与环境、15 日日程、G1 评审表与退路矩阵、Phase 0 风险、交付物清单。**v1.1（S0 反馈修订，已确认）**：S2 语料配额 JSON/WEBVIEW ≥25/≥20 → ≥5/≥5；S2-B 锁定 TOP20 实测名单（含 4 个原 P2 方法）与 A 档 67 项（全清单 92 项），`importScript` 可后置；S2 补上下文扩展（AnalyzeRule/AnalyzeUrl）与同名 `get` 分派；选源排除 `no_search_and_explore` 并给候选；S0 产出路径对齐实际 tools 并标注已完成 | XY-DESIGN-001 §7.1/§8/§9；XY-PLAN-003 §2.2；XY-SPIKE-S0；XY-COMPAT-001 v0.2 | 2026-12-22 |
| XY-PLAN-002 | Go 兼容性工具链规划 | `docs/plan/XY-PLAN-002_Go兼容性工具链规划_v1.1.md` | v1.1 | 已定稿 | T1–T5 工具职责（语料、静态扫描、差分回归、批量校验、规则调试 CLI）；目录与输出/退出码约定；网络合规默认值；T1 manifest schema 与分层判定；T2 检测项与 API 频次表；T3 判定；S0 D1–D5 交付计划。**v1.1（S0 完成回填）**：T1/T2 最小版完成、T3–T5 未开始；目录树/命令对齐实际（`tools/cmd`、`tools/internal`，仅标准库，`--dump-api-list`/`--emit-api-freq`）；§9 标注 D1–D5 全部完成 | XY-DESIGN-001 §2.6、§4.9；XY-PLAN-001 v1.1 S0/S2；XY-SPIKE-S0；XY-COMPAT-001 v0.2；XY-ADR-0002 | 2026-12-22 |
| XY-S2-PRE | S2 选源预检报告（S2-A 准备，非编号正式文档） | `docs/plan/spike-reports/S2-precheck.md` + `docs/compat/corpus/20261222-200/s2-candidates.json` | v1.0 | 已完成（2026-12-22） | 179 个候选源的可达性预检（只验 HTTP 非挑战响应，不执行 JS/不登录/不绕验证码）：OK 46 / HOME_ONLY 25 / BLOCKED 61 / DEAD 47；锁定 20 主选（5 STATIC + 8 JS + 3 JSON + 1 ENCODING + 2 WEBVIEW + 1 LOGIN）与候补；工具 `spikes/s2-js-host/precheck/precheck.py` | XY-PLAN-001 v1.1 §2 S2-A、§3 S2；XY-COMPAT-001 v0.2 | 2026-12-22 |
| XY-SPIKE-S2 | S2 简报：JS 宿主 harness 与 20 源实测 | `docs/plan/spike-reports/S2.md` | v1.1 | 已完成 · **最终通过（C2 范围收敛，带条件）**（§13；历史首轮未达保留） | 最小 JS 宿主（Rust+rquickjs+规则子集+Rhino-lite）与 A/B 档 API；20 源逐源结果与失败归因；S2-A 分层 4/5、6/12、0/2、0/1；S2-B TOP20 20/20 但 A 档未达 100%（t2s/s2t、asymmetric/sign、字体、旧式 DES 等缺口）；S2-C 死循环 3.0s/内存炸弹；S2-D 空脚本 P50 2.22ms；S2-E 缺响应前 2KB 字段；结论与退路 B | XY-PLAN-001 v1.1 §2/§6；XY-COMPAT-001 v0.3 | 2026-12-22 |
| XY-SPIKE-S2-EXP | S2 扩大抽样实测报告（退路 B 证据，非编号正式文档） | `docs/plan/spike-reports/S2-expanded.md` | v1.0 | 已完成（2026-12-22） | 分层随机抽 120 源（STATIC 40/JS 40/ENCODING 25/JSON 5/LOGIN 10），预检 29 OK + 15 HOME_ONLY；44 源快跑档实测 5 PASS/4 PARTIAL/35 FAIL（完整通过率 11%）；失败归因 15 例搜索无结果（抽查 4 例均为站点侧）、网络/TLS 5、404 4、503 3、规则缺口 3；修复 CSS `!` 多索引排除；结论：主测失败主要受站点/出口环境影响，优先补 `js_template_expr` 与列表中段 `<js>` | XY-PLAN-001 §6 退路 B；XY-SPIKE-S2；XY-COMPAT-001 v0.3 | 2026-12-22 |
| XY-SPIKE-S2-USER | 用户书源库抽样实测（非编号） | `docs/plan/spike-reports/S2-user.md` | v1.0 | 已完成（2026-12-22） | 用户库 709 条抽 80 预检（OK 42/HOME_ONLY 8/BLOCKED 19/DEAD 11）；50 可达源实测 13 PASS/5 PARTIAL/32 FAIL（26%）；新缺口：`org.jsoup`、CSS `[a:b]`、`:p_::after`、null 模板拼接 | XY-SPIKE-S2；XY-COMPAT-001 v0.3 | 2026-12-22 |
| XY-SPIKE-S2-USER-FULL | 用户书源库全量可达源实测与 S2 收尾（非编号） | `docs/plan/spike-reports/S2-user-full.md` | v1.2 | 已收尾（2026-12-22）· 首轮不通过记录保留；§7.4 指向 ADR-0009 最终口径 | 预检 709→694 去重→399 可达；三轮补缺口（jsLib、模板子规则、CSS/XPath、t2s/s2t、DES/3DES/AES、HashMap 等）后 **109 PASS / 81 PARTIAL / 209 FAIL（27.3%）**，`missing_apis` 仅 WebView C 档 2 项；§7 收尾结论、S2-L1–L6 遗留/缓解/截止日、G1 建议（C2 范围收敛） | XY-SPIKE-S2；XY-COMPAT-001 v0.3；XY-PLAN-001 §2/§6 | 2026-12-22 |
| XY-SPIKE-S1 | S1 报告：Slint Android 原型与真机交互验证 | `docs/plan/spike-reports/S1.md` | v1.0 | 已定稿 | K40 验证：键盘弹出/浮层返回/阅读页返回拦截通过；S1-B/D 设备指标；v2 复测确认顶部完整、搜索框文字清晰、阅读页完整；S1-C 细项与端到端上屏耗时列为 G1 已知缺口 | XY-PLAN-001 S1；S3.md；PHASE0-DEVICE-CHECKLIST.md | 2026-12-22 |
| XY-SPIKE-S3 | S3 简报：中文排版纵向切片与 CPU 光栅后端对比 | `docs/plan/spike-reports/S3.md` | v1.0 | 已完成 · 真机复核（K40 v2）S3-A/B/C/D/E/F 全部达标（S3-C P90 10.2ms ≤30ms；S3-B P90 5.4ms；S3-D 194ms/14.1MB；S3-E 指纹一致）；不触发退路 C | `crates/xy-text` 最小实现 + 25 条黄金用例；`spikes/s3-render` 双后端（vello_cpu vs tiny-skia+swash）；3000 字布局 1.30ms；单页 1080×2400 光栅 vello_cpu 5.51ms / tiny-skia 12.49ms；20 万字布局 84.1ms/500 页、场景 JSON 14.36MB；Linux 跨进程 PageIndex 哈希一致；限制与待测清单；已集成至 `星阅Phase0.apk` 基准页（30 次 P50/P90 + PageIndex 指纹对照 Linux `e7b294a6…`） | XY-PLAN-001 S3；XY-SPEC-002；XY-ADR-0005 | 2026-12-22 |
| XY-SPIKE-S4 | S4 报告：本地书解析可行性（TXT / EPUB） | `docs/plan/spike-reports/S4.md` | v1.1 | 已完成 · **S4-A/B/C 全部通过**（K40 v3 100MB 索引 1953.5ms / 500 章 / 33.9KB；§8 回填） | 样本集 TXT 20（UTF-8/BOM/UTF-16LE/BE/GB18030/Big5/100MB 生成）与 EPUB 10（EPUB2/3、NCX/Nav、封面、CSS/实体、嵌套、非法包）+ 安全 3（zip 炸弹/路径穿越/XXE）；`spikes/s4-local-books` 自研解析器：TXT 19/19 解码一致、69/69 分章（100%）、100MB 流式打开到目录 235.7ms / 索引 78.3KB；EPUB 9/9 可读 + 1 非法拒绝 + 3/3 安全拦截；`ebook-rs 0.23.1` 对照：EPUB 10/10 但安全 2/3 未拦截、TXT 不支持 GB18030/Big5 且无分章 → 不引入 | XY-PLAN-001 S4；XY-ADR-0006；XY-SPIKE-S3 | 2026-12-22 |
| XY-SPIKE-S5 | S5 基线报告（Phase 0） | `docs/plan/spike-reports/S5-baseline.md` | v1.0 | 已按负责人决定冻结短时探针基线（§8/§9；不宣称 M2 通过；30 分钟复测延后） | 历史完整基线见 §1–§7；§8/§9 记录 v4 APK 短时探针：VmRSS 186.4MB / VmHWM 194.4MB（保持 2.1 分钟），M4/M7 达标、M2/M3/M5 部分；M1/M6/M8 与 30 分钟 adb PSS 延期至 Phase 1 入口/首轮回归补齐；脚本 `spikes/s5-baseline/scripts/{collect_desktop,collect_android}.sh` | XY-PLAN-001 S5；XY-DESIGN-001 §7.1；XY-SPIKE-S1/S3/S4；XY-DOC-00 §5.8 | 2026-12-22 |
| XY-ADR-0006 | EPUB 解析路线：自研受控最小解析器（zip + roxmltree），不引入 ebook-rs | `docs/adr/XY-ADR-0006_EPUB解析路线_受控最小解析器_v1.0.md` | v1.0 | 已接受（G1 已通过，S4 全部关闭） | S4 同集实测对照（自研 vs ebook-rs）；决策：不引入 ebook-rs，TXT 用 encoding_rs + 自研分章/流式索引，EPUB 用 zip + roxmltree 并前置安全限制；K40 v3 100MB 索引 1953.5ms 验证完成；Phase 1 继续增强解析器 | XY-PLAN-001 S4-C；XY-SPIKE-S4；XY-DESIGN-001 §4 | 2026-12-22 |
| XY-ADR-0008 | 书源规则引擎：外部保留 Legado 方言 + 内部 XY-IR（实施待定，项目完成后） | `docs/adr/XY-ADR-0008_规则引擎_外部Legado与内部XY-IR_v1.0.md` | v1.1 | 已接受方向（实施待定） | 背景与四方案对比；决策：外部 Legado 3.x 零迁移，内部 XY-IR（多前端→统一 IR→类型化执行器），Phase 1 先 Legado 前端+执行器；可用性保障（原版 oracle 差分、离线 fixtures、影子运行+回退、性能门禁、静态能力分析）；`legado-rust-engine` AGPL 不引代码 | XY-DESIGN-001 §4.1；XY-COMPAT-001 v0.4；XY-SPEC-005 | 2026-12-22 |
| XY-SPEC-005 | XY-IR 统一规则中间表示与 Legado 前端规格书（草案） | `docs/spec/XY-SPEC-005_XY-IR规则引擎规格书_v0.1.md` | v0.1（草案） | 待定（项目完成后实施，规范冻结备查） | 目标/范围；LegadoFront→XY-IR→RuleExecutor 架构；Value 与 Pipeline/Select/Prop/Map/Filter/Alt/Concat/Replace/Template/Js/Put/Get/GroupPlan；Legado 语法编译表；阶段上下文/JS 隔离/预算/结构化错误；差分 fixtures、离线回放、影子运行、性能门禁；M1–M4 里程碑 | XY-ADR-0008；XY-COMPAT-001 v0.4 | 2026-12-22 |
| XY-ADR-0009 | S2 验收口径修订：C2 范围收敛 + 引擎确定性/站点观察双层判定 | `docs/adr/XY-ADR-0009_S2验收口径修订_C2范围收敛_v1.0.md` | v1.0 | 已接受 | 三方案对比（不通过 / 范围收敛双层判定选 B / 虚报不可接受）；C2 承诺与 C3 边界；门禁层（selftest 19/19、bench、TOP20、C2 API 一致）与观察层（399 源 27.3% 保留）；S2-L1–L6 处置；后果与复审条件 | XY-PLAN-001 §2/§6；XY-COMPAT-001 v0.4；XY-SPIKE-S2 §13 | 2026-12-22 |
| XY-SPEC-002 | 星阅排版引擎规格书（草案） | `docs/spec/XY-SPEC-002_排版引擎规格书_v0.2.md` | v0.2（草案） | 评审中（T16 实现同步；S3 真机达标，G01–G25 保持通过） | 范围与不做项；度量/坐标/锚点约定；Block/RichText/LayoutOptions/PageScene/PageIndex 模型；整形、断行（避头尾/挤压/两端对齐）、分页规则；§7.1 章节 `char_offset` ↔ 块锚点映射、§7.2 `locate_char_offset`/`locate_anchor` + `AnchorLocation`/`LineLocation`、§7.3 `LayoutOptions` 校验与 `LayoutEngine::try_layout`/`layout_chapter`/单字体族注册；25 黄金 + 5 T16 锚点/API 用例；待定项 | XY-DESIGN-001 §4.3/§4.4/§4.6；XY-PLAN-004 T16/T18；XY-SPEC-001 §3；XY-ADR-0005；XY-SPIKE-S3 | 2026-12-23 |
| XY-ADR-0005 | 排版与渲染后端：Parley/HarfRust 整形 + vello_cpu 优先，tiny-skia+swash 回退 | `docs/adr/XY-ADR-0005_排版与渲染后端_Parley与vello_cpu优先_v1.0.md` | v1.0 | 已接受（K40 v2 真机复核全部达标，G1 已通过） | 背景与阈值；实测数据（光栅/布局/内存/像素差异）；四方案对比；许可与 API 稳定性；决策（vello_cpu 主后端、tiny-skia+swash 参考/回退、只依赖 PageScene/ReaderSurface）；后果与后续行动 | XY-DESIGN-001 §4.3/§5；XY-PLAN-001 S3-F；XY-SPEC-002 | 2026-12-22 |
| XY-COMPAT-001 | Legado 兼容性契约：JS 宿主 API 矩阵与规则用例集 | `docs/compat/XY-COMPAT-001_Legado兼容性契约_v0.4.md` | v0.4 | 评审中（S2 最终版，Phase 1 兼容性基线） | v0.4 新增 §11：C2 最终承诺（静态/JS/JSON/编码可达源；A 62/67、B 15/18、TOP20 全量；WebView/TTF/签名/RAR 列 C3）；确定性证据（selftest 19/19、bench 取消 0.21ms/RSS +0.16%/ajax 开销 3.03ms）；用户库 399 源 27.3% 保留为观察指标；历史 v0.3 §1–§10 原样保留 | XY-DESIGN-001 §2、§4.1–§4.2；XY-PLAN-001；XY-SPIKE-S0；XY-SPIKE-S2；XY-SPIKE-S2-USER-FULL | 2026-12-22 |
| XY-PLAN-004 | Phase 1 迭代计划与任务拆解（1a 核心闭环；1b 已启动） | `docs/plan/XY-PLAN-004_Phase1迭代计划与任务拆解_v1.5.md` | v1.5 | 执行中（1a 完成、G2a 带条件通过；T22 🟡 待 K40 确认，T23–T28 待开始） | T22 回填：暖纸/MD3 Token、新五页签与阅读独立全屏、`show_home` 持久化/回退、Alpha.2 20.87 MiB、主机测试 11；§7 1b 任务 T22–T28；§8 变更记录 | XY-PLAN-003 v1.3 §2.3；XY-OVERVIEW-001 v1.3；XY-DESIGN-001 v2.2；XY-DESIGN-002 v0.2；XY-SPEC-001 v0.6；XY-SPEC-003 v1.2；XY-RUNBOOK-001 v0.1；XY-TEST-001 v0.2；XY-TEST-002 v1.0 | 2026-12-23 |
| XY-RUNBOOK-001 | 构建、发布与故障处置手册（Android Alpha 初稿） | `docs/runbook/XY-RUNBOOK-001_构建发布与故障处置手册_v0.1.md` | v0.1 | 评审中（T20 初稿） | Android Alpha 构建环境/脚本（`build-alpha.sh`）/手动等价命令/版本与图标规则/签名与体积校验/归档与交付/K40 安装/回滚/故障处置；记录 `0.1.0-alpha.1` 基线；Windows 待 1b | XY-PLAN-004 v1.5 T20/T22；`apps/android/scripts/build-alpha.sh`；NOTICE | 2026-12-23 |
| XY-TEST-001 | 测试计划与兼容性周报模板 | `docs/test/XY-TEST-001_测试计划与兼容性周报模板_v0.2.md` | v0.2 | 执行中（T21 回填） | L1–L7 测试分层与命令、基线（131/10/APK 20.82MiB/T21 18 PASS）、缺陷分级与 G2a 门禁、§4.4 T21 实测、逐源表/周报模板/性能表 | XY-PLAN-003 v1.3 §3.3；XY-PLAN-004 v1.5 T21/T22；XY-RUNBOOK-001 v0.1；XY-COMPAT-001 v0.4；XY-TEST-002 v1.0 | 2026-12-23 |
| XY-TEST-002 | T21 50 源冒烟与 G2a 评审报告 | `docs/test/XY-TEST-002_T21_50源冒烟与G2a评审报告_v1.0.md` | v1.0 | 已完成（G2a 报告） | 抽样方法与命令；总体/分层结果；失败阶段与归因；引擎缺口清单；T21 代码修复；50 源逐源表；K40 手工复核；G2a 评审记录（带条件通过） | XY-PLAN-004 v1.4；XY-TEST-001 v0.2；XY-RUNBOOK-001 v0.1；XY-OVERVIEW-001 v1.2；`corpus/reports/t21/final2/` | 2026-12-23 |
| XY-SPEC-001 | 数据模型与互通协议规范（草案） | `docs/spec/XY-SPEC-001_数据模型与互通协议规范_v0.6.md` | v0.6（草案） | 评审中（实现同步；v0.6 统一本地书 URL） | SQLite 约定与 WAL；`book_sources/books/chapters/chapter_cache/read_progress/bookmarks/highlights/replace_rules/txt_toc_rules/http_tts/themes/app_settings/search_history/source_variables/sync_state/chapter_fts` DDL 与索引；迁移 `0001_init`；字符偏移锚点与 excerpt 恢复；备份 ZIP 映射（含 `xingyue/` 自有区）；WebDAV/深链/1122 预留；**v0.6**：§2.2 本地书 `source_url` 统一为 `local://local`（与 SPEC-003 §2.10 及 T18 实现一致，关闭 T18 复查遗留）；§1 注 RSS/统计表 1b/2 增补；WebDAV 标注待定；§8 修订记录 | XY-DESIGN-001 v2.2 §2.5/§3.4/§4.6/§4.8；XY-PLAN-004 v1.2 T01/T04/T05；XY-SPEC-003 v1.2 §2.10 | 2026-12-23 |
| XY-SPEC-003 | 内部接口契约（trait、命令与线程模型） | `docs/spec/XY-SPEC-003_内部接口契约_v1.2.md` | v1.2（草案） | 评审中（1a-2 实现同步；T19 Android 最小壳；T18 复查记录） | 依赖方向；`JsEvaluator`/`PlatformBridge`（WebView 可选）/`ReaderSurface`/`TtsEngine`/`ContentCache`/`HttpFetcher` trait；`XyError` 与诊断字段；Command/Event 最小集；线程池/取消/背压；`SourceEngine::content` 正文分页/清洗/缓存语义；§2.6 `search_batch`/替换净化；§2.7 `xy-cli` 调试与离线回放；§2.8 `xy-local` 本地书（TXT 编码/分章/流式索引/读章、`LocalParser`/`LocalDocument`、EPUB 占位与 `LocalError`）；§2.9 `xy-render`（`PageRenderer`/主题/`PageCache` LRU/`CpuReaderSurface`，T17）；§2.10 `xy-reader`（`ReadingService`/`ChapterSource`/`LocalBookSource`/`ProgressManager`/`ReaderViewModel`，T18）；§2.11 `apps/android`（独立 workspace、5 页签、`app_core`/`UiContext`/Slint 绑定、示例书/书架/阅读/搜索后台线程/书源导入/主题、`NavState` 返回手势、IME JNI、T19 验证与限制，含 T18 复查记录）；FFI 边界与 panic 处理；冻结与待定（XY-IR 不绑定、EPUB 实现待定、在线章节源/跨章预取/SAF/图标/字体子集待定） | XY-DESIGN-001 §3.2/§3.3/§3.5/§4/§4.4/§4.5；XY-PLAN-004 T01/T03/T13/T14/T15/T17/T18/T19 | 2026-12-23 |
| XY-SPIKE-S0 | S0 简报：语料流水线与静态兼容扫描（T1/T2 最小版） | `docs/plan/spike-reports/S0.md` | v1.0 | 已完成 · 验收 PASS | 6 项验收对照；数据来源与合规；4458 条语料分层/级别/特征；API TOP20、未列明方法、Rhino 统计、高风险源；7 条关键技术发现；对 PLAN/COMPAT 的回填与建议；复现步骤；遗留风险。产物：`docs/compat/corpus/20261222-200/`（manifest + fetch-stats + scan.md/json + api-freq.json）、`docs/compat/api-list.json`、`tools/`（corpus、compat-scan） | XY-PLAN-001 S0；XY-PLAN-002 T1/T2；XY-COMPAT-001 v0.2 | 2026-12-22 |
| XY-ADR-0000 | 架构决策记录（ADR）模板与决策索引 | `docs/adr/XY-ADR-0000_ADR模板与决策索引_v1.2.md` | v1.2 | 已定稿 | ADR 规则、模板、决策索引（0001/0002/0005/0006/0008/0009 已接受；0003/0004 已关闭；0007 继续预留；退路 C 关闭） | 设计 附录 C；XY-DOC-00 §5 | 2026-12-22 |
| XY-ADR-0001 | 项目许可：GPL-3.0-or-later | `docs/adr/XY-ADR-0001_项目许可_GPL-3.0-or-later_v1.0.md` | v1.0 | 已接受 | 背景（Legado GPL、Slint GPL 路径）、四方案对比、决策、理由、后果与后续行动（LICENSE/NOTICE/cargo-deny） | XY-DESIGN-001 §9；XY-DOC-00 | 2026-12-22 |
| XY-ADR-0002 | 核心语言路线：全 Rust 核心 + Go 仅用于兼容性工具链 | `docs/adr/XY-ADR-0002_核心语言路线_全Rust核心与Go工具链_v1.0.md` | v1.0 | 已接受 | 背景（Go 两轮评估结论）、四方案对比、决策（App 全 Rust；工具链 Go 不进入安装包）、边界与重评触发条件、后续行动 | XY-DESIGN-001 §3、§4；XY-PLAN-002；XY-COMPAT-001 | 2026-12-22 |

### 3.2 待创建（按优先级）

| 优先级 | 编号 | 文档名称 | 状态 | 要解决的问题 | 必含内容 | 依赖/触发时机 |
|---|---|---|---|---|---|---|
| P1 | XY-SPEC-004 | 功能需求与验收清单 | 计划中 | 各页面/功能验收口径散落在设计文档，缺独立核对表 | 功能清单（编号、优先级、所属阶段、验收条件、对应设计章节、测试用例） | T21/G2a 前或 1b 启动前；当前未创建 |
| P3 | XY-GUIDE-001 | 贡献者指南 | 计划中 | 仓库成型后需要协作规范 | 代码规范、提交规范、目录说明、如何跑测试 | 仓库公开前；当前未创建 |
| P4 | XY-GUIDE-002 | 用户帮助 / 迁移指南 | 计划中 | 功能冻结后再写，避免反复改 | 导入 Legado 书源与备份、阅读设置、常见问题 | 1.0 发布前；当前未创建 |

---

## 4. 文档地图与当前工作入口

```
XY-DOC-00 项目文档总索引（唯一入口，v1.42）
   ├─► XY-OVERVIEW-001 项目总览 v1.2（docs/guide；定位/状态/架构/流程/文档地图/待决）
   ├─► XY-DESIGN-001 设计文档 v2.2（已定稿；RSS/统计进 1.0、五页签 IA）
   ├─► XY-DESIGN-002 UI 视觉与交互规范 v0.2（已定稿；对齐原型 v0.7）
   │      └─► 交互事实源：docs/design/ui-prototype-phase1b.html（v0.7）+ assets/design/ui-prototype-phase1b-board.png（12 屏）
   ├─► XY-ADR-0000 决策索引 v1.2
   │      └─► 已接受：0001 许可、0002 全 Rust+Go、0005 排版渲染、0006 EPUB 自研解析、0008 XY-IR（实施待定）、0009 S2 口径
   ├─► 流程与计划：XY-PLAN-003 流程地图 v1.3、XY-PLAN-004 Phase 1 迭代计划 v1.4（1a 完成 + §7 1b T22–T28）
   │                XY-PLAN-001 Phase 0 计划 v1.1、XY-PLAN-002 Go 工具链 v1.1
   ├─► 规范与契约：XY-SPEC-001 数据模型 v0.6、XY-SPEC-002 排版引擎 v0.2、XY-SPEC-003 内部接口 v1.2、XY-COMPAT-001 兼容性契约 v0.4（XY-SPEC-005 待定备查）
   ├─► 运维与测试：XY-RUNBOOK-001 构建/发布/故障手册 v0.1、XY-TEST-001 测试计划 v0.2、XY-TEST-002 T21 50 源冒烟与 G2a 评审 v1.0
   ├─► 验证证据：S0/S1/S2/S3/S4/S5 报告；T21 `corpus/reports/t21/final2/`（summary/results/CSV/50 raw JSON）
   ├─► 真机验收：dist/星阅T19-shell.apk（T19）+ dist/星阅Alpha-v0.1.0-alpha.1-arm64.apk（T20，+ .sha256/.info.txt）+ apps/android/PHASE1A-T19-DEVICE-CHECKLIST.md（K40 安装/启动/图标/版本已确认；完整复核转 1b 首轮）
   └─► 待创建：XY-SPEC-004、XY-GUIDE-001/002
```

**当前就做（2026-12-23，v1.43）**：

1. **T22 K40 确认（先做）**：安装 `dist/星阅Alpha-v0.1.0-alpha.2-arm64.apk`，按 `apps/android/PHASE1B-T22-DEVICE-CHECKLIST.md` 确认五页签顺序、显示首页开关/隐藏回退、深/浅色不崩与阅读/搜索/导入回归；同时补录 G2a 完整手工复核截图。确认后 T22 转 ✅。
2. **T23 书架列表/网格与 ⋮ 菜单（T22 确认后）**：按 PLAN-004 v1.5 §7 推进默认列表、6 项书籍行、未读角标、继续阅读卡、搜索图标、更多菜单 8 项与网格切换；随后 T24–T28 依次落地发现、订阅、首页统计、设置/书源、阅读页三主题。
3. **补录 K40 完整手工复核**：按 `XY-TEST-001 v0.2` §5 补阅读/搜索/进度恢复/返回手势截图（G2a 条件）。
4. **引擎缺口收敛（backlog）**：`XY-TEST-002 v1.0` §4 的 23 条按优先级处理（`@js:` exploreUrl 数组协议 8 条、JS `Parser`/全局函数 4 条、目录/正文 JS 空串、`0` 选择器等）；G2 前 200 源回归。
5. **待拍板**：WebDAV、挖孔安全区、音量键翻页、统计卡形态、统计时间轴、笔记/高亮/TTS 优先级等（XY-OVERVIEW-001 §6）。
6. **文档同步**：每轮新版索引 + 对应规范/设计升版 + §6 变更记录；不将未实测项目写成通过。

---

## 5. 文档评审与门禁记录

| 文档 | 评审节点 | 计划时间 | 结论 | 备注 |
|---|---|---|---|---|
| XY-DESIGN-001 | 设计评审（v2.0 → v2.1） | Phase 0 启动前 | **通过（附修订项，2026-12-22 自检评审）** | 按 §5.1 的 F1–F4 修订为 v2.1 并归档 `docs/design/`；状态改为已定稿 |
| XY-PLAN-003 | 流程评审（v1.1） | 阶段 0 | **通过（2026-12-22 自检评审）** | 步骤 0.1–0.3 据此执行；F5 已关闭（无需改文） |
| XY-PLAN-001 | 计划评审（v1.0） | 阶段 0 | **通过（2026-12-22 自检评审）** | 批准 S0–S5 量化标准，Phase 0 可启动 |
| XY-PLAN-001 | S0 反馈修订（v1.1） | Phase 0（S0 后） | **已定稿（2026-12-22 用户确认）** | S2 配额/TOP20/上下文扩展/选源排除项落入 v1.1；原 v1.0 文件由 v1.1 取代 |
| XY-PLAN-002 | 计划评审（v1.0） | 阶段 0 | **通过（2026-12-22 自检评审）** | 批准 T1–T5 规划；S0 按 §9 启动 T1/T2（D1–D5）；tools 目录结构已同步入 DESIGN-001 §6.1 |
| XY-PLAN-002 | S0 完成回填（v1.1） | Phase 0（S0 后） | **已定稿（2026-12-22）** | T1/T2 最小版完成、T3–T5 未开始；目录/命令/依赖对齐实际实现 |
| XY-COMPAT-001 | 兼容性契约 v0.3（S2 实测回填） | Phase 0 | 评审中（历史版本，已被 v0.4 取代） | v0.3 增补 §10：S2 20 源结果与失败归因；冻结 C2 实现清单、Rhino 改写结论、上下文/StrResponse/JsURL 接口与阶段默认值、R 系列 fixture；v0.4 §11 为最终 C2 范围 | 2026-12-22 |
| XY-COMPAT-001 | v0.2（S0 回填版） | Phase 0（S0 完成后） | **评审中（供 S2 使用，2026-12-22）** | 按 S0 数据回填分层/频次，新增 §3.8 上下文绑定语义与上下文方法，`api-list.json` 92 项；S2 结束后升 v0.3 |
| XY-SPIKE-S0 | S0 验收（D5） | Phase 0（S0） | **PASS（2026-12-22 自检）** | 6 项验收全过，详见 §5.3；对 PLAN-001/PLAN-002 的修订建议待确认 |
| XY-ADR-0001 | 许可决策 | 2026-12-22 | 已接受 | 用户确认 GPL-3.0-or-later；LICENSE/NOTICE 已于 D0 落入仓库根目录 |
| XY-ADR-0002 | 语言路线决策 | 2026-12-22 | 已接受 | 用户确认全 Rust 核心 + Go 仅用于兼容性工具链 |
| XY-DESIGN-001 | Phase 0 结束复评 | Phase 0 结束（D15） | — | 更新 §7.1 性能基线与 §8 范围 |

> **阶段 0 待确认事项（XY-PLAN-003 §6）确认记录（2026-12-22）**：① Phase 1 拆 1a（Windows）+1b（Android）——接受；② 测试设备可获取；③ 不设外部评审人，按自检清单执行；④ 许可 GPL-3.0-or-later——已写入 ADR-0001。

### 5.1 阶段 0 自检评审记录（2026-12-22，步骤 0.1）

评审方式：按 XY-PLAN-003 §3.6 自检清单逐份核对（范围、量化门槛、跨文档一致性、编号与路径、术语）。结论与处理如下：

| # | 发现 | 涉及文档 | 严重度 | 处理 |
|---|---|---|---|---|
| F1 | `docs/` 文档树只列 4 个子目录（缺 `plan/ spec/ test/ guide/`）；`tools/` 目录与 PLAN-002 的 `go.mod / internal / cmd / testdata` 结构不一致，且缺 diff-runner/validator/playground | DESIGN-001 §6.1；PLAN-002 §3.1 | 中 | **已修订**：DESIGN-001 v2.1 按索引与 PLAN-002 重写仓库结构；`corpus/` 列为 gitignore |
| F2 | 许可仍写"建议 GPL-3.0-or-later"，与 ADR-0001"已接受"不一致 | DESIGN-001 §0.10、§7.3 | 中 | **已修订**：改为"已确定（XY-ADR-0001）" |
| F3 | Phase 0 范围缺 S0（语料/静态扫描工具链）；Phase 1 未体现 1a/1b 拆分与 G2a | DESIGN-001 §8 | 中 | **已修订**：补入 S0 范围与判定；Phase 1 注明拆 1a（4–5 周）+1b（4–5 周） |
| F4 | 附录 C 文档树缺子目录；ADR 编号写作 `ADR-0001`，与总索引/ADR-0000 的 `XY-ADR-NNNN` 不一致 | DESIGN-001 附录 C | 低 | **已修订**：文档树列 8 子目录，编号体系统一 `XY-ADR-NNNN`（索引 XY-ADR-0000），文件命名规则对齐总索引 |
| F5 | 步骤 0.2 写"LICENSE（GPL-3.0-or-later，待 ADR 确认）"，ADR-0001 已接受后措辞过时 | PLAN-003 §2.1 | 低 | **已关闭**：不改文，以 ADR-0001 与仓库 LICENSE 为准 |
| F6 | 交叉核对：S1–S4 阈值（PLAN-001 §2）与 DESIGN-001 §7.1/§1.4 一致；S0 的 D1–D5 交付与 PLAN-002 §9、COMPAT-001 §2.1 分层（5+12+2+1=20）一致；PLAN-003 §4 文档×阶段矩阵与索引待建 10 份一致 | 多份 | — | **无需修改** |
| F7 | PLAN-002 引用的 `docs/plan/spike-reports/S0.md` 目录尚不存在 | PLAN-002 §9 | 低 | **已处理**：D0 建 `docs/plan/spike-reports/`（`.gitkeep`）；`assets/testdata/rules/` 同步预留 |

### 5.2 阶段 0 门禁记录（D0 建仓，2026-12-22）

- 步骤 0.1：上表 5 份文档自检评审通过（DESIGN-001 修订为 v2.1；PLAN-001/002/003、COMPAT-001 v0.1 通过）。
- 步骤 0.2：git 仓库初始化（默认分支 `main`）；根目录落 `LICENSE`（GPL-3.0 全文）、`NOTICE`、`.gitignore`、`README.md`；`docs/{design,plan,compat,spec,adr,test,runbook,guide}` 建齐；设计文档归档 `docs/design/…v2.1.md`；首次提交见 git 日志（`chore: 阶段 0 D0 仓库与文档基线`）。
- 步骤 0.3：Phase 0 计划（PLAN-001 / PLAN-002 / COMPAT-001 v0.1）已通过，**Phase 0 可启动**：D1 起并行 S0（Go 工具链）与 S1（Slint Android 原型）。

### 5.3 S0 验收记录（Phase 0 · S0，2026-12-22）

- 交付：`tools/`（Go 1.23 纯标准库，module `xingyue-tools`）：T1 `corpus`（fetch/classify/sample/manifest）、T2 `compat-scan`（`--dump-api-list`、`--emit-api-freq`）；`go vet ./...` 与 `go test ./...` 通过。
- 语料：AOAOSTAR 公开书源 3 文件 → 原始 7568、无效 1、重复 3109、去重 **4458**；快照 `20261222-200`（seed 20261222）200 条，`corpus manifest` 返回 `valid: true`，重跑 `items`/`strata` 一致；shortfalls：JSON 18、WEBVIEW 13（全量各仅 7 条）。
- 分布（全量）：STATIC 1761（39.50%）、JS 1229（27.57%）、JSON 7（0.16%）、ENCODING 989（22.18%）、WEBVIEW 7（0.16%）、LOGIN 465（10.43%）；预计 C1 2559（57.40%）、C2 1892（42.44%）、C3 7（0.16%）。
- 扫描：耗时 classify 1.43 s + scan 0.06 s + manifest 0.02 s（<60 s 门槛）；A 档 P0 12/12 出现，B 档 P0 `importScript` 0 源；Rhino 扩散 43 源 519 处（`Packages.` 512、`importClass` 7，直接 `java.<pkg>` 0）；未列明方法仅 `base64Decoder`、`refreshBookUrl` 各 1 源。
- 关键发现：`java` 为按阶段注入的上下文门面（`AnalyzeRule.evalJS` / `AnalyzeUrl.evalJS` 均 `bindings["java"] = this`）→ COMPAT-001 新增 §3.8 并补 7 个上下文方法（`put` 230 源、`getString` 162 源等）、`queryBase64TTF`、`timeFormat` 上调 P1；`api-list.json` 共 92 项。
- 验收：6 项（快照可复现、字段齐全、耗时、三件套输出、COMPAT 回填、不提交书源正文）全部 PASS；详见 `docs/plan/spike-reports/S0.md`。
- 反馈采纳（2026-12-22，用户确认）：PLAN-001 升 **v1.1**（S2 配额 JSON/WEBVIEW ≥5/≥5；TOP20 锁定 COMPAT v0.2 §2.3；`importScript` 可后置；补上下文扩展与 `get` 分派；选源排除 `no_search_and_explore`）；PLAN-002 升 **v1.1**（回填 T1/T2 完成与偏差）。下一步 S2 验证准备（候选预检）与 S1（真机）。

### 5.4 S2 选源预检记录（2026-12-22，S2-A 准备）

- 工具：`spikes/s2-js-host/precheck/precheck.py`（Python 3.12，requests + bs4；并发 8、单主机间隔 ≥0.6s、超时 8s；只验 HTTP 响应，不执行 JS、不登录、不绕验证码/风控）。
- 范围：快照 `20261222-200` 中排除 `no_search_and_explore` 的可用源按层扩大候选池，共预检 **179 源**（STATIC 61、JS 60、JSON 7、ENCODING 32、WEBVIEW 7、LOGIN 12）。
- 结果：**OK 46 / HOME_ONLY 25 / BLOCKED 61 / DEAD 47**（数据中心出口 403/503 偏多）。按层 OK：STATIC 17、JS 14、JSON 3、ENCODING 5、WEBVIEW 1（另 HOME_ONLY 1）、LOGIN 6。
- 主选 20（人工复核：剔除成人向名站/无关站点/非文本源）：STATIC 0272 古龙武侠网、0553 123言情网、0607 三九阅读、2325 书海阁③、3850 格格党④；JS 0009 QB女生、0118 中文万维、0840 八一中文⑪、0966 飞速小说、1146 读书阁网、1301 群小说网、1462 女生文学、1760 米读小说；JSON 0236 笔书阁❶、0327 文趣阁、2584 小说大全；ENCODING 3164 笔仙阁（GB2312 POST）；WEBVIEW 1946 123读书（HOME_ONLY，搜索/发现均 `@js:`）、1274 奇米动漫（OK，type 2）；LOGIN 2651 咪咕阅读。候补清单见报告 §3。
- 风险：**WEBVIEW 全量仅 7 条、可用 2 条且无候补**（其中 1274 为非文本源）；**JSON 3 个 OK 用尽**（候补仅 SRC-0480 HOME_ONLY）。已写入报告 §6，S2 实测不达标按退路 B 如实记录。
- 产出：`docs/plan/spike-reports/S2-precheck.md`、`docs/compat/corpus/20261222-200/s2-candidates.json`；原始明细（含触发 URL/响应摘要）在本地 `corpus/reports/s2-precheck/raw.json`（不入库）。

---

## 5.5 S2 harness 实测记录（2026-12-22）

- 工具：`spikes/s2-js-host/`（Rust CLI，`rquickjs` 0.9，Legado 默认规则子集 + 迷你 JSONPath + 宽松 JS + Rhino-lite：`JavaImporter`、`javax.crypto` DESede/AES、`android.util.Base64`、`String.getBytes`；ureq gzip/字符集/重试；前 3 本详情目录回退、exploreUrl 回退、多关键词回退，403/429/404 停止换词）。
- 实测：**10 PASS / 0 PARTIAL / 10 FAIL**。PASS：STATIC 0272/0553/2325/3850；JS 0009/0118/0966/1301/1760；ENCODING 3164。FAIL 归因：0607/0840/1146/1462/0236/0327/2584 为站点反爬/限流/封 IP/搜索失效/上游故障；1946/2651 需 WebView（1946 另暴露 `js_template_expr` 缺口）；1274 站点停运。
- 阈值：S2-A 未达（4/5、6/12、0/2、0/1）→ 按 PLAN-001 v1.1 §6 启动退路 B；S2-B TOP20 20/20 实现但 A 档未达 100%（缺 t2s/s2t、createAsymmetricCrypto、createSign、queryTTF/queryBase64TTF/replaceFont、旧式 DES/3DES 等）；S2-C 死循环 3000.5ms 中断、内存炸弹 202ms 拒绝且宿主存活，取消/RSS 未测；S2-D 空脚本 P50 2.22ms 达标，ajax 宿主开销未单测；S2-E 阶段/规则/堆栈已有，响应前 2KB 结构化字段未实现。
- 口径：harness 非原版 Legado 运行时；T3 对照指标（书名作者匹配、目录一致率、正文 Jaccard）未做，待人工用原版 App 复核。
- 产出：`docs/plan/spike-reports/S2.md`；原始结果本地 `corpus/reports/s2/run.json`（gitignored）；COMPAT-001 升 v0.3。

---

## 5.6 S2 收尾记录（Phase 0 · S2，2026-12-22）

- **判定**：**S2 不判定通过（硬门槛未达）**，正式收尾、不再在 Phase 0 打磨。依据 `XY-PLAN-001 v1.1 §2/§6`：S2-A 20 源分层 4/5、6/12、0/2、0/1；S2-B A 档 67 项未达 100%（余 createSign/createAsymmetricCrypto/queryTTF/queryBase64TTF/replaceFont 等）、TOP20 20/20、B 档解压类未实现；S2-C/D/E 仅部分达。退路 B 三轮补强后用户库主口径：709 条→去重 694→预检可达 399，**109 PASS / 81 PARTIAL / 209 FAIL（27.3%）**，`missing_apis` 仅 WebView C 档 2 项；非 PASS 主因为站点侧（搜索无结果 85、网络/TLS 75、404/503 42、403 4 等）与少量 JS 语法不兼容。
- **遗留与缓解**（详见 `S2-user-full.md §7`）：S2-L1 20 源分层未达 → 用户库可达源口径 + 2026-12-29 前原版 Legado 主选 20 源对照（T3）；S2-L2 WebView 2 API → Phase 1 1b Kotlin WebView 桥（2027-01-15 首个里程碑）；S2-L3/L4 A 档未实现方法与 B 档解压类 → COMPAT-001 v0.4 冻结范围/C2 范围外（2026-12-29）；S2-L5 T3 未做 → 2026-12-29；S2-L6 C/D/E 未测项 → Phase 1 1a JS 宿主测试用例（2026-12-29）。
- **对 G1 的建议**：S2 记「不通过；C2 范围收敛后带条件进入 Phase 1」——C2 限定纯静态/JS/编码类可达书源，WebView 与 TTF 反爬源列 C3 不承诺；若 G1 不接受范围收敛，触发退路 B 最后一档（Android Rhino 兼容边车）并另立 ADR。
- **统一真机验收包**：`spikes/s1-slint-android/dist/星阅Phase0.apk`（11MB，sha256 `4674dc14b769b54756d7aeb69f6047dc88d40c3584b7d3e7629b7c69a518b562`，`com.xingyue.phase0`，arm64，release，debug 签名）+ `PHASE0-DEVICE-CHECKLIST.md` 已就绪，待红米 K40 一次回传（S1 输入法/返回/翻页/生命周期 + S3 排版/光栅/跨端指纹）。

---

## 5.7 S4 / S5 基线与 G1 评审表（2026-12-22）

- **S4**：`S4.md` 完成；TXT 19/19 解码、69/69 分章（100%）、100MB Linux 235.7ms/索引 78.3KB；EPUB 9/9 + 非法 1/1 + 安全 3/3；`ebook-rs 0.23.1` 安全 2/3 未拦截、TXT 编码/分章不达标 → `XY-ADR-0006` 不引入，采用自研受控最小解析器。唯一剩余：S4-A Android 100MB 耗时待并入统一验收包补测。
- **S5**：`S5-baseline.md` 初版完成，`spikes/s5-baseline/out/baseline.json` 为结构化基线。**S5-A 不通过（不完整）**：M4 章节首屏排版（K40 P50 2.8/P90 5.4ms，n=30）、M7 Android APK 11.06MB 达标；M2/M3/M5 部分；M1 冷启动、M6 多源搜索、M8 帧率未采集；Windows 参考机缺失。**S5-B 已完成**：A1–A6 行动项、负责人与截止日（A1/A2/A6 2026-12-23，A3/A4 2026-12-24，A5 入 Phase 1 1a）。
- **S5-C G1 评审表（历史草稿）**：见 §5.8；后续 S4-A 真机通过、S5 采用 v4 短时基线、S2 经 ADR-0009 通过，**最终结论为 G1 带条件通过**。

## 5.8 G1 评审表（最终，2026-12-22，负责人确认）

| 评审项 | 结论 | 证据 | 遗留/条件/截止 |
|---|---|---|---|
| S0 语料与兼容扫描 | 通过 | `S0.md` 6 项 PASS | — |
| S1 Slint Android 原型 | 带条件通过 | `S1.md`：K40 键盘/浮层/返回/显示通过；切图 P50 0.30/P95 0.60ms（不含上屏）；恢复第 4 页、自动翻页 50 次 | 缺手势→上屏端到端 P95 ≤33ms；S1-C 细项未逐项回报；Phase 1 1b 前补埋点 |
| S2 JS 宿主与 20 源 | **通过（C2 范围收敛，带条件）** | `S2.md §13`、`XY-ADR-0009`、`COMPAT v0.4 §11`：selftest 19/19；bench 全过（取消 0.21ms/RSS +0.16%/ajax 3.03ms）；用户库 27.3% 保留为观察指标 | C3（WebView/TTF/签名/RAR）不承诺；T3 原版 Legado 对照转 Phase 1 1a（2026-12-29 前）；XY-IR 实施待定（项目完成后，ADR-0008 v1.1） |
| S3 排版与光栅 | 通过 | `S3.md §11`：S3-A/B/C/D/E/F 达标（S3-C P90 10.2ms） | v1/v2 读数差异建议复跑 1–2 次；S3-F 原型级 |
| S4 本地书解析 | 带条件通过 | `S4.md`：TXT 19/19、69/69 分章、100MB 235.7ms；EPUB 9/9 + 非法 1/1 + 安全 3/3；ADR-0006 | S4-A Android 100MB ≤3s 待补测（A2，2026-12-23） |
| S5 基线与差距 | 带条件（按负责人决定采用短时基线，30 分钟复测延后） | `S5-baseline.md §8/§9`：v4 探针 VmRSS 186.4MB / VmHWM 194.4MB（保持 2.1 分钟）；M4/M7 达标、M2/M3/M5 部分；不宣称 M2 通过 | 30 分钟保持 + adb PSS、M1 冷启动、M6 多源、M8 帧率列入 Phase 1 入口/首轮回归补齐；A5 入 Phase 1 1a |
| **G1 总判定** | **带条件通过（可进入 Phase 1；按负责人决定的 S5 短时基线口径）** | S2 通过（C2 范围收敛）；S4 A/B/C 全部通过（K40 100MB 1953.5ms）；S5 以 v4 短时探针数据为当前基线（不宣称 M2 通过） | 遗留缺口转入 Phase 1 入口/首轮回归：S5-M2 30 分钟 + adb PSS、M1 冷启动、M3 端到端上屏、M6 多源并发、M8 帧率；XY-IR 实施待定（项目完成后，ADR-0008 v1.1） |

---

## 5.9 S2 最终通过、XY-IR 立项与 v3 真机包（2026-12-22）

- **S2 最终判定：通过（C2 范围收敛，带条件）**（XY-ADR-0009；`S2.md §13`）：
  - 确定性门禁：`--selftest` **19/19** 通过（Legado 默认规则/CSS/XPath/JSONPath/`##`/`||`/编码与加解密/t2s 方向 bug 修复/vars/死循环与内存炸弹拒绝/2KB 摘要/zip 解压）；`bench.json` 空脚本 P50 2.76/P90 2.99ms、死循环 3000.65ms 中断、内存炸弹 403.79ms 拒绝、跨线程取消 0.21ms、20 次 VmRSS +0.16%、ajax 宿主开销 P50 2.97/P90 3.03ms（均达标）。
  - C2 冻结：A 档 62/67（5 项移 C3）、B 档 15/18（zip/7z 已实现并自测，rar 3 项移 C3）、TOP20 20/20；WebView/TTF/非对称签名/RAR 列 C3，依赖 C3 的源必须可解释失败。
  - 观察层保留：用户库 399 可达源 109 PASS/81 PARTIAL/209 FAIL（27.3%）；失败主因站点/网络侧，不混入引擎门槛。
  - S2-L1/L3/L4/L6 关闭；L2 并入 Phase 1 1b；L5（原版 Legado T3 对照）保留为 Phase 1 1a 行动项（2026-12-29 前）。
- **XY-IR 正式立项（实施待定）**：XY-ADR-0008（方向已接受；用户后续决定**项目完成后实现，不进入 Phase 1**）+ XY-SPEC-005 v0.1 冻结备查；外部 Legado 方言保留；XY-COMPAT-001 升 v0.4，ADR-0000 索引更新。
- **v3 统一真机验收包**：`spikes/s1-slint-android/dist/星阅Phase0.apk`，11,674,351 字节，sha256 `4448bf2282c02e4509776e2164b75808efe126fd84e9c833f6de09025d7015e4`，`com.xingyue.phase0`（debug 签名，与 v2 同签名可覆盖）；新增底部第 6 页签「本地」：S4 100MB TXT 流式索引按钮 + S5 20 万字内存保持 30 分钟探针（VmRSS/VmHWM + 计时）；`PHASE0-DEVICE-CHECKLIST.md` 同步为 v3。
- **待真机回传**：S4-A Android 100MB ≤3s；S5 M2 30 分钟 PSS、M1 冷启动、M6 多源、M8 帧率（有 adb 时用 `scripts/collect_android.sh` 或 `phase0_metrics.sh`）；以及 S1/S3 回归。回传后复评 G1。

---

## 5.10 v3 真机回传：S4 通过、S5 未完成与 v4 修复（2026-12-22）

- **S4-A Android 真机通过**：K40 v3「本地」页 100MB TXT 流式索引 **1953.5 ms**（门槛 ≤3000ms），文件 100.0MB、UTF-8、500 章、索引 33.9KB、造数 195ms、临时文件已清理；S4 全部验收项关闭（`S4.md §8`）。
- **S5 未通过（未完成）**：启动后 0.3 分钟即停止，`VmRSS` 显示「待采样」，无 adb PSS，不能判定 M2；同时发现 S5 500ms 刷新定时器为局部变量被提前释放（导致从不刷新）与停止态文案未复位。
- **修复 v4**：定时器改为进程期常驻（`Box::leak`）；停止时按保持时长写「未满 30 分钟，不计通过 / 已满 30 分钟 ✓」。v4 APK 11,674,351 字节，sha256 `8b0602dff3dbff216e50c5276538af63737b3391e25b5e140def940e01d3b40b`；清单同步 v4，仅需覆盖安装补跑 S5 30 分钟（有 adb 同时采 PSS/冷启动/gfxinfo）。
- **同批回归观察**：阅读页完整（第 1/4 页、翻 52 次、切图 P50 0.33/P95 0.49ms）；测试页 3/4 页、翻 50 次、P50 0.33/P95 0.45ms、恢复第 3 页、生命周期 7/8/0；S3 截图为旧版 21:07，本批未重跑。

---

## 5.11 G2a 评审记录（Phase 1a，2026-12-23）

| 判定项 | 结果 | 证据 |
|---|---|---|
| 50 源五链路报告产出 | ✅ | `XY-TEST-002 v1.0` §3/§6；`corpus/reports/t21/final2/` |
| 失败逐源归因（站点单列） | ✅ | 引擎/规则 23、站点 9、网络 0；逐源原始 JSON 50 份 |
| Android alpha APK 可安装运行 | ✅ 安装/启动/图标/版本（用户 K40 回传） | `dist/星阅Alpha-v0.1.0-alpha.1-arm64.apk`（20.82 MiB，arm64） |
| 主链路无 P0/P1 | 🟡 Linux/主机侧通过；K40 完整手工清单待 1b 首轮补录 | `XY-TEST-001 v0.2` §5 |
| 性能不劣于 Phase 0 基线 | ✅ 主机/Alpha 代理由既有测试覆盖 | `XY-TEST-001 v0.2` §7；K40 指标 1b 回归补测 |
| 已实现范围与延期清单 | ✅ | PLAN-004 §1 排除清单 + §7 T22–T28 |

- **结论：G2a 带条件通过，进入 Phase 1b（下一任务 T22）**。
- **条件**：① 1b 首轮真机回归补录 K40 阅读/搜索/进度恢复/返回手势截图；② 23 条引擎侧缺口进 1b backlog，G2（内测版）前收敛（发现脚本数组协议、JS 宿主 API、规则语法残留优先）；③ 不新增 1a 范围外功能。
- **T21 顺带修复**：AnalyzeUrl `@js:`/相对 URL、`@put` 多变量/`@get` 直取、CSS 多索引/`:contains`/多 class；根 workspace 131 测试通过。

---

## 6. 变更记录

| 日期 | 版本 | 变更内容 | 变更人 |
|---|---|---|---|
| 2026-12-22 | v1.0 | 建立文档管理台账；登记 XY-DESIGN-001（v2.0 评审稿）与 12 份待创建文档；确定编号规范、目录规范、撰写顺序 | 项目负责人 |
| 2026-12-22 | v1.1 | 流程自检修正：待建文档计数勘误；PLAN-002 升为 P0 并与 COMPAT-001 v0.1 并行；ADR 登记改为 XY-ADR-0000 模板与索引；新增 XY-PLAN-003（已建，评审中）、XY-PLAN-004、XY-SPEC-004，待建文档 14 份；更新依赖图与评审表 | 项目负责人 |
| 2026-12-22 | v1.2 | 新增并登记 XY-PLAN-001《Phase 0 技术验证计划 v1.0》（评审中）；从待建清单移除；评审表加入计划评审行；待建文档 13 份 | 项目负责人 |
| 2026-12-22 | v1.3 | 按确认结论完成"第二项任务"：① 新增并登记 XY-COMPAT-001 v0.1（起草中）、XY-PLAN-002 v1.0（评审中）、XY-ADR-0000 v1.0（已定稿）、XY-ADR-0001（已接受，GPL-3.0-or-later）、XY-ADR-0002（已接受，全 Rust 核心 + Go 工具链），待建 13 → 10 份；② XY-PLAN-003 回写 §6 四项确认并升 v1.1（文件同步改名）；③ 评审表补 PLAN-002 / COMPAT-001 v0.1 / ADR 记录并去重；④ 依赖图与"当前就做"更新；头部当前阶段更新为"阶段 0 准备" | 项目负责人 |
| 2026-12-22 | v1.4 | 阶段 0 收尾：① 步骤 0.1 自检评审通过——DESIGN-001 修订并升 v2.1（F1–F4：仓库结构/许可措辞/Phase 0 补 S0 与 1a+1b/附录 C 编号与文档树），PLAN-003 v1.1、PLAN-001、PLAN-002、COMPAT-001 v0.1 结论记为通过；新增 §5.1 评审记录（F1–F7）与 §5.2 阶段 0 门禁记录；② 步骤 0.2 D0 建仓——设计文档归档 `docs/design/` 并登记为 v2.1 已定稿，落 LICENSE/NOTICE/.gitignore/README，docs 八子目录与预留目录就位；③ §4 依赖图与"当前就做"更新为 Phase 0 启动（S0 D1–D5 + S1 D1–D7）；头部当前阶段改为"阶段 0 完成 → Phase 0 待启动" | 项目负责人 |
| 2026-12-22 | v1.7 | S2 选源预检完成：① 新增预检工具 `spikes/s2-js-host/precheck/precheck.py`，预检 179 源，锁定 20 主选（5/8/3/1/2/1）+ 候补，产物 `S2-precheck.md`、`s2-candidates.json`；② 台账登记 XY-S2-PRE 行，新增 §5.4 S2 预检记录；③ §4 "当前就做"改为 S2 harness 实现与 20 源实测（头号风险：WEBVIEW/JSON 无 OK 候补）；④ 头部阶段更新 | 项目负责人 |
| 2026-12-22 | v1.6 | S0 反馈确认落地：① 用户确认 S0 建议后，XY-PLAN-001 升 v1.1（S2 配额 JSON/WEBVIEW ≥5/≥5、TOP20 锁定、上下文扩展、选源排除项、S0 路径对齐）、XY-PLAN-002 升 v1.1（T1/T2 完成回填、T3–T5 未开始、仅标准库）；② 评审表补两行，§5.3 补"反馈采纳"；③ §4 依赖图与"当前就做"改为 S2 验证准备（候选预检）→ S2 实现 → S1 真机；④ 头部阶段更新 | 项目负责人 |
| 2026-12-22 | v1.5 | S0 完成：① 登记新文档 XY-SPIKE-S0（S0 简报 v1.0，已完成·PASS）并在 §2 增加"验证简报 XY-SPIKE-Sxx"类别；② XY-COMPAT-001 由 v0.1 升 v0.2（S0 数据回填、§3.8 上下文语义、API 92 项、评审中·供 S2）；③ 新增 §5.3 S0 验收记录，评审表补 COMPAT v0.2 与 S0 行；④ 依赖图与"当前就做"更新为 S1 启动 + S2 准备；⑤ 头部阶段改为"Phase 0 进行中：S0 完成" | 项目负责人 |

| 2026-12-22 | v1.8 | S2 首轮实测与文档回填：① 登记 XY-SPIKE-S2（S2 简报 v1.0，S2-A 未达阈值）；② XY-COMPAT-001 升 v0.3（§10：20 源归因、C2 冻结清单、Rhino 结论、上下文方法、StrResponse/JsURL、阶段默认值、R fixture）；③ 新增 §5.5 S2 实测记录与会话评审行；④ "当前就做"更新为退路 B 专项；⑤ 头部阶段更新 | 项目负责人 |

| 2026-12-22 | v1.9 | S2 扩大抽样实测：① 新增 `expanded_sample.py`，分层随机抽 120 源并预检（OK 29/HOME_ONLY 15/BLOCKED 42/DEAD 34）；② 44 个可达源 harness 快跑档实测 5 PASS/4 PARTIAL/35 FAIL 并归因；③ 登记 XY-SPIKE-S2-EXP（S2-expanded.md）；④ harness 补 CSS `!` 多索引排除与 `S2_KEYS/S2_FAST/S2_HTTP_ATTEMPTS` 环境变量 | 项目负责人 |

| 2026-12-22 | v1.10 | 用户书源库抽样实测：登记 XY-SPIKE-S2-USER；50 可达源 13 PASS/5 PARTIAL/32 FAIL；记录 4 类新引擎缺口 | 项目负责人 |

| 2026-12-22 | v1.11 | 用户书源库补缺口并全量复测：登记 XY-SPIKE-S2-USER-FULL；399 可达源 106 PASS/80 PARTIAL/213 FAIL | 项目负责人 |

| 2026-12-22 | v1.12 | 用户书源库第二轮补强（jsLib 注入、`{{@rule}}` 模板子规则、`li!-1`、`:matches`、HashMap）并复测 399 源：108 PASS/82 PARTIAL/209 FAIL（27.1%） | 项目负责人 |

| 2026-12-22 | v1.13 | 第三轮补强（t2s/s2t、3DES/DES/AES 旧式加解密、XPath 子集、列表 @js、&&、CSS 归一化）并复测 399 源：109 PASS/81 PARTIAL/209 FAIL（27.3%），missing_apis 仅剩 WebView 2 项 | 项目负责人 |

| 2026-12-22 | v1.14 | S1 原型与 S3 纵向切片：① 登记 XY-SPIKE-S3（S3 简报 v1.0）、XY-SPEC-002（v0.1 草案）、XY-ADR-0005（提议中），待建清单移除 XY-SPEC-002；② 记录 S1 APK 构建完成待 K40 真机、S2 用户源复测收尾；③ 更新依赖图与“当前就做”为真机复核 + S4/S5；④ 头部阶段更新 | 项目负责人 |

| 2026-12-22 | v1.15 | S2 收尾 + Phase 0 统一真机验收包：① S2 正式收尾（不判定通过；S2-L1–L6 遗留/缓解/截止日与 G1 建议落入 §5.6 与 `S2-user-full.md §7`）；② 构建 `星阅Phase0.apk`（11MB，`com.xingyue.phase0`）——修复 K40 反馈的搜索键盘不弹出与返回手势逻辑，新增自动翻页 50 次与 S3 基准页/跨端指纹/页图预览；③ 新增 `PHASE0-DEVICE-CHECKLIST.md`、`scripts/phase0_metrics.sh`、`assets/fonts/XingYueDeviceSans.otf` 与 `xy_text::layout_fingerprint_sha256`；④ 头部阶段、S2/S3 台账行与“当前就做”更新 | 项目负责人 |

| 2026-12-22 | v1.16 | K40 真机回传与 v2 验收包：① S1 键盘弹出、浮层返回、阅读页返回拦截经用户确认通过，新建 `S1.md`；② S3 真机：S3-B/D/E 通过，**S3-C P90 42.4ms 未达标**，回填 `S3.md §10` 与 ADR-0005（退路 C 评估中）；③ v2 `星阅Phase0.apk`（sha256 `2111f4e8…`）：安全区避让、强制浅色 Palette、重绘 4 张测试页图、基准页新增 0.75x 备选光栅实测；④ 更新 `PHASE0-DEVICE-CHECKLIST.md`、台账与“当前就做” | 项目负责人 |

| 2026-12-22 | v1.17 | K40 v2 复测通过：① S1 复测确认顶部完整、搜索框文字清晰、阅读页完整；② S3 全部达标（S3-C P50 10.1/P90 10.2ms ≤30ms；S3-B P90 5.4ms；S3-D 194ms/14.1MB；S3-E 指纹一致），不启用退路 C；③ ADR-0005 转已接受，`S3.md §11` 记录 v1/v2 读数差异与复跑建议；④ 索引与“当前就做”更新为 G1 评审准备 | 项目负责人 |

| 2026-12-22 | v1.18 | S4 本地书解析完成：① 生成样本集 TXT 20（含 100MB 生成大文件）+ EPUB 10 + 安全 3 与 manifest；② `spikes/s4-local-books` 自研解析器：TXT 19/19 解码一致、69/69 分章 100%、100MB 打开到目录 235.7ms/索引 78.3KB；EPUB 9/9 可读 + 1 非法包拒绝 + 3/3 安全样本拦截；③ `ebook-rs 0.23.1` 同集对照（EPUB 10/10，但路径穿越/XXE 未拦截、TXT 不支持 GB18030/Big5 且无分章）；④ 新建 `S4.md` 与 `XY-ADR-0006`（不引入 ebook-rs，采用受控最小解析器），台账/阶段/“当前就做”更新 | 项目负责人 |

| 2026-12-22 | v1.19 | S5 基线与 G1 评审表：① 新建 `S5-baseline.md`：8 项指标对照，M4/M7 达标、M2/M3/M5 部分、M1/M6/M8 未采集、Windows 缺位，S5-A 不通过（不完整）；② S5-B 完成 A1–A6 差距归因与截止日；③ 新增 `spikes/s5-baseline/` 桌面/Android 采集脚本与 `baseline.json`；④ 索引新增 §5.7/§5.8 G1 评审表（草稿，建议总判定不通过/暂缓），台账加 XY-SPIKE-S5，“当前就做”改为 G1 复审准备 | 项目负责人 |

| 2026-12-22 | v1.20 | S2 最终通过（XY-ADR-0009：C2 范围收敛 + 引擎确定性门禁/站点观察双层判定；selftest 19/19、bench 全过、用户库 27.3% 保留为观察）；XY-ADR-0008 + XY-SPEC-005 将 XY-IR 规则体系立项（外部 Legado 保留，Phase 1 1a 实施）；COMPAT v0.4、ADR-0000 索引、S2.md §13、S2-user-full §7.4 同步；v3 统一真机验收包重建（含 S4 100MB + S5 内存保持，sha256 `4448bf22…`）并更新清单；新增 §5.9，G1 表 S2 行改为通过（带条件） | 项目负责人 |

| 2026-12-22 | v1.21 | K40 v3 真机回传：S4-A Android 1953.5ms/500 章/33.9KB 通过（S4 全项关闭）；S5 仅保持 0.3 分钟且探针定时器被提前释放（已修为常驻 + 停止态文案），出 v4 APK（sha256 `8b0602df…`）；清单 v4 只需补跑 S5 30 分钟；新增 §5.10 | 项目负责人 |

| 2026-12-22 | v1.22 | K40 v4 探针临时结果回填 S5-baseline §8：VmRSS 186.4MB / VmHWM 194.4MB，保持 2.1 分钟停止（不计 S5-M2 通过）；待 30 分钟正式复测 | 项目负责人 |

| 2026-12-22 | v1.23 | 按负责人决定：S5 30 分钟复测延后，当前采用 v4 短时探针数据（VmRSS 186.4MB / VmHWM 194.4MB，保持 2.1 分钟）作为内存基线（S5-baseline §9，不宣称 M2 通过）；G1 总判定更新为带条件通过，未采集项转入 Phase 1 入口/首轮回归补齐 | 项目负责人 |

| 2026-12-22 | v1.24 | 按用户决定：XY-IR 规则引擎实施时点改为待定（项目完成后实现，不进入 Phase 1）；同步 ADR-0008 v1.1、XY-SPEC-005、ADR-0009、COMPAT v0.4、ADR-0000 与索引阶段/台账/G1 口径 | 项目负责人 |

| 2026-12-22 | v1.25 | 进入 Phase 1a 1a-1：新增并登记 XY-PLAN-004 v1.0（1a 任务拆解 T01–T21 与 G2a）、XY-SPEC-001 v0.5（数据模型/锚点/备份映射）、XY-SPEC-003 v0.5（trait/命令/线程/FFI），三份从待建清单移除；头部阶段更新为「Phase 1a 启动 · 1a-1 完成待评审」 | 项目负责人 |

| 2026-12-22 | v1.26 | 按用户「先以安卓端为主」：XY-PLAN-004 升 v1.1（1a 交付改为 K40 Android alpha APK，Windows 桌面壳移出 1a 转 1b backlog；T02/T06/T19/T20/T21 与风险同步 Android 构建约束）；XY-SPEC-001/003 同步 Android 构建与 FFI 优先口径 | 项目负责人 |

| 2026-12-22 | v1.27 | Phase 1a 1a-2 启动（Android 优先）：新增 `crates/xy-domain`（BookSource/Book/Chapter/Anchor/Progress/Bookmark/Highlight/ReplaceRule、XyError 诊断与 2KB 截断、CancelToken/CancelRegistry、JsEvaluator/PlatformBridge/ReaderSurface/TtsEngine trait、Command/Event 最小集）与 `crates/xy-storage`（0001_init 全表、WAL/外键、书源 JSON 导入导出保留未知字段、书架/章节缓存/进度后写胜出/替换规则/设置 DAO）；`cargo test -p xy-domain` 8/8、`-p xy-storage` 5/5 通过；两 crate 均通过 `cargo check --target aarch64-linux-android`（bundled SQLite + FTS5） | 项目负责人 |

| 2026-12-22 | v1.28 | Phase 1a 1a-2 第二批（T06–T09）：新增 `crates/xy-net`（reqwest 0.12 blocking + rustls、gzip、Cookie 罐、重定向 ≤5、超时、503/网络重试、显式取消检查、GB18030 回退；`HttpClient::permissive()` 仅用于书源兼容）、`crates/xy-rule`（迁入 S2 rule/html_dom/jsonpath/state，JS 通过 `install_js_hook` 解耦）、`crates/xy-js`（迁入 host/js/t2s_data，新增 `eval_js_with_cancel` 接入 QuickJS 中断处理器，`QuickJsEvaluator` 实现 `JsEvaluator`）；自查修正 `XyError::Script` 补 `rule`/`response_snippet` 字段与构造函数、`xy-storage::export_book_sources_json` 对无 raw_json 手工行重建全部已知 Legado 字段；测试：xy-net 8/8、xy-rule 2/2、xy-js 5/5（含 S2 19 项等价用例、并发 3、取消、2KB 摘要）；Android check 通过，rquickjs 仅 Android 启用 `bindgen` 特性（需 `LIBCLANG_PATH=$NDK/toolchains/llvm/prebuilt/linux-x86_64/lib`、`BINDGEN_EXTRA_CLANG_ARGS="--target=aarch64-linux-android26 --sysroot=$TRIPLE/sysroot -isystem $TRIPLE/lib/clang/21/include"`） | 项目负责人 |

| 2026-12-22 | v1.29 | Phase 1a 1a-2 自查与 T10：修正 `xy-js` 重复注入 jsLib、透传 `JsRequest.memory_limit_bytes`、`xy-net` 重试默认值对齐 S2 为 3 次并修正 Content-Type 大小写切片；新增 `crates/xy-source`（`StageContext` 五阶段默认变量注入与 bindings、`AnalyzeUrl` 的 `{{key}}/{{page}}/算术/JS` 模板、GBK/UTF-8 搜索词编码、`,{options}` 的 charset/method/body/headers/timeout/retry、`exploreUrl` 行/JSON 解析、正文清洗去脚本样式/块级换行/实体解码/50 字阈值、Rule 错误完整诊断字段）；`cargo test -p xy-source` 9/9、`-p xy-js` 6/6 通过，核心 crate 全量回归通过，`aarch64-linux-android` check 通过；同步 XY-SPEC-003 升 v0.6（Script 补 `rule`/`response_snippet`，补 JS 钩子实现说明），旧 v0.5 文件更名 | 项目负责人 |

| 2026-12-22 | v1.30 | Phase 1a 1a-2 T11/T12 与上一轮自查：新增 `xy-source` 链路执行器 `SourceEngine`（`search`、`search_with_fallback` 关键词/发现页回退、`explore`、`detail` 含 `init` 与 `tocUrl` 回退、`toc` 含 `nextTocUrl` 最多 5 页合并与章节 `,{options}` 透传）及规则组解析（SearchRule/ExploreRule 逐字段回退、BookInfoRule/TocRule/ContentRule 兼容对象或字符串/null）；修正 `xy-rule` HTML `href/src` 解析：仅对 URL 部分做绝对化、保留 `,{options}` 后缀（避免 `url::Url` 将 JSON 百分号编码导致章节 options 丢失）；补 5 项离线 fixture 端到端测试（STATIC/JS/ENCODING 搜索+发现+详情+目录、关键词/发现回退、空目录与 404 归因、取消短路）；`xy-source` 14/14、核心 crate 回归全过，`aarch64-linux-android` check 通过 | 项目负责人 |
| 2026-12-22 | v1.31 | 项目文档与流程盘点：① 索引新增 §0 当前状态速览（门禁链、1a T01–T21 进度、文档体系与口径校正）并重写 §4 文档地图/当前工作入口；② `XY-PLAN-003` 升 v1.2（Android 优先流程、1a 产出 K40 alpha APK、Windows 壳移至 1b、每轮开发闭环）；③ `XY-ADR-0000` 升 v1.2（ADR-0005/0006 去掉待 G1、关闭未触发预留项 0003/0004/退路 C）；④ 校正台账中 S5、ADR-0005/0006、SPEC-002 状态与 §5.7/§5.8 标题，README 同步 ADR 索引链接 | 项目负责人 |
| 2026-12-22 | v1.32 | Phase 1a T13 正文链路与缓存：`xy-source` 新增 `ContentCache`/`MemoryContentCache`/`content_cache_key` 与 `ContentOutcome`；`SourceEngine::content` 支持 `ruleContent.title/content/nextContentUrl`（多页上限 `CONTENT_MAX_PAGES=10`、循环去重、沿用前页请求头与 charset）、章节 `,{options}` 透传、清洗与 50 字阈值、缓存命中不重复请求；新增 4 项离线 fixture 测试（三源正文+分页、缓存命中计数、Referer 透传、短正文/缺规则诊断），`xy-source` 18/18、workspace 全量测试通过，`aarch64-linux-android` check 通过；`XY-SPEC-003` 升 v0.7（新增 §2.5 ContentCache/content 接口） | 项目负责人 |
| 2026-12-23 | v1.33 | Phase 1a T14 编排器与替换净化 + T13 自查修正：① `CancelToken::child` 单向子令牌；`HttpFetcher`/`SourceEngine::with_fetcher` 取回抽象；`SourceEngine::with_replace_rules`、`search_keys`（关键词回退）与 `search_with_fallback` 拆分、`search_batch`/`search_batch_default`（受控并发、单源超时、父取消、按源顺序合并按 `book_url` 去重）；② 新增 `replace` 模块（`replaceRegex` 的 `##`/JS、全局替换规则 正则/字面量、标题/正文/全部、排序与禁错）；③ T13 复查修正：正文分页记录重定向最终 URL 去重、缓存读写失败不阻断正文、`replaceRegex` 在实体解码后的规范化文本上执行、HTML 规范化/段落清理拆分；④ 新增 `xy-cli`（search/explore/detail/toc/content/chain、ReplayFetcher 离线 manifest），离线五链路与 S2 SRC-0272 录制页回放测试通过；⑤ 测试：`xy-source` 29（基座 9 + 链路 10 + 编排 5 + 替换 5）、`xy-cli` 2、workspace 全量 85 测试通过，`aarch64-linux-android` check 通过；`XY-SPEC-003` 升 v0.8 | 项目负责人 |
| 2026-12-23 | v1.34 | Phase 1a T15 本地书 TXT + T14 复查：① 新增 `crates/xy-local`，迁入 S4 TXT 能力：BOM/UTF-8/GB18030/Big5 编码检测、内置+自定义目录规则分章、2MiB 阈值、64KiB 有界分块流式索引（UTF-8 跨块校验、超长行跳过、标题跨块识别）、按需区间读取（换行规范化、256MiB 上限）、内存/流式统一 `TxtBook` 与 `LocalBookIndex`；② 新增 `LocalParser`/`LocalDocument`/`TxtParser` 统一入口与 `EpubParser` 占位（返回 `Unsupported`，不引入 zip/xml 依赖）；③ T14 复查修正 `search_batch` 已超时源迟到结果覆盖超时报告的竞态，补回归测试；④ 测试：`xy-local` 15（黄金 2 + 接口/错误 6 + 流式/大文件 7）、`xy-source` 30、`xy-cli` 2、workspace 全量 101 通过；S4 黄金样本 TXT 19/19 解码 SHA 一致、69/69 分章一致；Linux release 100MB 流式索引 394.3ms / 1200 章；`aarch64-linux-android` check 通过；⑤ `XY-SPEC-003` 升 v0.9（§2.8 本地书接口、§5 本地书工作线程、§7 EPUB 待定） | 项目负责人 |
| 2026-12-23 | v1.35 | Phase 1a T16 `xy-text` 迁移与锚点：① `LayoutOptions` 增加链式基本设置（viewport/margins/font_size/line_height/font_family/alignment）与 `validate`；② `LayoutEngine::with_family` 用 `FontInfoOverride` 注册单字体族、新增 `font_family()`/`try_layout`，新增一次性 `layout_chapter`；`LayoutError::InvalidOptions`；③ `ChapterDoc::char_len/plain_text/anchor_for_char_offset/char_offset_for_anchor` 实现章节级 `char_offset` 与块锚点全偏移往返（文本块边界/章末/非文本块/空文档规则）；④ `LayoutResult::locate_char_offset/locate_anchor` 与 `AnchorLocation`/`LineLocation`，支持块末/章末归一化、换字号/行距后恢复原字符所在页与行；⑤ 测试：`xy-text` 25 黄金 + 5 锚点/API = 30，workspace 全量 106 通过；`aarch64-linux-android` check 通过；⑥ `XY-SPEC-002` 升 v0.2（§7.1–§7.3、§8.1）；T15 复查确认无阻断错误 | 项目负责人 |
| 2026-12-23 | v1.36 | Phase 1a T17 `xy-render`：① 新增 `crates/xy-render`：`PageRenderer`（vello_cpu 0.5，复用 `RenderContext`/`Resources`/`Pixmap`，RGBA8 `PageFrame`）、`RenderTheme`（paper/sepia/dark）、`render_single_page`；② `PageCache` 40MiB 字节预算 LRU（`PageCacheKey`=场景+主题+页码，`get_or_render`/`CachedFrame`，超容量不缓存）；③ `CpuReaderSurface` 实现 `xy_domain::ReaderSurface`；④ 10 项测试：布局指纹 `e7b294a6…` 与 Phase 0 一致、S3 第 1/2 页像素 SHA-256 一致、主题/图片/分隔线、输入校验、缓存 LRU、尺寸切换复现；⑤ Linux release 1080×2400 P50 3.74ms/P90 3.79ms（≤30ms），`aarch64-linux-android` check 通过，workspace 全量 116 通过；⑥ `XY-SPEC-003` 升 v1.0（§2.3、§2.9、§1 依赖方向）；⑦ 用户提供三张图标候选存至 `assets/icons/`（PNG+WebP+说明） | 项目负责人 |
| 2026-12-23 | v1.37 | Phase 1a T18 阅读/排版服务 + 进度：① 新增 `crates/xy-reader`（依赖 `xy-local`/`xy-text`/`xy-render`/`xy-storage`/`xy-domain`）：`ReadingService` 章节打开→构建规范化 `ChapterDoc`→`xy-text` 分页→`xy-render` 光栅事件流（`ChapterOpened`/`PageRendered`，页面缓存复用）；② `LocalBookSource` 本地 TXT 入库（`books`/`chapters`，`source_url=local://local`，0 章以「正文」单章兜底）与 `MemoryBook`；③ `ProgressManager` 500ms trailing debounce + 切章/`shutdown`/`Drop` flush、`MemoryProgressStore`/`Storage` 进度读写、Unix 毫秒 `updated_at`；④ `ReaderViewModel` 纯数据 DTO 与 fixture；⑤ `xy-cli read` 子命令与真实双进程测试（第二进程 `--resume` 从同一 SQLite 恢复第 2 章偏移 33）；⑥ 测试：`xy-reader` 12、`xy-cli` 3、workspace 全量 129 通过；20 万字（40 章×5000 字）切章 12MiB 缓存始终 ≤1 页；`aarch64-linux-android` check（两 crate）与 `clippy --no-deps` 通过；⑦ `XY-SPEC-003` 升 v1.1（§2.10、§2.7、§1、§7） | 项目负责人 |
| 2026-12-23 | v1.38 | Phase 1a T19 Android 最小壳：① 新增 `apps/android`（独立 `[workspace]`，`xingyue-android` cdylib+rlib，包名 `com.xingyue.reader`）：`ui/app.slint` 5 页签（书架/阅读/搜索/书源/设置）；`src/app_core.rs` 无 Slint 逻辑（示例书生成/注册、书架进度、书源导入、搜索装配、主题、`NavState`、`ReaderSession`）；`src/lib.rs` `UiContext`/Slint 绑定/Android IME JNI/生命周期；② 阅读接入真实 `xy-reader`（`open_resumed`、`PageFrame`→`slint::Image`、翻页/切章、500ms tick 与切页/暂停/返回 flush）；搜索后台线程 `search_batch` + `mpsc` 轮询；书源 JSON 导入计数；主题 paper/sepia/dark 持久化并重绘当前页；③ 复用 S1 安全区/IME 重试/返回手势（浮层→阅读首次拦截 2.5s 再按回书架→其它页回书架→书架退出）；④ T19 主机测试 10 通过、`clippy --all-targets --no-deps -D warnings` 通过、`aarch64-linux-android` check 通过、release APK 产出（`dist/星阅T19-shell.apk`，21,484,004 字节，sha256 `def54f88…`，≤25MB），根 workspace 129 测试保持通过；⑤ `XY-SPEC-003` 升 v1.2（新增 §2.11、修正 §6 FFI 与 §5 线程口径、登记 T18 复查：SPEC-001 `local://<id>` 与实现 `local://local` 文案不一致，非阻断待统一）；⑥ 新增 `apps/android/README.md`、`PHASE1A-T19-DEVICE-CHECKLIST.md`；K40 真机待回传（无 adb，不虚报通过） | 项目负责人 |

| 2026-12-23 | v1.39 | 项目全景梳理 + UI 设计 + 开源参考：① 新建并登记 `XY-DESIGN-002 v0.1`（UI 视觉与交互规范，评审中），从待建清单移除；内容含 T19 现状基线、Legado/阅读 MD3/Readest/Anx Reader/ReadYou/Foliate/KOReader/Thorium 等参考与许可证边界、M3 Token/组件/5 页签规格、阅读交互、无障碍、验收清单与 T20/1b/Phase2 路线；② 修正 §4「当前就做」残留的 T18 旧文案，改为 T19 K40 回传 + T20 + T21 + 文档同步；③ 同步 §0/§0.2/§3/§4 与头部版本；未改核心代码/APK | 项目负责人 |
| 2026-12-23 | v1.40 | 阅读页空白修复 + UI 定稿 + 项目文档重梳理：① UI 原型 v0.7 修复阅读页窄屏正文右侧大块空白（`.reader-screen .reader-stage .paper-page{max-width:none;width:100%}` 覆盖遗留 `@media (max-width:900px)` 的 `max-width:250px`），UI 其余不变；② 新增 `XY-OVERVIEW-001 v1.1` 项目总览（定位/已确认决策、当前真实状态、代码与运行时架构、阶段/研发/UI 原型/文档治理流程、文档地图、9 项审计修复、9 项待决、后续步骤）；③ 设计文档 v2.1→**v2.2**（G7：RSS/统计进 1.0；§5.1 三主题；§5.2 五页签 IA；§8 Phase 2/3 范围；§3.2/§6.1 现状映射）；④ `XY-DESIGN-002` v0.1→**v0.2**（重写对齐原型 v0.7：暖纸色系、五页签、12 屏规格、阅读页满宽与三主题、验收清单）；⑤ `XY-PLAN-003` v1.2→**v1.3**（1b-0、UI 原型先行流程、文档重构流程、Phase 2/3 范围、§5.1 审计）；⑥ `XY-PLAN-004` v1.1→**v1.2**（状态回填 T19 🟡/T20–T21 ⬜、排除清单更新、§7 1b 任务 T22–T28）；⑦ `XY-SPEC-001` v0.5→**v0.6**（本地书 `source_url` 统一 `local://local`，关闭 T18 复查遗留；注明 RSS/统计表 1b/2 增补）；⑧ README 与本索引同步，`git mv` 升版不并行维护；核心代码未改，`cargo test --workspace` 129 通过复核 | 项目负责人 |
| 2026-12-23 | v1.41 | T20 Android 构建与 Alpha APK：① `apps/android/Cargo.toml` 升版本 `0.1.0-alpha.1`，接入 `resources = "res"` 与 `application.icon = "@mipmap/ic_launcher"`；② 新增 `apps/android/res/`（自适应图标 `mipmap-anydpi-v26/ic_launcher.xml` + 各密度前景/传统 mipmap，由 `assets/icons/xingyue-icon-ink-book.png` 导出；cream-gold/night-star 可切换）；③ 新增 `apps/android/scripts/build-alpha.sh`（环境检查→release 构建→apksigner 验证→≤25MiB→`dist/` 归档 + `.sha256`/`.info.txt`），产出 `dist/星阅Alpha-v0.1.0-alpha.1-arm64.apk`（21,833,114 字节 / 20.82 MiB，sha256 `3346c086695bea846afc2df37dbaf8df610e41738570cb7b94c233f9159bfa0b`，versionName `0.1.0-alpha.1` / versionCode 16777472，debug 签名）；④ `NOTICE` 补字体 OFL 与 Android 发行物说明；设置页版本文案同步；⑤ 新增 `XY-RUNBOOK-001 v0.1`、`XY-TEST-001 v0.1` 并登记台账、从待建清单移除；⑥ `XY-PLAN-004` v1.2→v1.3（T20 🟡 回填）、`XY-OVERVIEW-001` v1.0→v1.1；README / apps/android/README 同步；⑦ 验证：apps/android `cargo test --lib` 10 通过、clippy 通过、apksigner 校验通过；根 workspace 129 未改核心；T20 待 K40 安装确认，T21 仍 ⬜ | 项目负责人 |
| 2026-12-23 | v1.43 | T22 UI Token 与导航壳：① `apps/android/ui/tokens.slint` 暖纸/MD3 Token（primary `#355685`、surface `#F7F4EE` 等）；`ui/app.slint` 新五页签（书架/发现/订阅/设置/首页，首页可隐藏）+ 阅读页独立全屏；发现/订阅/首页占位，设置暂留书源/搜索入口；② `app_core::NavState{tab, reader_open, show_home}`、`ui_show_home` 持久化与隐藏回退、`TAB_*` 常量；③ 版本 `0.1.0-alpha.2`，构建 `dist/星阅Alpha-v0.1.0-alpha.2-arm64.apk`（21,882,266 字节 / 20.87 MiB，sha256 `ddb3dc2e…`），新增 `PHASE1B-T22-DEVICE-CHECKLIST.md`；④ apps/android 主机测试 11 通过；⑤ PLAN-004 v1.4→v1.5、OVERVIEW-001 v1.2→v1.3、索引 v1.42→v1.43，README/apps/android README 同步；T22 🟡 待 K40 确认 | 项目负责人 |
| 2026-12-23 | v1.42 | T21 50 源冒烟 + G2a：① 固定种子 20261223 从 S2 v3 可达 399 源抽 50（JS 26/STATIC 17/ENCODING 7）；Linux CLI 五链路 PASS 18 / PARTIAL 11 / FAIL 21（36.0%），搜索 29、详情 25、目录 19、正文 18；发现 34 源 PASS 20；归因引擎 23 / 站点 9 / 网络 0；② 修复 `xy-source/url.rs`（`@js:`/`<js>` URL 模板、相对 URL）、`xy-rule/rule.rs`（多变量 `@put`、`@get` 直取）、`xy-rule/html_dom.rs`（`:contains`、多索引、排除索引尾点、多 class），新增 2 测试，根 workspace **131 通过**；③ 新增 `tools/t21_smoke.py`、`XY-TEST-002 v1.0`、`corpus/reports/t21/final2/`；④ 用户 2026-12-23 K40 确认安装/启动/图标/版本正常，T19/T20 转 ✅；⑤ `XY-PLAN-004` v1.3→**v1.4**（T19–T21 ✅、G2a 带条件通过）、`XY-OVERVIEW-001` v1.1→**v1.2**、`XY-TEST-001` v0.1→**v0.2**；README / apps/android/README 同步；⑥ 下一任务 T22（1b UI 改版） | 项目负责人 |
---

## 7. 台账维护检查清单

- [ ] 新增文档已分配编号并登记到 §3
- [ ] 现有文档状态/版本/日期与实际文件一致
- [ ] 变更记录已追加
- [ ] 已废弃文档保留编号并注明取代关系
- [ ] 本文件头部"当前阶段"与实际项目阶段一致
