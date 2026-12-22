# 星阅 XingYue

兼容 Legado 生态的跨平台原生阅读器：**Rust 核心 + Slint UI + 自研中文排版 + Material 3**，Windows / Android 双端优先。

> 当前状态：**Phase 0 技术验证进行中**。阶段 0 文档基线、ADR 与仓库骨架已就位；**S0 已完成并通过验收**（Go 语料/静态扫描工具链 `tools/`、4458 条真实书源统计、200 条快照 `20261222-200`、S0 简报、COMPAT-001 v0.2）。下一步：S1（Slint Android 真机原型）与 S2（JS 宿主 20 源）准备。仓库尚无业务代码（G1 前不写 Phase 1 业务代码）。

## 1. 定位（摘要）

- **书源生态**：兼容 Legado 3.x 书源 JSON 与规则表达式，兼容性按 C0–C4 分级契约验收，不承诺"100% 兼容"。
- **原生阅读**：主阅读链路零 WebView；自研中文排版（避头尾、标点挤压、两端对齐），Android 与 Windows 行为一致。
- **数据迁移**：支持 Legado 备份 ZIP 导入导出、WebDAV 进度互通与 `legado://` 深链（按路线图分阶段交付）。
- **本地书**：TXT（编码/分章/大文件）与 EPUB（可重排）完整可读。

完整设计见 [设计文档 v2.1](docs/design/星阅跨平台阅读器-项目设计文档-v2.1.md)。

## 2. 文档入口

**唯一入口：[00-项目文档总索引](00-项目文档总索引.md)（XY-DOC-00，v1.7）** —— 查文档、看状态、追溯变更都从这里开始。

| 编号 | 文档 | 说明 |
|---|---|---|
| XY-DESIGN-001 | [设计文档 v2.1](docs/design/星阅跨平台阅读器-项目设计文档-v2.1.md) | 10 章 + 3 附录：竞品、兼容契约、架构、子系统、MD3、工程、性能/安全/许可、路线图、风险 |
| XY-PLAN-003 | [项目流程与文档地图 v1.1](docs/plan/XY-PLAN-003_项目流程与文档地图_v1.1.md) | 阶段 0–4 每步做什么、需要哪些文档、门禁与自检 |
| XY-PLAN-001 | [Phase 0 技术验证计划 v1.1](docs/plan/XY-PLAN-001_Phase0技术验证计划_v1.1.md) | S0–S5 量化通过标准、15 日日程、G1 评审与退路；v1.1 按 S0 修订 S2（配额 ≥5/≥5、TOP20 锁定、上下文扩展、选源排除） |
| XY-PLAN-002 | [Go 兼容性工具链规划 v1.1](docs/plan/XY-PLAN-002_Go兼容性工具链规划_v1.1.md) | T1–T5 工具职责与约定；v1.1 回填 S0 结果（T1/T2 最小版完成，仅标准库） |
| XY-COMPAT-001 | [Legado 兼容性契约 v0.2](docs/compat/XY-COMPAT-001_Legado兼容性契约_v0.2.md) | JS 宿主 API 矩阵（全清单 92 项：A 67 / B 18 / C 7，`docs/compat/api-list.json`）、**S0 回填的分层与 TOP20 频次**、**§3.8 上下文绑定语义**（`java` = AnalyzeRule/AnalyzeUrl 实例）、规则用例骨架、20 源登记模板 |
| XY-SPIKE-S0 | [S0 简报：语料流水线与静态兼容扫描](docs/plan/spike-reports/S0.md) | 4458 条语料统计、200 条快照、API TOP20、Rhino/WebView/登录/编码发现、验收 PASS、复现命令 |
| XY-S2-PRE | [S2 选源预检报告](docs/plan/spike-reports/S2-precheck.md) | 179 源可达性预检（OK 46 / HOME_ONLY 25 / BLOCKED 61 / DEAD 47）；锁定 20 主选 + 候补；WEBVIEW/JSON 无 OK 候补的风险记录 |
| XY-ADR-0000 | [ADR 模板与决策索引 v1.0](docs/adr/XY-ADR-0000_ADR模板与决策索引_v1.0.md) | 决策记录规则与台账 |
| XY-ADR-0001 | [项目许可 GPL-3.0-or-later](docs/adr/XY-ADR-0001_项目许可_GPL-3.0-or-later_v1.0.md) | 许可决策 |
| XY-ADR-0002 | [核心语言路线](docs/adr/XY-ADR-0002_核心语言路线_全Rust核心与Go工具链_v1.0.md) | 全 Rust 核心；Go 仅用于不进安装包的兼容性工具链 |

## 3. 仓库结构（阶段 0 现状）

```
.
├── 00-项目文档总索引.md          # XY-DOC-00，唯一文档入口（v1.7）
├── LICENSE  NOTICE               # GPL-3.0-or-later 许可与第三方声明
├── docs/
│   ├── design/   plan/   compat/  spec/  adr/  test/  runbook/  guide/
│   ├── plan/spike-reports/S0.md  # S0 简报（S1–S5 后续在此目录新增）
│   └── compat/
│       ├── XY-COMPAT-001_Legado兼容性契约_v0.2.md
│       ├── api-list.json         # API 清单 92 项（compat-scan --dump-api-list）
│       └── corpus/20261222-200/  # 快照 manifest + fetch-stats + scan.md/json + api-freq.json（无书源正文）
├── assets/testdata/rules/        # 规则表达式用例（RULE-xxx，Phase 0 起填充）
├── tools/                        # Go 兼容性工具链（module xingyue-tools，Go 1.23，仅标准库；不进入安装包）
│   ├── cmd/{corpus,compat-scan}/ # T1 语料工具、T2 静态扫描器（S0 已完成）
│   ├── internal/{corpus,scan}/   # 实现与单测
│   └── README.md                 # 命令与口径
└── corpus/                       # 本地语料工作区（gitignored：原始书源、classified、工作快照与报告）
```

> Rust workspace（`crates/xy-*`、`apps/`）与 Slint UI 将在 Phase 1a 按设计文档 §6.1 创建；G1 通过前不写 Phase 1 业务代码。

## 4. 当前下一步（按 XY-DOC-00 §4）

1. **S2 选源预检 ✅（已完成）**：20 主选已锁定（`docs/compat/corpus/20261222-200/s2-candidates.json`）；WEBVIEW 仅 1 OK + 1 HOME_ONLY（无候补）、JSON 3 OK 用尽，为 S2 头号风险。
2. **S2 实现与验证（下一步，按 PLAN-001 v1.1 §2/§3）**：`spikes/s2-js-host/` Rust CLI harness + `rquickjs` + A 档 67 项与 TOP20 20/20 + 上下文扩展；20 源四环节对照原版 Legado 判定；写 S2 简报，COMPAT-001 升 v0.3。
3. **S1（需真机环境）**：Slint Android 真机原型——页图展示、翻页手势、输入法、返回键/预测性返回、生命周期。
4. **后续**：S3 排版纵向切片、S4 本地书解析、S5 基线与 D15 G1 评审。

### S0 关键数字（速览）

- 语料：3 文件 → 原始 7568 → 去重 **4458**；快照 200（seed 20261222，`valid: true`）。
- 分层：STATIC 1761 · JS 1229 · JSON 7 · ENCODING 989 · WEBVIEW 7 · LOGIN 465；预计 C1 2559 / C2 1892 / C3 7。
- API TOP5：`ajax` 401 源 · `put` 230 · `get` 200 · `getString` 162 · `timeFormat` 111；A 档 P0 12/12 出现。
- 重要发现：`java` 是上下文门面（`AnalyzeRule` / `AnalyzeUrl` 实例），`put/getString/getElements/...` 并非 `JsExtensions` 固定成员 → 已写入 COMPAT-001 v0.2 §3.8。
- 耗时：classify 1.43 s + scan 0.06 s（门槛 <60 s）。

## 5. 许可与合规

- 项目许可：**GPL-3.0-or-later**（见 [LICENSE](LICENSE)）。
- 第三方组件与参考项目：见 [NOTICE](NOTICE)。
- 本项目不提供、不内置任何书源或书籍内容；用户导入的书源与访问的内容由用户自行负责。