# XY-IMPL-104：文档体系与门禁约束治理实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-104 |
| 日期 | 2027-01-01 |
| 状态 | 已实施（本地检查通过；托管 CI 待推送后实跑） |
| 关联 | `XY-ADR-0022`、`XY-DOC-000`、`XY-ENG-001/002 v2.0`、`XY-ARCH-007 v2.1`、`XY-ARCH-008 v1.1` |
| 提交 | 本批文档治理提交（分支历史） |

## 1. 范围

按用户确认的“分层文档体系 + 约束分级 + 门禁降级行数规则”方案，完成 P0/P1：

- 建立文档层级、规则编号、临时冻结与更新职责；
- 重写四份核心现行规范并归档旧版；
- 改造 `engine_gate`/`ui_gate`、新增 `doc_gate` 并接入 CI；
- 压缩总索引为短索引，旧 475 行历史台账移入归档；
- 不包含：`ReaderRoute`/`ReaderPage` 等 Slint 结构拆分、`clippy` 接入 CI、历史 `XY-IMPL-*`/旧计划批量回写。

## 2. 改动

### 2.1 新增治理文档

- `docs/engineering/XY-DOC-000_文档体系与维护规范_v1.0.md`：L0–L5 层级、权威顺序、规则编号 `H/W/T/M/G`、临时冻结五字段、更新职责矩阵、模板和文档门禁规则；
- `docs/adr/XY-ADR-0022_文档体系与约束分级治理_v1.0.md`：记录问题现状、备选方案、采用方案 C、后果与未决项；
- `docs/adr/XY-ADR-0000_ADR模板与决策索引_v2.0.md`：登记 `XY-ADR-0022`；
- `docs/archive/00-项目文档总索引_历史台账_v6.49.md`：完整保留旧索引历史流水；
- `00-项目文档总索引.md`：重写为 61 行短索引（当前状态、核心现行规范、计划与最近记录、归档入口、维护规则）。
- `docs/guide/XY-OVERVIEW-001_项目总览_架构流程与文档地图_v2.0.md`：重写为简洁项目总览/文档地图，替代已归档的 v1.7；旧 v1.7 移入 `docs/archive/guide/` 并登记。
- 在 `XY-SPEC-003 v2.3`、`XY-DESIGN-005/006`、`XY-ARCH-010/011/013`、`XY-SPEC-002/005/007` 标题下加现行约束说明，明确历史补充中的旧行数阈值与阶段冻结不再具现行效力。

### 2.2 现行规范重写与归档

| 旧版（归档） | 新版 | 主要变化 |
|---|---|---|
| `XY-ARCH-007 v2.0` | `XY-ARCH-007 v2.1` | 唯一依赖矩阵；11 crate + 2 壳 + browser-assist sidecar；新文件 400 行硬门禁改为 `SIZE-RS-001/002` 告警；删除逐文件棘轮 |
| `XY-ARCH-008 v1.0` | `XY-ARCH-008 v1.1` | 保留当前 18 Route、Overlay 枚举、断点、Slint/Binder 边界；删除旧阶段无限期冻结与 `app.slint ≤760` 硬上限；改为 `SIZE-UI-001`/`SIZE-SHELL-001` 告警 |
| `XY-ENG-001 v1.1` | `XY-ENG-001 v2.0` | 移除 Kotlin/Java/Gradle 内容；统一 Rust/Slint/SQL 命名、错误、测试规范；`clippy` 保持报告项，不写成 CI 必过 |
| `XY-ENG-002 v1.1` | `XY-ENG-002 v2.0` | 规则目录与门禁/CI 映射；记录 `engine_gate v2.0`、`ui_gate v2.0`、`doc_gate v1.0`；旧矩阵/旧基线/旧测试数不再写进正文 |

归档文件与替代关系已登记到 `docs/archive/README.md`。

### 2.3 门禁脚本与 CI

- `tools/engine_gate.py` 升至 v2.0：
  - 删除 `MIGRATED_OVER_400`（31 条）与新文件 400 行硬上限；
  - 生产 Rust `>600` 行 warning、`>800` 行 review；测试/示例 `>800` 行 warning；
  - JSON 增加 `size_policy`、`size_warnings`、`top_large_files`；`errors_count` 仍只统计硬错误；
  - 保留 members/依赖矩阵/平台 `cfg`/旧 `xy-*`/禁用万能文件/壳层边界硬检查。
- `tools/ui_gate.py` 升至 v2.0：
  - 删除 `app.slint` 760 行硬错误；`app.slint >800` warning；
  - 全部 `ui/**/*.slint` 输出 `>800` warning、`>1200` review；
  - 保留旧依赖/旧 crate 引用/`let _ =`/`dead_code`/硬编码 token 硬检查；支持 `--json`。
- 新增 `tools/doc_gate.py v1.0`：核心现行规范存在性、相对链接、规则编号唯一性、旧口径标记告警；支持 `--json`。
- `.github/workflows/ci.yml`：
  - `push`/`pull_request` 路径增加 `docs/**` 与 `00-项目文档总索引.md`；
  - 增加“文档门禁（v1.0）”步骤；
  - 架构门禁步骤名称更新为 v2.0；顶部注释移除“尚无托管 CI”过期说明。

## 3. 验证

本地命令与结果（2027-01-01）：

| 命令 | 结果 |
|---|---|
| `python3 tools/engine_gate.py --json` | `engine_gate v2.0`：`errors_count=0`、`warnings_count=11`（`SIZE-RS-001`：5 warning + 6 review；无硬错误） |
| `python3 tools/ui_gate.py --json` | `ui_gate v2.0`：`app.slint=760` 行、`errors_count=0`、`warnings_count=2`（`BookshelfPage.slint` 881 warning、`ReaderPage.slint` 1604 review） |
| `python3 tools/doc_gate.py --json` | `doc_gate v1.0`：active_docs=8、docs=9、links=41、rules=17，`errors=0`、`warnings=0` |
| `python3 -m py_compile tools/engine_gate.py tools/ui_gate.py tools/doc_gate.py` | 通过 |
| `git diff --check` | 通过（见最终提交前复核） |

门禁 JSON 证据：

- `docs/test/evidence/doc-governance-20270101/engine_gate.json`
- `docs/test/evidence/doc-governance-20270101/ui_gate.json`
- `docs/test/evidence/doc-governance-20270101/doc_gate.json`

## 4. 未验项与偏差

- **未运行** Rust `cargo fmt/test/build`、Linux GUI 或 Windows 真机测试：本批只改文档、Python 门禁与 CI 配置，未触碰 Rust/Slint 源码；托管 CI 需推送后实跑确认；
- **保持现有文件名版本号规则**：未把现行规范改为无版本后缀的稳定文件名，避免同时改动 100+ 历史文档链接；后续如需稳定文件名迁移单独立项；
- **`ReaderRoute`/`ReaderPage` 拆分未做**：`app.slint` 760 行与 `ReaderPage.slint` 1604 行仍只进入规模告警/评审，按 `XY-ADR-0022` 后续单独安排；
- **历史文档不回写**：旧 `XY-IMPL-*`、旧 `XY-PLAN-*` 中的旧目录名/旧阈值保留；仅现行规范、索引与本轮归档说明更新；
- **`clippy` 未纳入 CI**：与 `XY-ENG-001 v2.0` 一致，当前仅为报告项/待决策项，不宣称已由 CI 强制。

## 5. 回退方式

本批改动均为文档与工具链配置；如需回退，按本批提交反向恢复旧索引/旧规范与 `tools/{engine_gate,ui_gate}.py`、删除 `tools/doc_gate.py`，并恢复 `.github/workflows/ci.yml` 旧路径与步骤即可；不涉及数据迁移或 schema。
