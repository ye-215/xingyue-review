# XY-OVERVIEW-001：星阅项目总览、架构流程与文档地图 v2.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-OVERVIEW-001 |
| 版本 | v2.0 |
| 日期 | 2027-01-01 |
| 状态 | 生效（导航文档，非规范） |
| 唯一入口 | `00-项目文档总索引.md` |

## 1. 项目定位

星阅是兼容 Legado 3.x 书源生态的跨平台原生阅读器：**Rust 共享无头核心 + 每端独立 UI 壳 + 自研中文排版**。项目不内置书源或书籍内容，不承诺 100% 兼容 Legado，不支持登录态/验证码绕过、RAR 与非对称签名等受限能力；具体边界以 `XY-COMPAT-001` 与 `XY-ADR-*` 为准。

## 2. 当前架构

- **根 workspace**：11 个 `xy-reader-*` crate（`model/rule/js/net/text/local/render/store/source/platform/app`）+ `apps/xy-doctor` + 3 个 `spikes/*`；
- **桌面壳**：`apps/reader-desktop` 为独立 Cargo workspace，Slint 1.19.1 + winit + femtovg；`src/` 放 Shell/Binder/Composition，`ui/` 放根壳、主题、页面、组件与路由组件；
- **可选 sidecar**：`apps/browser-assist` 仅在 Windows 提供 WebView2 浏览器辅助，独立 workspace，不属于根 members 或 `engine_gate` 壳层；
- **依赖方向**：`model` 零内部依赖；其余 crate 依赖矩阵见 `XY-ARCH-007 v2.2`，由 `engine_gate` 检查；UI 只读 Binder 投影，业务与路由归属见 `XY-ARCH-008 v1.2`；
- **旧引擎**：旧 `xy-*` crate 已于 M5-5 退场，任何旧目录/旧依赖回潮由 `engine_gate` 阻断。

## 3. 构建与验证

- 普通 CI：`.github/workflows/ci.yml`（并行 `fast-gates`/`root-test`/`desktop-test`/`heavy-smoke` + 缓存/并发取消；根 workspace 测试已含 `xy-doctor`）与纯文档 `.github/workflows/docs-ci.yml`（仅 `doc_gate`）；
- 按需构建：`build-linux-*` 标签驱动 Linux 包；`build-win-*` 或 `v*` 标签驱动 Windows exe 与 browser-assist 组件；
- 当前验证记录以 `00-项目文档总索引.md` 顶部与 `docs/test/evidence/` 为准；未实际运行的平台测试、真机与性能阈值不得写成通过；
- 本地快速检查：
  ```bash
  python3 tools/ui_gate.py
  python3 tools/engine_gate.py
  python3 tools/doc_gate.py
  ```

## 4. 工作流

1. 需求/方案先确定范围与未决项；涉及架构边界或长期约束的，新增 ADR 或更新现行规范；
2. 代码、测试与对应规范同步变更；普通 bugfix/重构只写实现记录，不动现行规范；
3. 运行相关 fmt/test 与三个门禁；规模告警由评审决定是否拆分，不作为失败条件；
4. 记录证据、未验项与偏差，更新总索引的当前摘要与入口；
5. 历史实现记录、已完成计划与旧规范归档只读保存，不改写历史。

## 5. 文档地图

| 需要找什么 | 去哪里 |
|---|---|
| 当前状态、活跃规范入口 | [`00-项目文档总索引.md`](../../00-项目文档总索引.md) |
| 文档层级、规则编号、更新职责 | [`XY-DOC-000`](../engineering/XY-DOC-000_文档体系与维护规范_v1.0.md) |
| 目录、crate、依赖矩阵 | [`XY-ARCH-007 v2.2`](../design/XY-ARCH-007_目录组织与模块划分规范_v2.2.md) |
| UI 路由/浮层、Binder/Slint 边界 | [`XY-ARCH-008 v1.2`](../design/XY-ARCH-008_多平台UI架构规范_v1.2.md) |
| Rust/Slint/SQL 代码与命名 | [`XY-ENG-001 v2.1`](../engineering/XY-ENG-001_代码与命名规范_v2.1.md) |
| 门禁、CI、规则目录 | [`XY-ENG-002 v2.3`](../engineering/XY-ENG-002_架构门禁与CI检查规范_v2.3.md) |
| 接口与 UI 契约 | [`XY-SPEC-003 v2.3`](../spec/XY-SPEC-003_内部接口契约_v2.3.md) |
| 桌面/阅读视觉与参数 | [`XY-DESIGN-005`](../design/XY-DESIGN-005_桌面自适应界面设计_v1.0.md)、[`XY-DESIGN-006`](../design/XY-DESIGN-006_纸墨阅读界面设计规范_v1.0.md) |
| 决策历史 | [`XY-ADR-0000`](../adr/XY-ADR-0000_ADR模板与决策索引_v2.0.md) 与 `docs/adr/` |
| 执行事实/命令结果/截图 | `docs/engineering/XY-IMPL-*`、`docs/test/evidence/**` |
| 历史版本与旧索引台账 | [`docs/archive/README.md`](../archive/README.md) |

文档层级与权威顺序以 `XY-DOC-000` 为准；本总览不复制架构参数或长期规则，具体约束查对应现行规范。

## 6. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.7 | 2026-12-28 | 上一版总览（历史补充大量阶段/测试快照，已归档）。 |
| v2.0 | 2027-01-01 | 按 `XY-DOC-000` 重写为简洁导航：保留项目定位、当前架构、构建验证、工作流与文档地图；历史补充与旧阈值留在归档版。 |
