# 星阅 XingYue

兼容 Legado 生态的跨平台原生阅读器：**Rust 核心 + Slint UI + 自研中文排版 + Material 3**，Android / Windows 双端，当前先以 Android 为主。

> 当前状态（2026-12-23）：**Phase 1a「Android 核心闭环」1a-2 进行中**。Phase 0 已收口（G1 带条件通过）；1a-1 文档完成；已落地 `xy-domain`、`xy-storage`、`xy-net`、`xy-rule`、`xy-js`、`xy-source`（搜索/发现/详情/目录/正文与缓存、多源编排与替换净化）、`xy-local`（TXT 编码/分章/流式索引/按需读章，EPUB 接口占位）、`xy-text`（公共排版 API、章节锚点映射与换字号恢复，25 黄金 + 5 锚点/API 测试）、`xy-render`（vello_cpu 光栅、主题、40MiB LRU 页面缓存、`CpuReaderSurface`，10 测试）、`xy-reader`（阅读/排版服务、章节打开→布局→分页→光栅事件流、500ms 进度合并 + 切章/退出 flush、SQLite 恢复、`ReaderViewModel` fixture，12 测试）与调试 CLI `xy-cli`（含 `read` 双进程进度恢复，3 测试），并通过 `aarch64-linux-android` check。下一步：T19 Android Slint 壳。XY-IR 规则引擎待定，项目完成后实施。

## 1. 定位（摘要）

- **书源生态**：兼容 Legado 3.x 书源 JSON 与规则表达式，兼容性按 C0–C4 分级契约验收，不承诺"100% 兼容"。
- **原生阅读**：主阅读链路零 WebView；自研中文排版（避头尾、标点挤压、两端对齐），Android 与 Windows 行为一致。
- **数据迁移**：支持 Legado 备份 ZIP 导入导出、WebDAV 进度互通与 `legado://` 深链（按路线图分阶段交付）。
- **本地书**：TXT（编码/分章/大文件）与 EPUB（可重排）完整可读。

完整设计见 [设计文档 v2.1](docs/design/星阅跨平台阅读器-项目设计文档-v2.1.md)。

## 2. 文档入口

**唯一入口：[00-项目文档总索引](00-项目文档总索引.md)（XY-DOC-00，v1.37）** —— 查文档、看状态、追溯变更都从这里开始。

| 编号 | 文档 | 说明 |
|---|---|---|
| XY-DESIGN-001 | [设计文档 v2.1](docs/design/星阅跨平台阅读器-项目设计文档-v2.1.md) | 10 章 + 3 附录：竞品、兼容契约、架构、子系统、MD3、工程、性能/安全/许可、路线图、风险 |
| XY-PLAN-003 | [项目流程与文档地图 v1.2](docs/plan/XY-PLAN-003_项目流程与文档地图_v1.2.md) | 阶段 0–4 步骤、门禁与横切流程；v1.2 对齐 Android 优先 |
| XY-PLAN-004 | [Phase 1 迭代计划与任务拆解 v1.1](docs/plan/XY-PLAN-004_Phase1迭代计划与任务拆解_v1.1.md) | Android 优先的 1a 任务册（T01–T21）与 G2a 退出标准 |
| XY-PLAN-001 | [Phase 0 技术验证计划 v1.1](docs/plan/XY-PLAN-001_Phase0技术验证计划_v1.1.md) | S0–S5 量化通过标准、日程、G1 评审与退路 |
| XY-PLAN-002 | [Go 兼容性工具链规划 v1.1](docs/plan/XY-PLAN-002_Go兼容性工具链规划_v1.1.md) | T1–T5 工具职责与约定；T1/T2 最小版已完成 |
| XY-COMPAT-001 | [Legado 兼容性契约 v0.4](docs/compat/XY-COMPAT-001_Legado兼容性契约_v0.4.md) | JS 宿主 API 矩阵、C2 承诺范围、规则用例集与阶段默认值 |
| XY-SPEC-001 | [数据模型与互通协议规范 v0.5](docs/spec/XY-SPEC-001_数据模型与互通协议规范_v0.5.md) | SQLite DDL、FTS5、锚点与备份映射 |
| XY-SPEC-002 | [排版引擎规格书 v0.2](docs/spec/XY-SPEC-002_排版引擎规格书_v0.2.md) | 排版模型、分页规则、25 条黄金用例、章节锚点映射/恢复与公共排版 API |
| XY-SPEC-003 | [内部接口契约 v1.1](docs/spec/XY-SPEC-003_内部接口契约_v1.1.md) | trait、命令/事件、线程模型、正文缓存、编排/替换净化、调试 CLI、本地书 TXT 接口、页面光栅/缓存与 `ReaderSurface`、阅读服务/进度/ViewModel |
| XY-ADR-0000 | [ADR 模板与决策索引 v1.2](docs/adr/XY-ADR-0000_ADR模板与决策索引_v1.2.md) | 决策记录规则与台账 |
| XY-SPIKE-S2 | [S2 简报](docs/plan/spike-reports/S2.md) | JS 宿主与 20 源实测；最终通过（C2 范围收敛）见 §13 |
| XY-SPIKE-S4 | [S4 简报](docs/plan/spike-reports/S4.md) | TXT/EPUB 本地书解析与 `ebook-rs` 对照；含 K40 100MB 结果 |
| XY-SPIKE-S5 | [S5 基线报告](docs/plan/spike-reports/S5-baseline.md) | 基线数据；§8/§9 为 v4 短时探针现行口径 |

## 3. 仓库结构（当前）

```
.
├── 00-项目文档总索引.md          # XY-DOC-00，唯一文档入口（v1.37）
├── LICENSE  NOTICE               # GPL-3.0-or-later 许可与第三方声明
├── Cargo.toml / Cargo.lock       # Rust workspace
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
│   ├── design/  plan/  compat/  spec/  adr/  test/  runbook/  guide/
│   ├── plan/spike-reports/       # S0–S5 报告
│   └── compat/                   # XY-COMPAT-001、api-list.json、语料产物
├── spikes/                       # Phase 0 原型与统一真机验收包（s1-slint-android、s2-js-host、s3-render、s4-local-books、s5-baseline）
├── assets/icons/                 # 用户提供的三张应用图标候选（PNG+WebP，T19/T20 再选用）
├── assets/testdata/rules/        # 规则表达式用例
├── tools/                        # Go 兼容性工具链（corpus、compat-scan）
└── corpus/                       # 本地语料工作区（gitignored）
```

> Slint Android 壳与 `cargo-apk2` 打包将在 T19/T20 落地；Windows 桌面壳移到 Phase 1b/后续 backlog。

## 4. 当前下一步（按 XY-DOC-00 §0/§4）

1. **T19**：Android Slint 壳（1a 最小，Android 优先）：基于 `spikes/s1-slint-android` 升级为 `apps/android`，书架/阅读/搜索/书源导入/设置最小页；阅读页接入 `xy-reader` 的 `ReaderViewModel` 纯数据与 `PageFrame`。
2. **T20–T21**：Android alpha APK（使用 `assets/icons/` 选定图标，≤25MB）、50 源冒烟 G2a；真机项合并单 APK/单清单一次验收。

### S0 关键数字（速览）

- 语料：3 文件 → 原始 7568 → 去重 **4458**；快照 200（seed 20261222，`valid: true`）。
- 分层：STATIC 1761 · JS 1229 · JSON 7 · ENCODING 989 · WEBVIEW 7 · LOGIN 465；预计 C1 2559 / C2 1892 / C3 7。
- API TOP5：`ajax` 401 源 · `put` 230 · `get` 200 · `getString` 162 · `timeFormat` 111；A 档 P0 12/12 出现。
- 重要发现：`java` 是上下文门面（`AnalyzeRule` / `AnalyzeUrl` 实例），`put/getString/getElements/...` 并非 `JsExtensions` 固定成员 → 已写入 COMPAT-001 v0.2 §3.8。

## 5. 许可与合规

- 项目许可：**GPL-3.0-or-later**（见 [LICENSE](LICENSE)）。
- 第三方组件与参考项目：见 [NOTICE](NOTICE)。
- 本项目不提供、不内置任何书源或书籍内容；用户导入的书源与访问的内容由用户自行负责。