# 星阅 XingYue

兼容 Legado 生态的跨平台原生阅读器：**Rust 核心 + Slint UI + 自研中文排版 + Material 3**，Android / Windows 双端，当前先以 Android 为主。

> 当前状态（2026-12-23，T20 完成后）：**Phase 1a「Android 核心闭环」收尾中**。Phase 0 已收口（G1 通过）；1a 核心 11 个 crate 已落地，`cargo test --workspace` **129 通过 / 0 失败**；Android 壳主机测试 10 通过、clippy 通过。**T19** 最小壳 `dist/星阅T19-shell.apk` 待 K40 验收回传；**T20 Alpha APK 已构建**：`dist/星阅Alpha-v0.1.0-alpha.1-arm64.apk`（版本 `0.1.0-alpha.1`，21,833,114 字节 / 20.82 MiB，sha256 `3346c086…`，debug 签名，接入墨底白书自适应图标，可切换），构建脚本 `apps/android/scripts/build-alpha.sh`；**T20 待 K40 安装启动确认**；T21 50 源冒烟与 G2a 未开始。**UI 原型 v0.7 已定稿**（12 屏看板 `assets/design/ui-prototype-phase1b-board.png`），阅读页窄屏正文右侧空白已修复；已确认 **RSS/订阅与阅读统计进 1.0**，1b 按原型落地（PLAN-004 v1.3 §7 T22–T28）。XY-IR 规则引擎待定，项目完成后实施。

完整状态与文档导航见 [XY-OVERVIEW-001 项目总览](docs/guide/XY-OVERVIEW-001_项目总览_架构流程与文档地图_v1.1.md)。

## 1. 定位（摘要）

- **书源生态**：兼容 Legado 3.x 书源 JSON 与规则表达式，兼容性按 C0–C4 分级契约验收，不承诺"100% 兼容"。
- **原生阅读**：主阅读链路零 WebView；自研中文排版（避头尾、标点挤压、两端对齐），Android 与 Windows 行为一致。
- **数据迁移**：支持 Legado 备份 ZIP 导入导出、WebDAV 进度互通与 `legado://` 深链（按路线图分阶段交付）。
- **本地书**：TXT（编码/分章/大文件）与 EPUB（可重排）完整可读。

完整设计见 [设计文档 v2.2](docs/design/星阅跨平台阅读器-项目设计文档-v2.2.md)。

## 2. 文档入口

**唯一入口：[00-项目文档总索引](00-项目文档总索引.md)（XY-DOC-00，v1.40）** —— 查文档、看状态、追溯变更都从这里开始。

| 编号 | 文档 | 说明 |
|---|---|---|
| XY-OVERVIEW-001 | [项目总览：架构、流程与文档地图 v1.1](docs/guide/XY-OVERVIEW-001_项目总览_架构流程与文档地图_v1.1.md) | 一张图看懂定位/已确认决策、当前真实状态、代码与运行时架构、阶段/研发/UI/文档流程、文档地图、待决事项、后续步骤 |
| XY-DESIGN-001 | [设计文档 v2.2](docs/design/星阅跨平台阅读器-项目设计文档-v2.2.md) | 10 章 + 3 附录：竞品、兼容契约、架构、子系统、MD3、工程、性能/安全/许可、路线图、风险；v2.2 回填 RSS/统计进 1.0 与 UI v0.7 IA |
| XY-DESIGN-002 | [UI 视觉与交互规范 v0.2](docs/design/XY-DESIGN-002_UI视觉与交互规范_v0.2.md) | 对齐原型 v0.7 的 Token/组件/页面规格（五页签、书架、发现、分类书单、订阅、首页/统计、阅读页三主题）、验收清单与待确认项（已定稿） |
| UI 原型 | [Phase 1b 交互原型 v0.7](docs/design/ui-prototype-phase1b.html) · [12 屏看板](assets/design/ui-prototype-phase1b-board.png) | 交互事实源；单文件 HTML 可本地打开；已发布在线应用 |
| XY-PLAN-003 | [项目流程与文档地图 v1.3](docs/plan/XY-PLAN-003_项目流程与文档地图_v1.3.md) | 阶段 0–4 步骤、门禁与横切流程；v1.3 同步 1.0 范围、UI 原型先行流程、文档重构流程与 Phase 1b UI 落地 |
| XY-PLAN-004 | [Phase 1 迭代计划与任务拆解 v1.3](docs/plan/XY-PLAN-004_Phase1迭代计划与任务拆解_v1.3.md) | 1a 任务册（T01–T21）与 G2a 退出标准；v1.3 回填 T20 🟡（Alpha APK 构建完成，待 K40 安装）并保留 1b 预备任务 T22–T28 |
| XY-RUNBOOK-001 | [构建、发布与故障处置手册 v0.1](docs/runbook/XY-RUNBOOK-001_构建发布与故障处置手册_v0.1.md) | Android Alpha 构建环境、脚本用法、图标/版本/体积规则、验证清单、安装交付、回滚与故障处置（T20 产出） |
| XY-TEST-001 | [测试计划与兼容性周报模板 v0.1](docs/test/XY-TEST-001_测试计划与兼容性周报模板_v0.1.md) | 测试分层/命令、缺陷分级与 G2a 门禁、T21 50 源冒烟模板、K40 手工清单、周报与性能/体积回归表（T20 产出） |
| XY-PLAN-001 | [Phase 0 技术验证计划 v1.1](docs/plan/XY-PLAN-001_Phase0技术验证计划_v1.1.md) | S0–S5 量化通过标准、日程、G1 评审与退路 |
| XY-PLAN-002 | [Go 兼容性工具链规划 v1.1](docs/plan/XY-PLAN-002_Go兼容性工具链规划_v1.1.md) | T1–T5 工具职责与约定；T1/T2 最小版已完成 |
| XY-COMPAT-001 | [Legado 兼容性契约 v0.4](docs/compat/XY-COMPAT-001_Legado兼容性契约_v0.4.md) | JS 宿主 API 矩阵、C2 承诺范围、规则用例集与阶段默认值 |
| XY-SPEC-001 | [数据模型与互通协议规范 v0.6](docs/spec/XY-SPEC-001_数据模型与互通协议规范_v0.6.md) | SQLite DDL、FTS5、锚点与备份映射；v0.6 统一本地书 `local://local` 口径并注明 RSS/统计表待 1b/2 增补 |
| XY-SPEC-002 | [排版引擎规格书 v0.2](docs/spec/XY-SPEC-002_排版引擎规格书_v0.2.md) | 排版模型、分页规则、25 条黄金用例、章节锚点映射/恢复与公共排版 API |
| XY-SPEC-003 | [内部接口契约 v1.2](docs/spec/XY-SPEC-003_内部接口契约_v1.2.md) | trait、命令/事件、线程模型、正文缓存、编排/替换净化、调试 CLI、本地书 TXT 接口、页面光栅/缓存与 `ReaderSurface`、阅读服务/进度/ViewModel、`apps/android` Android 最小壳 |
| XY-ADR-0000 | [ADR 模板与决策索引 v1.2](docs/adr/XY-ADR-0000_ADR模板与决策索引_v1.2.md) | 决策记录规则与台账 |
| XY-SPIKE-S2 | [S2 简报](docs/plan/spike-reports/S2.md) | JS 宿主与 20 源实测；最终通过（C2 范围收敛）见 §13 |
| XY-SPIKE-S4 | [S4 简报](docs/plan/spike-reports/S4.md) | TXT/EPUB 本地书解析与 `ebook-rs` 对照；含 K40 100MB 结果 |
| XY-SPIKE-S5 | [S5 基线报告](docs/plan/spike-reports/S5-baseline.md) | 基线数据；§8/§9 为 v4 短时探针现行口径 |

## 3. 仓库结构（当前）

```
.
├── 00-项目文档总索引.md          # XY-DOC-00，唯一文档入口（v1.40）
├── LICENSE  NOTICE               # GPL-3.0-or-later 许可与第三方声明
├── Cargo.toml / Cargo.lock       # Rust workspace（apps/android 为独立 workspace，已 exclude）
├── apps/android/                 # T19 Android 最小壳（Slint 5 页签 + 核心接入；README/真机清单/独立 Cargo.lock）
├── dist/                         # 交付 APK：星阅T19-shell.apk、星阅Alpha-v0.1.0-alpha.1-arm64.apk（+ .sha256/.info.txt）
├── crates/
│   ├── xy-domain/                # 实体、错误、取消、Command/Event、trait
│   ├── xy-storage/               # SQLite + FTS5 DAO 与迁移
│   ├── xy-net/                   # reqwest+rustls、编码回退、重试、取消
│   ├── xy-rule/                  # Legado 规则子集、DOM/JSONPath、JS 钩子
│   ├── xy-js/                    # rquickjs 宿主、取消与内存上限
│   ├── xy-source/                # 阶段基座、AnalyzeUrl、搜索/发现/详情/目录/正文与缓存、编排/替换净化
│   ├── xy-local/                 # 本地书：TXT 编码/分章/流式索引/按需读章，EPUB 接口占位
│   ├── xy-cli/                   # 调试 CLI：5 链路 + chain + 离线回放 manifest + read（本地阅读/进度恢复）
│   ├── xy-text/                  # 排版引擎、章节锚点映射/恢复与公共 API（25 黄金 + 5 锚点测试）
│   ├── xy-render/                # vello_cpu 光栅、主题、LRU 页面缓存与 CpuReaderSurface（10 测试）
│   └── xy-reader/                # 阅读/排版服务：章节打开→布局→分页→光栅事件流、进度节流/恢复、ViewModel fixture（12 测试）
├── docs/
│   ├── design/                   # 设计文档 v2.2、UI 规范 v0.2、交互原型 ui-prototype-phase1b.html（v0.7）
│   ├── guide/                    # XY-OVERVIEW-001 项目总览
│   ├── runbook/                  # XY-RUNBOOK-001 构建/发布/故障手册
│   ├── test/                     # XY-TEST-001 测试计划与周报模板
│   ├── plan/  compat/  spec/  adr/  test/  runbook/
│   ├── plan/spike-reports/       # S0–S5 报告
│   └── compat/                   # XY-COMPAT-001、api-list.json、语料产物
├── spikes/                       # Phase 0 原型与统一真机验收包（s1-slint-android、s2-js-host、s3-render、s4-local-books、s5-baseline）
├── assets/design/                # 原型看板 PNG（v0.7 十二屏）
├── assets/icons/                 # 三张应用图标候选（PNG+WebP；当前 Alpha 采用 ink-book 导出到 apps/android/res/）
├── assets/testdata/rules/        # 规则表达式用例
├── tools/                        # Go 兼容性工具链（corpus、compat-scan）
└── corpus/                       # 本地语料工作区（gitignored）
```

> Slint Android 最小壳已于 T19 落地（`apps/android`，cargo-apk2 + NDK r30 + JDK 17 + debug 签名），当前仍为 1a 旧五页签（书架/阅读/搜索/书源/设置）；**不在此壳上直接改版**，UI 原型 v0.7 的新五页签与页面对应 1b 任务 T22–T28。T20 补齐构建脚本、`dist/` 发布与 NOTICE/RUNBOOK；Windows 桌面壳移到 Phase 1b/后续 backlog。

## 4. 当前下一步（按 XY-OVERVIEW-001 v1.1 §7）

1. **K40 一次回传 T19 + T20 安装确认**：按 `apps/android/PHASE1A-T19-DEVICE-CHECKLIST.md` 验 T19；安装 `dist/星阅Alpha-v0.1.0-alpha.1-arm64.apk`，确认可安装/启动、桌面图标与版本 `0.1.0-alpha.1` 显示正常。
2. **图标确认**：Alpha 暂用「墨底白书」（ink-book）自适应图标；如需换 cream-gold / night-star，替换 `apps/android/res/` 后重跑 `bash apps/android/scripts/build-alpha.sh`。
3. **T21**：按 `XY-TEST-001 v0.1` §4/§5 跑 50 源冒烟与 G2a 评审（Linux CLI + K40 APK 人工复核），补 `XY-SPEC-004` 验收清单。
4. **1b 启动（T22–T28）**：按 UI 原型 v0.7 与 XY-DESIGN-002 v0.2 落地新五页签、书架/发现/分类书单/订阅/首页统计/设置/阅读页三主题；同步补 RSS/统计表结构。
5. **待拍板**：WebDAV 是否随 1.0、挖孔安全区、音量键翻页、统计卡形态等（XY-OVERVIEW-001 §6）。

### S0 关键数字（速览）

- 语料：3 文件 → 原始 7568 → 去重 **4458**；快照 200（seed 20261222，`valid: true`）。
- 分层：STATIC 1761 · JS 1229 · JSON 7 · ENCODING 989 · WEBVIEW 7 · LOGIN 465；预计 C1 2559 / C2 1892 / C3 7。
- API TOP5：`ajax` 401 源 · `put` 230 · `get` 200 · `getString` 162 · `timeFormat` 111；A 档 P0 12/12 出现。
- 重要发现：`java` 是上下文门面（`AnalyzeRule` / `AnalyzeUrl` 实例），`put/getString/getElements/...` 并非 `JsExtensions` 固定成员 → 已写入 COMPAT-001 v0.2 §3.8。

## 5. 许可与合规

- 项目许可：**GPL-3.0-or-later**（见 [LICENSE](LICENSE)）。
- 第三方组件与参考项目：见 [NOTICE](NOTICE)。
- 本项目不提供、不内置任何书源或书籍内容；用户导入的书源与访问的内容由用户自行负责。