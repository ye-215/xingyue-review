# ADR-0011：多平台 UI 架构——共享无头核心、薄 Binder 与独立 Shell

| 项目 | 内容 |
|---|---|
| 编号 | XY-ADR-0011 |
| 日期 | 2026-12-24 |
| 状态 | 已接受 |
| 决策者 | 项目负责人 |
| 关联文档 | `XY-ARCH-005 v1.2`、`XY-ARCH-007 v1.2`、`XY-ARCH-008 v1.0`、`XY-ARCH-009 v1.0`、`XY-DESIGN-003 v0.4`、`XY-DESIGN-005 v1.0`、`XY-SPEC-003 v1.4` |

## 背景

新基线已形成共享 Rust 核心（`xy-reader-core/data/platform/feature/host`）与当前 Slint 壳（`apps/reader-slice`）。后续会出现 Windows 桌面壳及新的 Android 壳，需要回答：

- UI 代码是否跨平台共享；
- 业务状态、路由、布局、主题分别归谁；
- 各平台如何接入共享核心而不复制业务规则；
- 页面未实现时如何避免死入口与状态堆叠。

旧 `apps/android` 的页面与状态实现不作为新基线约束；用户已明确要求“不要理会旧的，一切以新基线为准”。

## 备选方案

| 方案 | 说明 | 优点 | 缺点 |
|---|---|---|---|
| A. 共享一套 Slint 页面，全平台复用 | 各端使用同一套 `.slint` 页面和布局 | 页面只写一次 | 桌面/移动交互差异大，响应式分支会污染页面；平台原生能力难接；Slint 移动端体验受框架限制 |
| B. 各平台完整复制核心与页面 | Android/Windows 各自实现业务和 UI | 平台最自由 | 业务规则、状态、数据访问多份漂移；Legado 兼容与数据一致性无法保证 |
| C. 共享无头核心 + 平台薄 Binder + 每端独立 Shell | 业务状态/用例共享；每端用独立 UI 壳与表现适配；通过 UI 无关快照/命令/语义路由连接 | 业务一致、UI 原生、可逐端演进；符合新基线现状 | 每端需实现 Shell/Binder；需维护 UI 无关契约与能力矩阵；平台差异要显式声明 |

## 决策

采用 **方案 C**：

> **共享无头应用核心 + 平台薄表现适配层（Binder）+ 每端独立声明式 UI 壳；状态单向流动；页面、路由栈、布局、主题与瞬时 UI 状态归平台；业务状态与业务契约归共享层。**

关键边界：

1. **共享核心不依赖 UI**：`xy-reader-core|data|platform|feature|host` 不依赖 Slint、窗口系统、控件、颜色、布局尺寸或平台 UI 类型；
2. **每端独立 UI 壳**：`apps/reader-slice` 是当前 Slint 壳；未来 `apps/<platform>` 共享 `xy-reader-host`，不共享页面代码与控件实现；
3. **业务状态归共享 Feature**：`XxxState`/命令/查询/结构化错误由 Feature/Host 提供；页面不复制业务状态机，不直接访问裸 store、SQLite、HTTP、文件；
4. **平台表现状态归 Shell/Binder**：`Route`/`RouteStack`/`Overlay`、`LayoutClass`、Theme/Design Tokens、`PageUiState`、焦点/滚动/动画/剪贴板/Dialog 等只在平台侧；
5. **显式路由**：平台 App Shell 维护路由与返回栈；禁止用大量页面布尔值堆叠整棵页面树；跨 Feature 语义跳转可用规划中的 `RouteDescriptor`（见 `XY-SPEC-003 v1.4 §2.13`），由 Shell 解析为平台路由；
6. **单向数据流**：状态向下、事件向上；耗时任务不阻塞 UI 线程；一次性 Effect 由平台 Shell 执行，共享层不返回“弹 Toast/开 Snackbar”等 UI 指令；
7. **自适应布局归平台**：按窗口宽度类别切换底栏/Rail/展开侧栏与单栏/双栏/三栏；页面语义、活动状态跨断点保留；
8. **轻量档允许**：设置、关于、简单导入等页面不强制完整 State/Intent/Effect 模板，但仍不得直访存储/网络；
9. **规划与现状分开**：`XY-DESIGN-003 v0.4` 是目标页面地图；未落地切片不得暴露死入口；
10. **能力缺失显式降级**：平台能力差异按 `XY-ARCH-009` 声明，不在 Feature 内写平台判断。

配套文档：

- 架构规则：`XY-ARCH-008 v1.0`；
- 目录落位：`XY-ARCH-007 v1.2 §2.6`；
- W1 桌面自适应：`XY-DESIGN-005 v1.0`；
- UI 无关契约：`XY-SPEC-003 v1.4 §2.13`；
- 平台能力：`XY-ARCH-009 v1.0`；
- 实施顺序：`XY-ARCH-008 §11`（R-2），按切片渐进迁移，不做一次性大重写。

## 理由

- Legado 类阅读器业务复杂、兼容要求高，业务规则必须在各平台一致，因此不能选 B；
- 桌面与移动在窗口、键鼠、手势、文件、媒体、生命周期上差异大，共享同一套页面会不断堆平台分支，因此不选 A；
- 新基线已经验证 `xy-reader-*` 共享核心与 Slint 独立壳的可行性；Slint 桌面壳可先落地 W1，其他平台壳在立项时按统一目录和契约建设；
- 把路由、布局、主题留在平台侧，避免 `XY-ARCH-003/004` 禁止的 UI 类型进入 Core/Feature。

## 后果

- **正面**：业务与数据一致；平台 UI 可独立演进；页面可逐切片替换；状态归属清晰；W1/Android 新壳可以复用 Host 与 Feature。
- **负面 / 成本**：每个平台壳都要实现 Binder/Shell；需维护 `XY-SPEC-003 §2.13` 等 UI 无关契约；`apps/reader-slice` 当前 `main.rs`/`app.slint` 仍是 R-2 前的大文件，迁移需要按切片与 R-2 逐步拆分，不能一次重写。
- **后续行动**：
  - 按 `XY-ARCH-008 §11` 完成 `navigation.rs`、`layout.rs`、`shell/`、`theme.slint` 与 RouteHost；
  - 新平台立项时先补平台能力矩阵与 UI 壳设计，不在 Feature 内加平台判断；
  - 新增共享 UI 契约先更新 `XY-SPEC-003` 与 `XY-ARCH-007`，再写代码。

## 修订记录

| 日期 | 说明 |
|---|---|
| 2026-12-24 | 初版：记录 `XY-ARCH-008` 多平台 UI 架构决策及配套文档关系 |