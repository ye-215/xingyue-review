# XY-ARCH-008：多平台 UI 架构规范 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-ARCH-008 |
| 版本 | v1.0（补充：XY-PLAN-016 Phase 6A 阅读设置子页，2026-12-26；M5-6 壳改名与 `xy-doctor` 同步，2026-12-27；补充：XY-PLAN-025 缓存子页/数据与存储子页无新 Route，2026-12-29；补充：XY-PLAN-026 窗口工作区能力、阅读背景与双页装饰边界，2026-12-29；补充：发现书单/书架按行虚拟化与阅读页页眉页脚视觉减重边界，2027-01-01，并校正文档口径） |
| 日期 | 2026-12-24（2026-12-29 缓存体系 UI 边界补充；2027-01-01 文档口径校正） |
| 状态 | 现行；新基线 UI 架构依据 |
| 适用范围 | 新基线 `apps/reader-desktop` 及后续 `apps/<platform>` UI 壳；不涉及旧 `apps/android`、旧 `xy-*` |
| 上位依据 | `XY-ARCH-004 v1.0`（多平台分档）、`XY-ARCH-005 v1.2`（边界）、`XY-ARCH-007 v1.2`（目录）、`XY-DESIGN-003 v0.4`（MD3 界面）、`XY-DESIGN-004 v1.2`（主路径） |
| 配套文档 | `XY-DESIGN-005 v1.0`（桌面自适应/W1）、`XY-DESIGN-006 v1.0`（纸墨阅读界面设计，阅读页视觉与交互依据）、`XY-SPEC-003 v2.3`（UI 契约）、`XY-SPEC-007 v2.1`（数据）、`XY-PLAN-006 v1.0`（切片/R-2） |

---

## 0. 决策摘要

新基线采用：

> **共享无头应用核心 + 平台薄表现适配层 + 每端独立声明式 UI 壳；状态单向流动，页面、路由、布局和视觉框架归平台，业务状态与业务契约归共享层。**

固定原则：

1. **共享核心**：`xy-reader-model|app|data|platform` 不依赖任何 UI 框架、窗口系统、控件类型或布局尺寸类型（M5-2 起 `xy-reader-app` 合并原 `xy-reader-core` 剩余用例、`xy-reader-feature`、`xy-reader-host` 应用门面/路由；`xy-reader-model` 为模型/端口/错误基础层）；
2. **UI 壳独立**：`apps/reader-desktop` 使用 Slint；未来新平台建 `apps/<platform>`，共享 `xy-reader-app` 与 UI 无关契约，不共享页面实现；
3. **UI 与业务分离**：页面只读 UiState / Slint Model，只发 callback / Intent；业务状态由共享 Feature 持有，UI 不复制业务状态机；
4. **单向数据流**：状态向下、事件向上；页面不直接写数据库、HTTP、文件，不访问 Host 裸 store；
5. **显式路由**：由平台 App Shell 管理 Route、返回栈、浮层栈；禁止用一堆页面布尔值表示整棵页面树；
6. **自适应布局**：按窗口宽度类别切换导航与面板数量，不按设备类型硬编码；阅读页保持沉浸式单栏；
7. **简单页面轻量档**：设置、关于、一次性导入等不强制完整 State/Intent/Effect 模板；
8. **目标与现状分开**：`XY-DESIGN-003 v0.4` 的 28 个全屏页面是目标页面地图，未落地切片不以死入口形式提前暴露。

冲突处理：与 `XY-ARCH-004/005` 冲突时以上位架构为准；目录细节以 `XY-ARCH-007 v1.2` 为准；接口契约以 `XY-SPEC-003 v1.4` 为准。

---

## 1. 分层与依赖方向

```text
┌──────────────────────────────────────────────────────────────┐
│ 平台 UI 壳：apps/reader-desktop（当前） / apps/<platform>       │
│                                                              │
│  View 层：*.slint 页面与组件、主题、外框                      │
│       ▲  UiState / Model             │ callback / Intent      │
│       │                              ▼                       │
│  平台表现适配层                                                │
│  App Shell / RouteHost / Navigation / Layout / Bindings      │
│  只做快照映射、瞬时 UI 状态、路由/浮层/布局、平台交互           │
└───────────────┬──────────────────────────────┬───────────────┘
                │ UI 无关的快照/命令/业务错误     │ 仅组合根注入实现
                ▼                              ▼
┌──────────────────────────────┐  ┌─────────────────────────────┐
│ 共享应用层：xy-reader-app     │  │ 壳层组合根                  │
│ 业务状态机、读模型、用例、     │◄─┤ composition/                │
│ 应用门面/路由器（无 UI 类型）   │  │ 装配实现 crate 并注入端口    │
└──────────────┬───────────────┘  └──────────────┬──────────────┘
               ▼                                 │ 实现端口
      xy-reader-model（模型/端口/错误）◄──────────┤
               ▲                                 │
               └─────────────────────────────────┘
     Data / Platform / 新引擎实现（xy-reader-data/platform/rule/js/net/source；无 UI 类型）
```

允许的依赖方向（M5-2 起）：

```text
ui/*.slint  →  platform bindings/shell（仅回调/属性/模型）
bindings/shell → xy-reader-app
xy-reader-app → xy-reader-model（模型/端口/错误）
xy-reader-data / xy-reader-platform → xy-reader-model 端口
壳层组合根 composition/ → xy-reader-app + data/platform/rule/js/net/source 实现（经 ReaderAppParts 注入，仅组合根可装配）
```

禁止：

- `.slint` / 页面 / View 直接 import 或调用 SQLite、HTTP、文件系统、Repository；
- `xy-reader-model|app|data|platform` 出现 Slint、窗口、控件、`LayoutClass`、Toast 等 UI 类型；
- `xy-reader-app` 默认正常依赖 `xy-reader-data`/`xy-reader-platform`/`xy-reader-rule`/`xy-reader-js`/`xy-reader-net`/`xy-reader-source` 等实现 crate（只能依赖端口）；
- 壳层 `bindings/shell` 等 UI 目录直接引用平台/存储/引擎实现（仅 `composition/` 组合根可装配）；
- Feature 之间直接互引状态或页面；
- `xy-reader-app` 门面暴露裸 store 给 UI；
- 平台 Binder 复制共享应用层（Feature）的业务状态机。

---

## 2. 契约归属：共享什么、平台自己管什么

| 契约/状态 | 归属 | 说明 |
|---|---|---|
| 业务快照 `XxxState` / 读模型 | `xy-reader-app`（原 `xy-reader-feature`） | 如书架、搜索、阅读、订阅、规则、维护状态；只读快照，不含 UI 类型 |
| 业务命令与结构化错误 | `xy-reader-app`（原 `xy-reader-feature` / `xy-reader-host`） | 由页面 Binder 调用；错误码在平台层映射为文案 |
| 可选 `RouteDescriptor` / 语义路由目标 | 共享应用层 `xy-reader-app`（原 Feature/Host 边界） | 只表达“去哪个业务目标”，不包含窗口、栈、控件；接口定义见 `XY-SPEC-003 §2.13` |
| `Route` / 返回栈 / 当前页面 | 平台 App Shell | 平台决定页面容器与返回手势 |
| `Overlay` / 浮层栈 / Snackbar / Dialog | 平台 App Shell / 表现层 | 由平台组件实现；不进入 Core |
| `LayoutClass` / 窗口尺寸类别 | 平台 Shell | 由窗口宽度计算；不得进入共享应用层 |
| `Theme` / Design Tokens | 平台 UI 层 | 共享设计规范，不共享控件实现 |
| `PageUiState` / Slint Model | 平台 Binder / StateHolder | 将业务快照映射为页面模型；可含格式化文案 |
| 瞬时 UI 状态 | 页面组件 / 平台 StateHolder | 菜单展开、输入焦点、滚动位置、动画进度、选中项等 |

> 业务状态只存在一处；页面不自行推导业务状态。平台表现层可以缓存“显示用投影”，但不得成为业务事实源。

---

## 3. 页面与状态建模

### 3.1 页面单元

每个业务页面是一个独立页面单元，文件与目录名为业务域，不按 VS 编号命名：

```text
page/
  Screen（*.slint 或平台页面组件）
  Binder / StateHolder（Rust / Kotlin / Swift）
  PageUiState（页面显示状态）
  私有 components
```

规则：

- Screen 只渲染 `PageUiState`，只发出用户意图；
- Binder 负责“Feature 快照 → PageUiState / Model”和“用户意图 → Host/Feature 命令”；
- 复杂页面可将 UI 逻辑放入页面级 StateHolder；简单页面允许轻量结构；
- 同一 Feature 的状态命名统一为 `XxxState` 或 `XxxUiState`，按 `XY-ENG-001` 执行；
- 单向数据流：

```text
Screen 事件 → Intent → Binder/StateHolder → Host/Feature 命令
      ↑                                            │
      └──────── PageUiState / Model ← Snapshot ────┘
```

### 3.2 轻量档

满足以下条件可使用轻量结构：单平台、单页面、无跨 Feature 复用、不涉及兼容规则/数据迁移/共享模型。仍须遵守“不直接访问数据、不破坏依赖方向、不把平台类型带进核心”。

---

## 4. 导航与路由

### 4.1 路由责任

- **平台 App Shell** 拥有 Route、返回栈、顶层导航与浮层栈；
- **共享 Feature** 如产生跳转，只返回语义路由描述（`RouteDescriptor`），不直接操作其他 Feature 或平台页面；
- **跨 Feature 流程** 由 App Shell Coordinator 或 Core UseCase 协调；
- 页面组件不得直接 import 其他页面组件。

### 4.2 顶层导航

遵循 `XY-DESIGN-003 v0.4` 的 5 个主页面：

```text
书架 / 发现 / 订阅 / 首页 / 我的
```

- 首页可被设置在底栏隐藏；隐藏后变 4 项，当前在首页时回退书架；
- 阅读页隐藏主导航，保持沉浸式全屏；
- Windows/桌面可使用 Navigation Rail / 侧栏承载同一组顶层目的地，不另起信息架构；
- `TopDestination` 编号固定为 `Shelf=0、Discover=1、Subscriptions=2、Home=3、Settings=4`；VS-16 起代码 1 由临时 `Search` 替换为 `Discover`（标签「发现」/图标「探」），`Route::Discover`、`Route::ExploreBooks`、`Route::Search` 及含发现来源的 `BookDetail` 均归属 `Discover`。

**桌面端「我的」入口形态（2026-12-26 纸墨原型对齐确认）**：桌面端（Rail / 展开侧栏）侧栏只显示 `书架 / 发现 / 订阅 / 首页` 4 个阅读目的地；第 5 个主页面「我的」由顶栏右上角头像打开的**账户菜单**承载（书源管理、规则、字典规则、设置、备份、外观、缓存、诊断、应用信息）。窄屏 / 移动端（Compact 底部导航）仍保留第 5 项「我的」及完整页面。`TopDestination::Settings=4`、`Route::Maintenance` 与相关跨断点状态不变，仅桌面入口形态不同；账户菜单项必须复用既有 Route / 回调，不新增页面或 Route。

### 4.3 页面 ID 与路由映射

路由表必须能映射 `XY-DESIGN-003 v0.4` 的页面 ID：

- 主页面：P1 书架、P2 发现、P3 订阅、P4 首页、P5 我的；
- 二级页：S1–S20（含 S18 标签规则、S19 阅读设置、S20 高级等）；
- 三级页：S21–S24；
- 浮层：M1–M13。

要求：

1. 每个 Route 记录 `页面 ID + 切片状态（已实现/待实现/规划）`；
2. 已落地切片可用；未落地切片不得暴露可点击但无实现的死入口；`P2 发现`/`S2 分类书单` 已由 VS-16 落地（code 13/14），`S10 分组管理` 已由 VS-17 落地（`Route::BookGroups`，code 15，归属 `Shelf`）；
3. 二级/三级返回目标遵循 `XY-DESIGN-003 §2.4`；
4. 若将多个文档页面合并为一个 Route 变体（例如规则页），必须在 `XY-ARCH-008` 附表中登记映射与返回栈语义，避免与文档偏离；
5. 浮层打开时返回键只关闭浮层；阅读页先关工具栏，再按「再按一次返回书架」规则处理。

### 4.4 桌面返回/历史

桌面端支持 `Esc` 关闭当前浮层、`Alt+Left/Right`（或平台约定快捷键）历史后退/前进；实现属于平台 Shell，不写在业务 Feature 中。

---

## 5. Slint 壳实现规范（当前平台）

### 5.1 组件层级

```text
AppWindow（ui/app.slint）
  只做窗口、RouteHost、全局 Theme、全局浮层/Snackbar
    ├── Theme global（ui/theme.slint）
    ├── Shell 区域（TopBar / Navigation / OverlayHost）
    ├── pages/<Page>.slint
    └── components/*.slint
```

- `app.slint` 只做根壳与路由装配，不再追加业务页面；
- 页面和可复用组件分别放 `ui/pages/`、`ui/components/`；
- 设计 token 放 `ui/theme.slint`（在 `XY-ARCH-007 v1.2` 登记后执行）；VS-19 起 `Theme` 为可注入全局：`theme-dark: bool` 与 `font-scale: float`（in-out），浅/深语义色与 `font-*` 字号统一由它提供；除 `theme.slint` 外页面/组件不得硬编码 `#hex` 颜色或 `font-size: Npx` 字面量（`tools/ui_gate.py` 规则 6 阻断）；
- 根到全局的主题传递以 Slint 1.19.1 实测方式实现：`app.slint` 根暴露 `theme-dark`/`font-scale`，用 `changed theme-dark => { Theme.theme-dark = root.theme-dark; }` 与 `changed font-scale => ...` 赋值（直接写全局绑定会 Parse error）；Binder 只投影 `AppearanceFeature` 的 `effective_dark` 与 `font_scale`；
- 阅读页 `ReaderPage` 正文/阅读主题仍仅由 `ReaderSettings` 的 `theme_index/page-font-size` 投影，不绑定 `Theme.theme-dark` / `Theme.font-scale`；应用主题/全局缩放只影响 UI 壳层与字号 token；
- 不提前创建业务无关 `uikit` 大目录；共享组件确有复用后再放 `components/`。

### 5.2 Slint ↔ Rust 边界

- Slint 的属性/模型只从 Rust 向下注入；用户操作通过 callback 向上发出；
- callback 捕获窗口 `Weak` 句柄，禁止强引用循环；
- 长耗时任务（抓取、解析、导入、备份等）不在 UI 线程直接执行，完成后通过事件循环切回 UI 线程更新属性；
- 列表模型与页面模型由 Binder 更新；避免无意义全量重建；
- `.slint` 文件不写业务规则、条件分支业务判断、数据访问或平台服务调用；
- `bindings/<feature>.rs` 只做绑定和投影，不新增业务状态机。

### 5.3 UI 线程与生命周期

- Slint 窗口与组件在事件循环线程创建和更新；
- 窗口关闭 / 切后台沿用 Host 的 `on_app_background` / `finish_session` 语义；
- 页面切换只改变路由状态，不重复创建业务 Feature；
- 退出/恢复由平台 Shell 处理，业务状态从 Host/Feature 读取。

---

## 6. 自适应布局

### 6.1 窗口尺寸类别

按 `XY-DESIGN-005 v1.0` 与 M3 断点，以窗口宽度计算：

| 类别 | 宽度 | 主导航 | 面板 |
|---|---|---|---|
| Compact | `< 600dp` | 底部导航栏 | 1 |
| Medium | `600–839dp` | Navigation Rail（Collapsed） | 1（低密度可 2） |
| Expanded | `840–1199dp` | Navigation Rail / 侧栏 | 推荐 2 |
| Large | `1200–1599dp` | 展开 Rail / 侧栏 | 2 |
| Extra-large | `≥ 1600dp` | 展开 Rail / 侧栏 | 1–3 |

- 断点判定在平台 Shell（`layout.rs` 或对应平台实现），不进入共享 Feature；
- 页面根据 `LayoutClass` 调整布局，不直接写死 420×760；
- 阅读页在任何宽度下保持沉浸式单栏，仅限制正文最大阅读宽度。

### 6.2 页面适配

- 列表-详情类页面（搜索/详情、订阅/文章、书源/详情、规则/编辑）在 Expanded 及以上支持双栏；
- 单页聚焦场景（书架、首页、我的）优先保持单内容区，宽屏增加列数/留白；
- 旋转、缩放窗口、多窗口模式切换时保留当前路由、选中项和阅读位置，不重置业务状态；
- 不因为宽屏而改变 `XY-DESIGN-003` 的信息架构和页面语义。

### 6.3 平台交互差异

- Windows/桌面：鼠标 hover、右键菜单、键盘快捷键、窗口菜单、文件选择器、多窗口、托盘按平台规范实现；
- 移动端：触摸手势、安全区、系统返回、软键盘、系统深浅色按平台规范实现；
- 平台差异放在 `Platform` / App Shell；业务 Feature 不写平台分支。

---

## 7. 阅读器平台岛

- 共享：章节内容、阅读位置/锚点、分页/渲染状态模型、进度保存语义；
- 平台私有：手势、翻页动画、字体排版细节、视图渲染、TTS/系统朗读；
- 接入只通过窄契约（`ReaderHost` / `RenderSessionPort` 或等价接口）；
- 阅读页路由属于平台 Shell，但阅读业务状态归共享 Feature；不要把排版/渲染控件类型带入 Core。

---

## 8. 多平台 UI 壳

- 每个平台新建 `apps/<platform>` 时：
  - 共享 `xy-reader-app` 与 UI 无关契约（M5-2 起替代原 `xy-reader-host`/`xy-reader-feature`）；
  - 页面、导航容器、设计 token 实现、平台服务使用该平台原生/适配技术；
  - 不复制业务规则、不复制数据库/网络访问、不绕过 Feature；
- 平台壳可以共享设计规范（颜色角色、字号、间距、页面清单），但不共享页面代码和控件；
- 平台能力缺失必须在能力矩阵中显式降级，不能在 Feature 中到处写平台判断；
- 当前新基线以 `apps/reader-desktop` 为唯一现行 UI 壳，其他平台壳在立项时按本文建目录。

---

## 9. 命名与目录

遵循 `XY-ENG-001` 与 `XY-ARCH-007 v1.2`：

- 页面目录按业务域命名，不按 VS 编号建生产目录；
- Rust 文件 `snake_case`，类型 `PascalCase`，Slint 组件 `PascalCase`，页面文件与组件文件按 `XY-ARCH-007 §2.6`；
- UI 层目录：

```text
apps/reader-desktop/
  src/
    main.rs
    app_state.rs
    navigation.rs
    layout.rs
    shell/
    bindings/
    composition/   # 组合根（M5-2）：装配 data/platform/新引擎实现并注入 xy-reader-app
    fixtures/
  ui/
    app.slint
    theme.slint
    pages/
    components/
```

- 不在 `pages/` 或 `components/` 中反向引用 `shell/` 或业务 Feature 实现；依赖由 Binder/Shell 注入。

---

## 10. 文档与治理

1. 新增 UI 共享契约（如 `RouteDescriptor`、UI 无关快照结构）必须先更新 `XY-SPEC-003`；
2. 新增 UI 目录或文件类型必须先更新 `XY-ARCH-007`；不得先写代码后追认；
3. 新增跨平台 UI 行为、断点、窗口规范先更新 `XY-DESIGN-005` 或对应平台设计文档；
4. 页面主路径、能力优先级变更先更新 `XY-DESIGN-004` 与 `XY-PLAN-006`；
   - M5-2 起 crate 名称映射以 `XY-IMPL-038` 与 `XY-ARCH-005 §8.1` 为准：共享应用层为 `xy-reader-app`（只依赖 `xy-reader-model`），UI 原则、页面、路由与交互不因名称合并改变；
5. 架构例外必须按 `XY-ARCH-004` 记录 ADR（范围、原因、退出条件）；
6. 评审门禁：
   - UI 是否直接访问 store/Repository/HTTP/文件；
   - 是否复制共享 Feature 业务状态；
   - 是否用布尔值堆叠替代路由；
   - 页面组件是否跨页面直接引用；
   - 是否把平台类型带入共享层；
   - 新目录/新接口是否有对应文档依据。

---

## 11. 落地顺序（R-2 对齐）

**存量事实与迁移原则（2026-12-24 检查）**：当前 `apps/reader-slice` 是 VS-01～VS-15 功能验证阶段的开发壳（固定 `420×760`、`main.rs` 集中 89 个回调、`app.slint` 用页面布尔值切换、页面为线性表单式界面），与本文及 `XY-DESIGN-005/006` 的目标 UI 存在整体差距。R-2 迁移必须**同时按当前文档重做壳、页面视觉与交互**，只复用共享 Feature/Host 业务逻辑、命令语义与 Binder 投影方式；不得把旧 `app.slint` 的页面块原样平移。当前拆分基线、页面映射与批次以 `XY-IMPL-020` 为准。

按切片推进，不做一次性大重写：

1. 定义 `Route` / `LayoutClass` / 页面 Binder 模型与 UI 契约（按 `XY-SPEC-003 v1.4 §2.13`）；
2. 搭 Shell：`navigation.rs`、`layout.rs`、`shell/`、`theme.slint`、`app.slint` RouteHost；
3. 选书架页打通垂直切片：`BookshelfPage.slint` + `bindings/bookshelf.rs`，按新规范重做页面并验证快照 → Model → callback → 命令闭环；
4. 迁移阅读页并验证生命周期/关闭保存/沉浸式路由；阅读页视觉与交互按 `XY-DESIGN-006 v1.0` 纸墨阅读界面整体重做，共享 Feature 暂缺的换源校验、分组筛选、离线缓存统计与日志等能力先登记缺口，不在 UI 假造成功；
5. 按 `XY-IMPL-020` 的批次迁移搜索、详情、书源、导入、订阅、首页、书签、规则、维护，并同步按当前设计规范重做页面；
6. 路由稳定后接入 `XY-DESIGN-005` 自适应 Rail/双栏；
7. 每完成一步跑 `cargo fmt`、测试与 UI 构建，并更新实现记录。

---

## 11.1 Route 与页面 ID 映射登记表（W1-R2-01，2026-12-25）

> 本表是 `apps/reader-desktop/src/navigation.rs` 的 `Route::page_id()` 与 `XY-DESIGN-003` 页面地图的唯一对照依据；页面新增/合并/临时替代必须同步此表与 `navigation.rs` 单测。

| Route | code | 页面 ID | 说明 |
|---|---:|---|---|
| `Shelf` | 0 | `P1` | 书架主页面 |
| `Reader` | 1 | `S4` | 纸墨阅读页（含浮层 OverlayStack） |
| `Search` | 2 | `S1` | 搜索 |
| `BookDetail` | 3 | `S3` | 书籍详情（可在 Expanded+ 作为 Search 右栏，路由值由 Binder 归一化） |
| `Source` | 4 | `S5 + S6` | 书源管理 + 书源详情（列表+编辑合并路由） |
| `SubscriptionSources` | 5 | `P3` | 订阅主页/源列表；`layout_class < 2` 仅渲染全宽源列表，`>= 2` 为源+文章/阅读双栏 |
| `SubscriptionArticles` | 6 | `S7` | 订阅资源列表（整合原型：当前源分类 + 资源列表/网格；Medium 及以下独立页；Expanded+ 归一为路由 5 + `sub_has_articles`） |
| `SubscriptionReader` | 7 | `S8` | 旧订阅文章阅读（保留历史窗口恢复兼容；新资源流统一经 `SubscriptionResource`/`SubscriptionStage`） |
| `Home` | 8 | `P4` | 首页 |
| `Bookmarks` | 9 | `M10（临时独立页）` | 页面地图 M10 为书签/笔记浮层；当前为独立页，后续按 M10 归并且保留独立页兼容入口 |
| `Rules` | 10 | `S11/S12/S13 + S22（编辑）` | 三 tab 规则列表+编辑；S18 标签规则未实现，不声称覆盖 |
| `Maintenance` | 11 | 无页面地图 ID（E2 临时页） | 显示名「设置与维护」，代码模块名保留 `Maintenance`；P5/S15/S20 落地后拆分或替换 |
| `Import` | 12 | 无直接页面地图 ID（临时独立页） | 本地导入/添加 URL，仅参考 M5/M6 交互；不是 S13 字典规则 |
| `Discover` | 13 | `P2` | 发现页；Compact/Medium 单栏手风琴，Expanded+ 左来源栏+右分类内容双栏（VS-16） |
| `ExploreBooks` | 14 | `S2` | 分类书单；返回 Discover 保留展开/筛选；详情来源为 `DetailOrigin::Discover`（VS-16） |
| `BookGroups` | 15 | `S10` | 书架分组管理二级页；归属 `Shelf` 目的地，返回栈 `[Shelf, BookGroups]`；删除当前分组/失效分组回退「全部」；`window-state.conf` 增 `shelf_group_code` 支持恢复分组筛选（VS-17） |
| `SubscriptionResource` | 16 | `S7a` | 订阅资源详情（整合原型 `#view-int-resource-detail`）；归属 `Subscriptions` 目的地；由路由 5/6 的资源列表 push，展示当前源已加载资源的真实字段；返回保留分类/视图/limit；`window-state.conf` 复用 `sub_source_id`/`sub_article_id` 恢复，源或资源缺失回订阅（XY-PLAN-016 Phase 4） |
| `SubscriptionStage` | 17 | `S7b` | 订阅内容舞台（整合原型 `#view-int-resource-stage`）；归属 `Subscriptions` 目的地；由 `SubscriptionResource` push，按真实 `SubscriptionKind` 分发视频/漫画/音频/文章/图片占位舞台并复用现有进度保存/标记已读；返回逐级回资源详情；不改 Core/Data/schema（XY-PLAN-016 Phase 4） |

**顶层导航映射**：`0 书架（P1）`、`1 发现（P2，VS-16 起替代临时 Search）`、`2 订阅（P3）`、`3 首页（P4）`、`4 设置与维护（E2 临时页，P5 我的未落地时的临时替代，P5 落地后替换）`。导航高亮由 `RouteStack::active_destination()` 计算并投影到 `active-destination`，`.slint` 不再手算高亮；`Route::Source` 归属 `设置与维护`，首页来源详情归属首页，搜索/分类书单/发现来源详情归属发现（`DetailOrigin::Discover`）。

**桌面端入口补充（2026-12-26）**：桌面 Rail / 侧栏只渲染前 4 个阅读目的地，第 5 项「我的」不显示；顶栏头像账户菜单承载 P5 入口及既有二级页快捷入口（书源管理/规则/字典规则/设置/备份/外观/缓存/诊断/应用信息），`active-destination` 仍由根路由计算（账户菜单打开的 `Maintenance` 归属 `Settings=4`）。Compact 底部导航保留 5 项。账户菜单保持为当前「我的」页面与既有页面的入口集合，不新增 Route。

> **VS-18 维护页补充（2026-12-25）**：缓存查看与分类清理并入既有 `Maintenance`(11) 页的「缓存概览」区块，不新增 Route/页面 ID；`MaintenanceUi` 在既有页面模型 global 内由 7 属性/8 回调扩为 **12 属性/11 回调**（新增概览/明细/消息/空态与刷新、清理回调），根窗口仍为 6 壳属性/6 壳回调，`app.slint` 623→630 行（上限 760）；`MaintenancePage.slint` 负责概览、分 kind 明细（`Other` 仅展示）、二次确认后的反馈与空/错/成功态，业务状态与命令仍归 `MaintenanceFeature`（详见 `XY-IMPL-023`）。

> **VS-19 应用外观补充（2026-12-25）**：应用外观基础设置仍并入既有 `Maintenance`(11) 页顶部「应用外观」区块，**不新增 Route/页面 ID**；`MaintenanceUi` 由 12 属性/11 回调扩为 **18 属性/15 回调**（新增 `appearance` 主题/缩放/封面/密度/错误/实际明暗 6 属性与 4 回调），根窗口新增 `theme-dark`/`font-scale` 两个注入属性（6→8 壳属性，壳回调仍 6 个），`app.slint` 630→**648 行**（上限 760）；`ShelfUi` 新增 `shelf-show-covers`/`shelf-density`，`ShelfBookItem` 新增 `cover-url` 与 `cover-image: image`（Slint `Image.source` 只接受 `image` 类型；远程封面不抓取、显示纸墨占位）；`Theme` 全局改为浅/深动态 token + `font-*` 缩放 token，`ReaderPage` 正文保持 `ReaderSettings` 独立；`tools/ui_gate.py` 新增规则 6（除 `theme.slint` 外禁止硬编码颜色与字号字面量），运行 `app.slint=648 行；errors=0 warnings=0`；实测与边界见 `XY-IMPL-024`。

> **VS-20 首页补充（2026-12-25）**：首页补缺在既有 `Home`(8/P4) 页落地，**不新增 Route/页面 ID/global**；`HomeUi` 由 6 属性/7 回调扩为 **13 属性/12 回调**（新增 `home-stale`、`home-today`、`home-goal-summary`、`home-goal-progress`、`home-goal-editing`、`home-goal-input-minutes/words` 与 `open-home-goal-editor/cancel-home-goal-editor/save-home-goal/clear-home-goal/open-home-discover`），`HomePage.slint` 增至 **427 行**（今日目标卡片、内联目标表单、最近阅读空态「去发现」、stale 错误条），`page_ui.slint` 383 行，`app.slint` 648→**660 行**（上限 760，仅首页属性/回调接线）；打开首页/刷新先经 Host `ensure_local_date_summaries()` 校验本地日期偏移标记，打开最近阅读失败停留首页并显示错误（`open_reading_inner` 仅 `Ready` 后切换路由）；页面全部使用 `Theme.*` token，`ui_gate` 通过 `app.slint=660 行；errors=0 warnings=0`；实测与边界见 `XY-IMPL-025`。

> **VS-21 词典查词补充（2026-12-25）**：选词查词在既有 `Reader` 页内以 `Overlay::ReaderDictionary`（`dismiss_priority=7`，位于 Settings=6 与 More=8 之间）呈现，**不新增 Route/页面 ID/global**；阅读正文由新组件 `ui/components/ReaderText.slint` 按字符单元格渲染（新增 `ReaderCharCell`，`ReaderTextLayout` 纯 Rust 布局计算命中/选区/包围盒），新增 `ui/components/ReaderDictionarySheet.slint`（`idle/loading/hit/nomatch/no-rules/failed` 六态，宽屏底部居中 `min(720,width-64)`、641–760 窄布局 `width-24` 并显示顶部拖动条、底距 16/12/0px）；`ReaderUi` 由 43 属性/33 回调扩为 **62 属性/40 回调**（新增 `reader-cells`、选区 `active/start/end/text/rect-x/y/w/h`、`reader-dictionary-open`、词典查询词/状态/标题/释义/规则名/来源/错误/已尝试文案与 7 个回调），`page_ui.slint` 409 行、`ReaderPage.slint` 757 行、`app.slint` 660→**686 行**（上限 760）；`theme.slint` 新增 `reader-selection-bg`/`reader-bar-bg`/`reader-bar-fg` 三个主题 token，全部页面经 `Theme.*` 取色；查词状态归 `DictionaryFeature`（`DictionaryState { query, result, error, status }`），Binder 只做投影与把 `RuleFailed` 映射为可读错误；打开词典浮层/取消选区/离开阅读均按既有 `OverlayStack` 与 `reader_back` 顺序处理；`ui_gate` 通过 `app.slint=686 行；errors=0 warnings=0`；实测与已知边界见 `XY-IMPL-026`。

> **VS-23 书源管理补充（2026-12-26，XY-PLAN-016 Phase 5）**：书源管理仍使用既有 `Source`(4, `S5 + S6`)，**不新增 Route/页面 ID/global**；路由 4 由独立装配层 `ui/routes/SourceRoute.slint` 将 `SearchUi` 书源投影与回调注入 `ui/pages/SourcePage.slint`，页面组件拆分为 `ui/components/SourcePanels.slint`（导出 `SourceItem` 与 `SourceListPane`/`SourceDetailPane`/`SourceImportDialog`），`app.slint` 仅替换路由 4 挂载并继续导出 `SourceItem`（703 行，≤760）；适配规则为 `layout-class >= 2`（Expanded 及以上 ≥840）双栏（左列表+右详情），`< 2`（Medium/Compact）单列列表 + 详情模态（`show-back:true`、内部滚动、遮罩关闭）；导入为页内模态弹窗而不是新 Route/Overlay；左栏搜索/状态筛选与五项配置校验均为平台投影层本地过滤/推导，不访问数据库/网络；架构与 `XY-SPEC-003` VS-23 一致。

> **Phase 6A 阅读设置子页补充（2026-12-26，XY-PLAN-016 Phase 6A）**：阅读设置拆分在既有 `Reader`(1, `S4`) 页内以 `Overlay::ReaderSettings` 呈现，**不新增 Route/页面 ID/global**；抽屉宿主拆为 `ui/components/ReaderSettingsSheet.slint`（首页 + 阅读主题/字体/排版/简繁设置/翻页模式五子页框架、子页返回与 Esc 先回首页），排版控件拆为 `ui/components/ReaderLayoutSettings.slint`，`ReaderFontSettings.slint` 抽出可复用 `ReaderFontPage`（原底部字体弹层兼容保留），`ReaderScriptSettings.slint` 增 `show-title`；`pages/ReaderPage.slint` 仅挂载抽屉并转发回调（1686→**1389 行**），`app.slint` 705 行（≤760）；`ReaderUi` 新增 `reader-settings-page`（in-out）与 `set-reader-settings-page(int)`，`app_state.reader_settings_page` 仅会话内保存且抽屉关闭/重开归 0，`shell/overlay.rs` 增只读 `top_dismiss_target()` 供 Esc 判断；`theme.slint` 新增豆沙主题色板/token，`ReadingTheme::Bean`/`RenderTheme::bean()` 经 Binder 投影与渲染主题映射；对齐方式/页边距/自动翻页仅为 UI 本地预览不写业务状态，上下滚动仅 toast 提示（`XY-PLAN-015` Phase 7）。

> **Phase 6B 阅读浮层补充（2026-12-26，XY-PLAN-016 Phase 6B）**：在既有 `Reader`(1, `S4`) 页内新增/启用三个平台浮层：`Overlay::ReaderSearch`（新增，`dismiss_priority=1`，与 `ReaderCache`/`ReaderLog` 同层，共用通用模态层关闭顺序；阅读页底栏搜索图标打开底部搜索浮层）、`Overlay::ReaderCache`（沿用既有枚举，替换旧占位缓存弹窗为独立居中浮层组件）与 `Overlay::ReaderLog`（沿用既有枚举，新增居中日志浮层）；**不新增 Route/页面 ID/global**。浮层开关与 Esc/遮罩仍归平台 Shell 的 `OverlayStack`，`ReaderPage` 只发回调；新增组件 `ui/components/ReaderSearchSheet.slint`、`ReaderCacheSheet.slint`、`ReaderLogSheet.slint`，`ReaderPage.slint` 挂载并转发投影/回调；`ReaderUi` 新增搜索查询/结果/计数、缓存统计/当前章状态、日志条目/元信息等只读投影与开关/提交/跳转/清空回调（具体字段清单同步 `XY-SPEC-003 §2.13.4`）。会话内 `AppState` 记录搜索查询与结果、日志条目（不落库）；搜索首版仅对当前章真实正文做本地匹配并显式标注「当前仅检索当前章」，点击结果按 `ReaderOpenTarget::Anchor` 跳转当前书对应章/偏移；离线缓存使用 `MaintenanceFeature` 真实 `CacheOverview` 章节汇总与当前章 `cached` 状态，清理沿用 `PendingConfirm::ClearCache{kind: Some(CacheKind::Chapter)}` 二次确认，不伪造逐章明细或「缓存全部章节」；阅读日志记录本次会话真实加载/刷新/书签/缓存/换源/搜索操作，标明不持久化。详见 `XY-IMPL-051`。

> **发现书单/书架列表按行虚拟化补充（2027-01-01，`XY-PLAN-035` P2 / `XY-PLAN-036`，`XY-SPEC-003 v2.3`）**：`Shelf` 页与 `Discover` 书单区的列表改为 Slint `ListView` 按行实例化可见项。`ExploreUi`/`ShelfUi` 的平铺 `books` 模型直接替换为行模型（`book-rows`/`shelf-book-rows`，行结构 `ExploreBookRow`/`ShelfBookRow`，行内 `items` 为当前行条目），并新增列数/总数投影与发现视图切换回调；**列数与分行计算归 Binder**（按窗口逻辑宽度、既有断点与 `grid-view`/`shelf-show-covers` 计算唯一来源），Slint 不再计算列数，只按行模型与列数渲染当前行，不承载业务状态。窗口跨断点或切换视图/列数变化时由 Binder 重算列数并按需重建行；封面到达与选择状态变化只更新变化条目/行（`set_row_data`），追加只 `push` 新行；分组/筛选/删除/置顶排序等改变行结构时重建行模型。行距通过行项内部留白保留（`ListView` 无 `spacing`），不改变 `XY-DESIGN-005 §10.3/§12.4` 的视觉参数；不改 Route/Overlay/页面 ID/新增 global/业务回调签名/schema。`app.slint` 保持 ≤760 行，拆出的组件放既有 `ui/components/` 且新文件 ≤400 行，不抬高 `ui_gate`/`engine_gate` 基线；契约详见 `XY-SPEC-003 v2.3 §2.13.4 补充`，实施见 `XY-IMPL-101`。

> **阅读页页眉页脚视觉减重补充（2027-01-01，`XY-DESIGN-005 §16` / `XY-PLAN-034 §12` / `XY-IMPL-102`）**：仅调整 `Reader` 页固定页眉/页脚视觉，不新增 Route/Overlay/global/回调签名/schema；`theme.slint` 新增 `reader-chrome-ink(theme)` 仅用于页眉书名，`ReaderPage.slint` 以局部派生色 `reader-chip.with-alpha(0.6)` 作按钮悬停底色，未在页面硬编码颜色/字号；`app.slint` 保持 760 行，门禁不抬高；详见 `XY-IMPL-102`。

**跨断点归一化**：`RouteLayoutState` + `reconcile_layout_route(state, layout_class)` 为唯一跨断点规则；Binder 只按归一化后的 `search_detail` / `sub_has_*` / `detail_origin` 投影，不各自判断断点。规则与测试见 `navigation.rs` 单测与 `XY-AUDIT-002 §4.2 R1-01`。

---

## 12. 非目标

- 不要求所有平台使用同一 UI 框架或共享 Slint 页面；
- 不把 UI 布局、动画、控件类型塞入 Core/Data/Platform；
- 不为了架构拆分中断业务切片推进；
- 不把旧 `apps/android` / 旧 `xy-*` 结构作为新基线约束；
- 不提前实现未立项平台壳。

---

## 13. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-24 | 首次发布：定义新基线多平台 UI 架构、契约归属、路由/状态/Shell/Binder、自适应与 Slint 落地规则；配套 `XY-ARCH-007 v1.2`、`XY-DESIGN-005 v1.0`、`XY-SPEC-003 v1.4` |
| v1.0（补充） | 2026-12-25 | 新增 §11.1 Route 与页面 ID 映射登记表、顶层导航临时替代与跨断点归一化说明（W1-R2-01） |
| v1.0（补充） | 2026-12-25 | VS-16 落地同步：§4.3 标记 P2/S2 已落地；§11.1 登记 `Discover`(13)/`ExploreBooks`(14)、顶层导航第 2 项改为「发现」、`DetailOrigin::Discover` 与 `active_destination` 归属 |
| v1.0（补充） | 2026-12-25 | VS-17 落地同步：§4.3 标记 `S10` 分组管理已落地；§11.1 登记 `BookGroups`(15,S10)、`Shelf` 归属与返回栈、`shelf_group_code` 恢复；`R2-02` 拆分为 9 个页面模型 global（`app.slint` 623 行，上限 760） |
| v1.0（补充） | 2026-12-25 | VS-18 落地同步：§11.1 注记维护页(11)新增缓存概览/分 kind 明细/分类与全量清理，不新增 Route；`MaintenanceUi` 12 属性/11 回调，根壳仍 6/6，`app.slint` 630 行（上限 760） |
| v1.0（补充） | 2026-12-25 | VS-19 落地同步：§5.1 补主题运行时（`Theme` 可注入 `theme-dark`/`font-scale`、根 `changed` 赋值、页面禁硬编码颜色/字号、阅读正文独立）；§11.1 注记维护页(11)新增「应用外观」区块不新增 Route，`MaintenanceUi` 18 属性/15 回调、根壳 8 属性/6 回调、`ShelfUi` 新增封面/密度属性、`app.slint` 648 行（上限 760）与 `ui_gate` 规则 6 |
| v1.0（补充） | 2026-12-25 | VS-20 落地同步：§11.1 注记首页(8/P4)新增今日目标卡片/进度/内联表单/空态去发现/stale 提示，不新增 Route/global；`HomeUi` 13 属性/12 回调、`HomePage` 427 行、`app.slint` 660 行（上限 760）、`ui_gate` 通过；打开最近阅读失败停留首页；实测与边界见 `XY-IMPL-025` |
| v1.0（补充） | 2026-12-26 | XY-PLAN-016 Phase 4 订阅完整流程路由登记：§11.1 新增 `SubscriptionResource`(16,S7a)/`SubscriptionStage`(17,S7b)，明确归属 `Subscriptions`、push/back 栈语义、`window-state.conf` 恢复与缺省回订阅；路由 6 升级为资源列表（窄屏独立页/宽屏并回路由 5），路由 7 仅保留旧窗口恢复兼容（VS-22） |
| v1.0（补充） | 2026-12-25 | VS-21 落地同步：§11.1 注记阅读页(3/S4)以 `Overlay::ReaderDictionary`(priority 7) 提供长按选词+操作条「复制｜查词」与词典六态浮层，不新增 Route/global；新增 `ReaderText`/`ReaderDictionarySheet` 组件与 `ReaderCharCell`，`ReaderUi` 62 属性/40 回调、`app.slint` 686 行（上限 760）；`theme` 新增选区/操作条 token；实测与边界见 `XY-IMPL-026` |
| v1.0（补充） | 2026-12-26 | M5-2 应用层合并同步（`XY-IMPL-038`）：固定原则/分层图/依赖方向/契约归属/§8 共享壳统一改为 `xy-reader-app`（合并原 `xy-reader-feature`/`xy-reader-host` 与 `xy-reader-core` 剩余用例），`xy-reader-app → xy-reader-model`，`data/platform → model` 端口；壳层新增 `composition/` 组合根注入实现（`ReaderAppParts`）；不改 UI 原则、页面、路由与交互 |
| v1.0（补充） | 2026-12-26 | XY-PLAN-016 Phase 5 书源管理补充：§11.1 注记 `Source`(4) 由 `SourceRoute.slint` 装配、`SourcePanels.slint` 拆分列表/详情/导入弹窗，`layout-class >= 2` 双栏、Medium/Compact 单列 + 详情模态，导入为页内模态弹窗不新增 Route/Overlay，本地筛选与配置校验不发网络；`app.slint` 703 行；详见 `XY-IMPL-049` |
| v1.0（补充） | 2026-12-26 | XY-PLAN-016 Phase 6B 阅读浮层补充（`XY-IMPL-051`）：§11.1 登记阅读页内 `Overlay::ReaderSearch`（新增，priority 1，与 `ReaderCache`/`ReaderLog` 同层）、`ReaderCache`/`ReaderLog` 独立浮层组件（`ReaderSearchSheet`/`ReaderCacheSheet`/`ReaderLogSheet`）；浮层开关归 Shell、页面只发回调；搜索首版真实匹配当前章并标注范围，缓存取真实 `CacheOverview` 章节汇总 + 当前章状态并沿用二次确认清理，日志记录会话内真实操作不持久化；无新 Route/global，详见 `XY-IMPL-051` |
| v1.0（补充） | 2026-12-26 | XY-PLAN-016 Phase 6A 阅读设置子页补充（`XY-IMPL-050`）：§11.1 登记 `Reader` 页内 `Overlay::ReaderSettings` 抽屉拆为 `ReaderSettingsSheet.slint`（首页+五子页框架）+ `ReaderLayoutSettings.slint`（三滑杆/字号/缩进/对齐/页边距预览）、`ReaderFontPage` 复用与 `show-title`；`ReaderUi` 增 `reader-settings-page`/`set-reader-settings-page`，会话状态 `reader_settings_page` 与只读 `top_dismiss_target()` 支持 Esc 子页回首页；`ReaderPage` 1686→1389 行、`app.slint=705`；`theme.slint` 豆沙主题 + `ReadingTheme::Bean`/`RenderTheme::bean()`；无新 Route/Overlay/global，对齐/页边距/自动翻页仅本地预览；详见 `XY-IMPL-050` |
| v1.0（补充） | 2026-12-29 | `XY-PLAN-025 v1.1` / `XY-ADR-0019` 缓存体系 UI 边界补充：① “阅读设置 → 缓存”仍是 `Reader` 页内既有 `Overlay::ReaderSettings` 的第 6 子页（`page=6`，不新增 Route/Overlay/global）；② “设置 → 数据与存储”是既有 Maintenance/设置分类内的子页，桌面沿用 P5 分类+内容双栏，窄屏作为独立子页并入返回栈，不新增主导航/Route/页面 ID；③ 离线缓存沿用 `Overlay::ReaderCache`，不新增 Overlay；Shell 只负责开关与命令转发，任务进度/队列/配额等业务状态归 App/Feature，Binder 提供只读投影；④ 新增投影与回调先写入 `XY-SPEC-003 §2.13.4`；⑤ 新组件拆出，`app.slint` 保持 ≤760 行，不得把业务状态塞入 Slint；⑥ Windows/Android 原型同步列入 Phase 6，原型不得冒充独立设计依据 |
| v1.0（补充） | 2027-01-01 | 发现书单/书架列表按行虚拟化补充（`XY-PLAN-035` P2 / `XY-PLAN-036`）：§11.1 增补 `ExploreUi.book-rows`/`ShelfUi.shelf-book-rows` 行模型与列数/总数/发现视图切换投影由 Binder 计算、Slint `ListView` 只渲染可见行；平铺 `books` 直接替换；不改 Route/global/业务回调/schema；`app.slint ≤760`、组件新文件 ≤400 行、门禁基线不抬高；详见 `XY-SPEC-003 v2.3 §2.13.4 补充` |
| v1.0（补充） | 2027-01-01 | 阅读页页眉页脚视觉减重（`XY-DESIGN-005 §16` / `XY-PLAN-034 §12` / `XY-IMPL-102`）：§11.1 登记 `theme.slint` 新增 `reader-chrome-ink(theme)` 仅用于页眉书名、`ReaderPage.slint` 局部派生 `reader-chip-soft`；固定页眉 `40px`/页脚 `32px`，无新 Route/Overlay/global/回调/属性契约；`app.slint 760`、`ui_gate`/`engine_gate` 通过，Linux 四主题实测通过（Windows 真机待验） |
| v1.0（补充） | 2027-01-01 | 文档口径校正（`XY-IMPL-103`）：§11.1 虚拟化注记明确“选择状态变化更新变化条目、分组/筛选/删除/置顶排序等结构变化重建行模型”；配套文档 `XY-SPEC-003` 更新至 v2.3 |

> **M5-6 同步（2026-12-27，`XY-IMPL-057`，`task/m5-6-8fe4252`）**：新基线唯一现行桌面 UI 壳为 `apps/reader-desktop`（M5-6 由旧切片壳改名；包名/二进制名 `xingyue-reader-desktop`），UI 49 文件哈希一致、`diff -r` 为空、`app.slint=741`、`ui_gate` 0/0。只读诊断命令是独立壳 `apps/xy-doctor`（根 workspace 成员，无 UI 页面、不改路由/浮层/AsyncTasks）；其命令为 `env`/`schema`/`migrations`/`cache`/`sources`/`diagnostics`，只读优先，不写业务库。`cfg(target_os)` 仅允许在 `xy-reader-platform`（桌面壳字体选择器已迁入 `xy-reader-platform::fonts`）。

---

## 14. 补充（2026-12-29，`XY-PLAN-026 v1.0`，方案目标态·未实施）

- **窗口工作区能力归 `xy-reader-platform`**：Slint 1.19 无显示器工作区 API，Windows `GetMonitorInfoW` 等平台代码只能放在 `xy-reader-platform`（维持 §1/§2 `cfg(target_os)` 仅限平台层约束）；桌面壳 `apps/reader-desktop/src/shell/` 只调用平台无关的工作区查询结果和纯计算函数，接收 `WorkArea` 数据并调用 Slint `set_size`/`set_position`，不在 Shell 写 `cfg(windows)`。窗口尺寸策略与 `window-state.conf` v2 属于 Shell 表现层，不进入共享 Feature。
- **视图模式设置归共享模型 + 应用设置能力**：`ReaderViewMode { Single, Double }` 与 `hide_page_seam/hide_page_border` 属于 `ReaderSettings`（`xy-reader-model`），读写走 `xy-reader-app` `ReaderSettingsFeature` 及既有 `ReaderSettingsRepository`；Slint 只读投影并发回调，不保存偏好/不判断持久化。`页面模式` 不作为术语，统一「视图模式」。
- **双页显示几何与装饰归桌面 Shell/Slint**：`xy-reader-text` 继续单页栏宽分页，不新增多栏排版契约；桌面 Binder 负责把连续单页成对投影为左右页图/cells，`ReaderPage.slint` 负责页缝/纸张边界/阴影装饰；`hide_page_seam`/`hide_page_border` 不得触发排版/页图重渲染。双页页图缓存继续走既有 `PagedBitmapCache` 窗口，不新增第二套缓存。
- **阅读背景单一真源**：页图底色归 `xy-reader-render::RenderTheme`；桌面壳 `theme.slint` 的 `reader-bg`、Android 阅读容器/占位色和原型主题色板只能镜像该真源，不得在页面组件硬编码阅读底色；不改变 `Theme` 全局浅/深壳 token 与书架页面。
- **不新增 Route/Overlay/global/页面 ID/schema**：阅读设置继续是 `Route::Reader` 内 `Overlay::ReaderSettings` 的排版子页；`app.slint ≤760`；平台交互差异（Android 无双页入口）继续归平台壳。
- 本轮仅同步方案/规范/原型，不改生产代码/依赖/schema；详细投影字段、回调与验收见 `XY-PLAN-026`、`XY-SPEC-003 §2.13.4`、`XY-SPEC-004 §8`。
