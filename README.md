# 星阅 XingYue

兼容 Legado 生态的跨平台原生阅读器：**Rust 核心 + Slint UI + 自研中文排版 + Material 3**，Windows / Android 双端优先。

> 当前状态：**阶段 0（准备）收尾**。文档基线、ADR 与仓库骨架已就位；Phase 0 技术验证（S0 工具链与语料、S1 Slint Android 真机原型、S2 JS 宿主 20 源、S3 排版纵向切片、S4 本地书解析、S5 基线与 G1 评审）待启动。仓库尚无业务代码。

## 1. 定位（摘要）

- **书源生态**：兼容 Legado 3.x 书源 JSON 与规则表达式，兼容性按 C0–C4 分级契约验收，不承诺"100% 兼容"。
- **原生阅读**：主阅读链路零 WebView；自研中文排版（避头尾、标点挤压、两端对齐），Android 与 Windows 行为一致。
- **数据迁移**：支持 Legado 备份 ZIP 导入导出、WebDAV 进度互通与 `legado://` 深链（按路线图分阶段交付）。
- **本地书**：TXT（编码/分章/大文件）与 EPUB（可重排）完整可读。

完整设计见 [设计文档 v2.1](docs/design/星阅跨平台阅读器-项目设计文档-v2.1.md)。

## 2. 文档入口

**唯一入口：[00-项目文档总索引](00-项目文档总索引.md)（XY-DOC-00，v1.4）** —— 查文档、看状态、追溯变更都从这里开始。

| 编号 | 文档 | 说明 |
|---|---|---|
| XY-DESIGN-001 | [设计文档 v2.1](docs/design/星阅跨平台阅读器-项目设计文档-v2.1.md) | 10 章 + 3 附录：竞品、兼容契约、架构、子系统、MD3、工程、性能/安全/许可、路线图、风险 |
| XY-PLAN-003 | [项目流程与文档地图 v1.1](docs/plan/XY-PLAN-003_项目流程与文档地图_v1.1.md) | 阶段 0–4 每步做什么、需要哪些文档、门禁与自检 |
| XY-PLAN-001 | [Phase 0 技术验证计划 v1.0](docs/plan/XY-PLAN-001_Phase0技术验证计划_v1.0.md) | S0–S5 量化通过标准、15 日日程、G1 评审与退路 |
| XY-PLAN-002 | [Go 兼容性工具链规划 v1.0](docs/plan/XY-PLAN-002_Go兼容性工具链规划_v1.0.md) | T1–T5 工具：语料、静态扫描、差分回归、批量校验、规则调试 |
| XY-COMPAT-001 | [Legado 兼容性契约 v0.1](docs/compat/XY-COMPAT-001_Legado兼容性契约_v0.1.md) | JS 宿主 API 矩阵（A 档）、规则用例骨架、20 源登记模板 |
| XY-ADR-0000 | [ADR 模板与决策索引 v1.0](docs/adr/XY-ADR-0000_ADR模板与决策索引_v1.0.md) | 决策记录规则与台账 |
| XY-ADR-0001 | [项目许可 GPL-3.0-or-later](docs/adr/XY-ADR-0001_项目许可_GPL-3.0-or-later_v1.0.md) | 许可决策 |
| XY-ADR-0002 | [核心语言路线](docs/adr/XY-ADR-0002_核心语言路线_全Rust核心与Go工具链_v1.0.md) | 全 Rust 核心；Go 仅用于不进安装包的兼容性工具链 |

## 3. 仓库结构（阶段 0 现状）

```
.
├── 00-项目文档总索引.md          # XY-DOC-00，唯一文档入口
├── LICENSE  NOTICE               # GPL-3.0-or-later 许可与第三方声明
├── docs/
│   ├── design/   plan/   compat/  spec/  adr/  test/  runbook/  guide/
│   └── plan/spike-reports/       # S0–S5 验证简报（Phase 0 产出）
├── assets/testdata/rules/        # 规则表达式用例（RULE-xxx，Phase 0 起填充）
└── tools/                        # Go 兼容性工具链（Phase 0 S0 起创建，见 XY-PLAN-002）
```

> Rust workspace（`crates/xy-*`、`apps/`）与 Slint UI 将在 Phase 1a 按设计文档 §6.1 创建；G1 通过前不写 Phase 1 业务代码。

## 4. 当前下一步（按 XY-DOC-00 §4）

1. 启动 Phase 0：S0（`tools/` 下 T1 语料 / T2 静态扫描最小版，D1–D5）与 S1（Slint Android 真机原型）并行。
2. D5：S0 简报与 API 频次表回填 XY-COMPAT-001 v0.2。
3. D7 / D10：S1、S2 关单；D15：S5 汇总与 G1 评审（Go/No-Go 或退路）。

## 5. 许可与合规

- 项目许可：**GPL-3.0-or-later**（见 [LICENSE](LICENSE)）。
- 第三方组件与参考项目：见 [NOTICE](NOTICE)。
- 本项目不提供、不内置任何书源或书籍内容；用户导入的书源与访问的内容由用户自行负责。