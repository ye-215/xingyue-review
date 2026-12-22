# ADR-0001：项目许可采用 GPL-3.0-or-later

| 项目 | 内容 |
|---|---|
| 编号 | XY-ADR-0001 |
| 日期 | 2026-12-22 |
| 状态 | 已接受 |
| 决策者 | 项目负责人 |
| 关联文档 | XY-DESIGN-001 §9；XY-DOC-00 §5 |

## 背景

1. 星阅定位为"兼容 Legado 生态的跨平台原生阅读器"，要完整复用 Legado 的书源格式、规则语义与 JS 宿主 API 约定，并在文档与测试中引用原版 `JsExtensions.kt`、`JsEncodeUtils.kt`、规则实体等源码作为行为基准。Legado 原版（gedoor/legado）以 **GPL-3.0** 发布。
2. 核心 UI 框架 Slint 以 "GPLv3 / Royalty-free / Commercial" 三选一授权；选择 GPL 路径可无成本使用全部功能。
3. 同类竞品中，Koodo、ModuReader（GPL-3.0-or-later）、KOReader（AGPL）均为强 copyleft；Readest 为 AGPL；Anx Reader 为 MIT。生态内采用 GPL 与 Legado 生态无许可冲突。
4. 用户已在 2026-12-22 对 PLAN-003 §6 待确认事项明确选定 **GPL-3.0-or-later**。

## 备选方案

| 方案 | 说明 | 结论 |
|---|---|---|
| A. GPL-3.0-or-later | 与 Legado、Slint GPL 路径一致；衍生作品须以同许可开源 | **采用** |
| B. MIT / Apache-2.0 | 更宽松，但无法兼容引用 Legado 源码的行为基准；Slint 商业/Royalty-free 例外评估成本高；且不能保证下游回馈 | 不采用 |
| C. AGPL-3.0 | 覆盖网络服务场景，但与 Slint/生态常见组合（GPLv3）边界更复杂，对桌面/移动分发无额外必要 | 不采用 |
| D. 双许可（GPL + 商业） | 需版权归集（CLA）与商务/法务投入，个人/社区项目成本不匹配 | 暂不采用（未来若引入商业授权须重新评估） |

## 决策

- 星阅项目（代码、随附文档、构建脚本）统一采用 **GPL-3.0-or-later**（GNU General Public License v3.0 或任何更高版本）。
- 仓库根目录放置 `LICENSE`（GPL-3.0 全文）与 `NOTICE`（第三方组件、参考资料出处）；各 crate 的 `Cargo.toml` 写 `license = "GPL-3.0-or-later"`。
- 第三方依赖通过 `cargo-deny`（或等价工具）核查许可白名单，禁止引入 AGPL 依赖；对 `legado-rust-engine` / `legado-js`（AGPL）**只阅读思路，不复制代码、不作依赖**。
- 文档中引用 Legado 源码的接口签名与行为描述属于兼容性说明，不整段拷贝原版实现代码；如需直接复用任何代码片段，须在该文件注明来源与 GPL 归属。

## 理由

- Legado 生态的事实标准是 GPL；采用相同方向可最大限度避免"兼容层来自 GPL 源码、成品却想闭源"的许可风险。
- Slint 的 GPLv3 路径与 GPL-3.0-or-later 自然兼容，无需评估 Royalty-free 条款。
- "or-later" 让下游可跟随 GPLv4 等未来版本，是开源项目的常见稳健选择。

## 后果

- 正面：许可路径清晰；用户与贡献者预期一致；可以使用 Slint GPL 全部能力；与 Legado 生态的参考关系透明。
- 负面：衍生作品必须开源；不能做闭源商业发行；若未来需要闭源分发须回溯替换任何与 GPL 强耦合的部分。
- 后续行动：
  1. 阶段 0 步骤 0.2（仓库初始化）时加入 `LICENSE`、`NOTICE`、`Cargo.toml` 许可字段；
  2. `docs/runbook`（XY-RUNBOOK-001）登记发版前 `cargo-deny` 检查；
  3. 每次新增第三方依赖在 PR 描述中写明许可。

## 修订记录

| 日期 | 说明 |
|---|---|
| 2026-12-22 | 初版：用户确认后记录为已接受 |