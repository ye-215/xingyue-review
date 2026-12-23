# 星阅 XingYue

兼容 Legado 生态的跨平台原生阅读器：**Rust 核心 + Slint UI + 自研中文排版 + Material 3**，Android 优先，Windows 桌面壳延期。项目不内置任何书源或书籍内容。

> **当前状态（2026-12-23）**：Phase 1a 完成，G2a 带条件通过；**Phase 1b 进行中**。Alpha.3（`0.1.0-alpha.3`，20.82 MiB）已交付，等待 K40 按清单确认。根 workspace **131 测试通过**（11 个 crate），`apps/android` 主机 **14 测试通过**。现有 UI 仍是 v0.7 暖纸五页签壳；MD3 全界面重设计 `XY-DESIGN-003 v0.4`（5 主 + 19 二级 + 4 三级 = 28 全屏界面 + 13 类浮层）与可交互原型 v0.4 已交付，**待确认 6 项默认后**进入 T23–T38 落地（在线书源闭环 → MD3 核心界面 → 发现/书源管理 → 订阅/统计/我的 → 1.0 RC）。

## 1. 当前进展

- **已有能力**：本地 TXT 示例书阅读、翻页/切章/进度恢复；Legado 书源 JSON 导入、启停/删除/导出、多源搜索（仅结果列表）；设置页可切阅读主题与「显示首页」。
- **尚未完成（按 `XY-PLAN-005` 排期）**：在线搜索→详情→目录→正文→加入书架/阅读（T25）；MD3 新壳与「我的」（T26）；书架/发现/搜索详情/阅读页重做（T27–T30）；书源管理 v2（T31）；RSS/Atom 订阅（T32–T33）；阅读统计（T34）；本地备份与规则页（T35）；引擎 200 源回归与 1.0 RC（T36–T38）。
- **当前待办（B0）**：K40 验收 `dist/星阅Alpha-v0.1.0-alpha.3-arm64.apk`；确认 `XY-DESIGN-003 v0.4 §9` 的 6 项推荐默认。

## 2. 文档入口

**唯一入口**：[`00-项目文档总索引.md`](00-项目文档总索引.md)（v2.0，状态快照 + 文档地图 + 维护规则）。

| 文档 | 用途 |
|---|---|
| [`XY-PLAN-005 v1.2`](docs/plan/XY-PLAN-005_Phase1b与1.0总计划_v1.2.md) | **唯一执行计划**：现状、1.0 范围、T23–T38、B0–B5 里程碑、DoD 与流程清理 |
| [`XY-OVERVIEW-001 v1.6`](docs/guide/XY-OVERVIEW-001_项目总览_架构流程与文档地图_v1.6.md) | 项目总览：定位、已确认决策、真实状态、架构、流程、文档地图 |
| [`XY-DESIGN-003 v0.4`](docs/design/XY-DESIGN-003_MD3重设计_全界面规范_v0.4.md) · [原型 v0.4](docs/design/ui-prototype-md3-v1.html) | MD3 重设计：5 主页面 + 19 二级页 + 4 三级页 + 13 类浮层；书架无续读卡/FAB/管理入口、分组下划线 Tabs；「我的」按 MD3 重做；每个界面/菜单/选项的布局、样式、功能与交互 |
| [`XY-DESIGN-002 v0.2`](docs/design/XY-DESIGN-002_UI视觉与交互规范_v0.2.md) · [原型 v0.7](docs/design/ui-prototype-phase1b.html) | 当前 Alpha.3 实现基线（v0.7 暖纸五页签）；MD3 生效后归档 |
| [`XY-DESIGN-001 v2.2`](docs/design/星阅跨平台阅读器-项目设计文档-v2.2.md) | 总体设计（定位、兼容契约、架构、子系统、路线图） |
| [`XY-SPEC-001 v0.6`](docs/spec/XY-SPEC-001_数据模型与互通协议规范_v0.6.md) / [`002 v0.2`](docs/spec/XY-SPEC-002_排版引擎规格书_v0.2.md) / [`003 v1.2`](docs/spec/XY-SPEC-003_内部接口契约_v1.2.md) | 数据模型 / 排版引擎 / 内部接口契约 |
| [`XY-COMPAT-001 v0.4`](docs/compat/XY-COMPAT-001_Legado兼容性契约_v0.4.md) | Legado 兼容性契约（JS API 矩阵与 C2 范围） |
| [`XY-AUDIT-001 v1.1`](docs/test/XY-AUDIT-001_项目全面复核报告_v1.1.md) · [`XY-TEST-001 v0.3`](docs/test/XY-TEST-001_测试计划与兼容性周报模板_v0.3.md) · [`XY-TEST-002 v1.0`](docs/test/XY-TEST-002_T21_50源冒烟与G2a评审报告_v1.0.md) | 本轮复核与问题清单 / 测试分层与门禁 / T21 50 源报告 |
| [`XY-RUNBOOK-001 v0.2`](docs/runbook/XY-RUNBOOK-001_构建发布与故障处置手册_v0.2.md) | 构建、签名、体积校验、安装交付与故障处置 |
| [`docs/archive/`](docs/archive/README.md) | 被替代历史文档（只读）：PLAN-001–004 与 PLAN-005 v1.0/v1.1、DESIGN-003 v0.1–v0.3、OVERVIEW v1.3–v1.5、COMPAT v0.2/v0.3、旧原型、旧索引、旧 RUNBOOK/TEST |

## 3. 快速开始（开发/构建）

```bash
# 根 workspace 测试（11 crate）
export PATH="$HOME/.cargo/bin:$PATH"
cargo test --workspace

# Android 壳主机测试
cd apps/android && cargo test --lib

# 构建 Android Alpha APK（输出 dist/ 并校验签名/体积）
cd /home/user/Doubao/chats/38461405970773506
bash apps/android/scripts/build-alpha.sh
```

- 构建环境（JDK 17、SDK、NDK r30、debug keystore）与手动等价命令见 [`XY-RUNBOOK-001 v0.2`](docs/runbook/XY-RUNBOOK-001_构建发布与故障处置手册_v0.2.md)。
- 当前版本号来源：`apps/android/Cargo.toml`；产物：`dist/星阅Alpha-v<版本>-arm64.apk` + `.sha256` + `.info.txt`；上限 25 MiB。
- 每个里程碑只构建 1 个 APK + 1 份 K40 清单；历史 APK 保留在 `dist/` 供回滚。

## 4. 仓库结构

```
├── 00-项目文档总索引.md        # 唯一入口（v2.0）
├── apps/android/               # Android 壳（独立 workspace；ui/tokens.slint、ui/app.slint、src/*）
├── crates/                     # 11 个核心 crate（domain/storage/net/rule/js/source/local/text/render/reader/cli）
├── docs/
│   ├── plan/                   # PLAN-005 唯一执行计划 + Phase 0 spike 报告
│   ├── guide/ design/ spec/ compat/ adr/ test/ runbook/
│   └── archive/                # 被替代文档（只读）
├── dist/                       # Alpha APK（T19、alpha.1–alpha.3）+ sha256/info
├── assets/                     # 图标、设计看板、字体与规则样例
├── spikes/                     # Phase 0 原型与探针（保留作依据）
├── tools/                      # Go 兼容扫描/corpus + T21 冒烟驱动
└── corpus/                     # 本地语料与快照（gitignored）
```

## 5. 许可与合规

- 项目许可：**GPL-3.0-or-later**（见 [`LICENSE`](LICENSE)）。
- 第三方组件与参考项目：见 [`NOTICE`](NOTICE)。
- 不内置书源/书籍内容；用户导入的书源与访问内容由用户自行负责。
