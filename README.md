# 星阅 XingYue

自用跨平台阅读器。Rust workspace + Slint 桌面壳 + SQLite，支持 Legado 书源、本地 TXT、订阅、阅读设置、缓存/备份/诊断等功能。

> 详细状态、历史快照与完整文档台账统一维护在 [`00-项目文档总索引.md`](00-项目文档总索引.md)，本文件只保留入口与常用信息。

## 文档入口

- **总索引**：[`00-项目文档总索引.md`](00-项目文档总索引.md)
- **项目总览**：[`XY-OVERVIEW-001`](docs/guide/XY-OVERVIEW-001_项目总览_架构流程与文档地图_v1.7.md)
- **架构与目录**：[`XY-ARCH-007`](docs/design/XY-ARCH-007_目录组织与模块划分规范_v2.0.md)、[`XY-ARCH-008`](docs/design/XY-ARCH-008_多平台UI架构规范_v1.0.md)、[`XY-ARCH-009`](docs/design/XY-ARCH-009_平台能力矩阵与适配边界_v1.0.md)
- **UI 与原型**：[`XY-DESIGN-005`](docs/design/XY-DESIGN-005_桌面自适应界面设计_v1.0.md)、[`XY-DESIGN-006`](docs/design/XY-DESIGN-006_纸墨阅读界面设计规范_v1.0.md)、[整合原型](docs/design/ui-prototype-paper-ink-integrated-v1.html)、[Android 原型](docs/design/ui-prototype-paper-ink-android-v1.html)
- **接口与验收**：[`XY-SPEC-003`](docs/spec/XY-SPEC-003_内部接口契约_v1.5.md)、[`XY-SPEC-004`](docs/spec/XY-SPEC-004_功能验收清单_v0.1.md)
- **决策记录**：[`XY-ADR-0000 v1.9`](docs/adr/XY-ADR-0000_ADR模板与决策索引_v1.9.md)
- **当前规划**：[`XY-PLAN-025` 缓存体系与阅读内存优化](docs/plan/XY-PLAN-025_缓存体系与阅读内存优化实施方案_v1.1.md)
- **近期审计**：[`XY-AUDIT-003`](docs/engineering/XY-AUDIT-003_UI改造后端闭环与垂直切片复核最终报告_v1.0.md)
- **归档**：[`docs/archive/README.md`](docs/archive/README.md)

规范与事实冲突时，以对应 `XY-*` 现行文档为准；历史快照只用于追溯。

## 快速开始

```bash
export PATH="$HOME/.cargo/bin:$PATH"

# 根 workspace：核心与集成测试
cargo test --workspace

# 桌面壳（独立 workspace）
cd apps/reader-desktop
cargo build
cargo run

# 只读诊断工具（根 workspace 成员）
cargo build -p xy-doctor
cargo run -p xy-doctor -- --data-dir /tmp/xingyue-doctor-data diagnostics
```

- 桌面壳包名/二进制名：`xingyue-reader-desktop`；本地开发可用 `XINGYUE_DESKTOP_DATA_DIR` 指定数据目录，默认数据文件为 `reader-desktop.db`。
- `xy-doctor` 子命令：`env | schema | migrations | cache | sources | diagnostics`，默认只读，不创建/迁移业务库。
- 桌面构建需要 Rust 工具链与 Slint 构建依赖；发布流程见 [`XY-RUNBOOK-001`](docs/runbook/XY-RUNBOOK-001_构建发布与故障处置手册_v0.2.md)。

## 仓库结构

```
├── 00-项目文档总索引.md       # 文档唯一完整台账
├── apps/
│   ├── reader-desktop/        # 桌面壳（独立 workspace）
│   ├── xy-doctor/             # 只读诊断 CLI
│   ├── browser-assist/        # 可选 Windows WebView2 挑战 sidecar（独立 workspace）
│   └── android/               # 旧 Android 分支（历史保留）
├── crates/                    # 11 个 xy-reader-* 核心 crate
├── docs/                      # plan/guide/design/spec/engineering/adr/test/runbook/archive
├── assets/                    # 图标、字体与样例资源
├── tools/                     # 门禁、兼容扫描与 corpus 工具
└── corpus/                    # 本地语料快照（gitignored）
```

## 约定

- 改动前先看总索引中对应规范、计划与 ADR；文档变更同步索引并保留历史版本，不伪造归档内容。
- 真实书源清单只留本地，不提交仓库。
- 项目许可：GPL-3.0-or-later，见 [`LICENSE`](LICENSE)；第三方说明见 [`NOTICE`](NOTICE)。
- 不内置书源或书籍内容，用户导入的书源与访问内容由使用者自行负责。