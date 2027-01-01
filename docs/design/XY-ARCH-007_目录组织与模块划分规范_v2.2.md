# XY-ARCH-007：目录组织与模块划分规范 v2.2

| 项目 | 内容 |
|---|---|
| 编号 | XY-ARCH-007 |
| 版本 | v2.2 |
| 日期 | 2027-01-01 |
| 状态 | 生效 |
| 适用范围 | 根 workspace、`apps/reader-desktop`、`apps/xy-doctor`、`apps/browser-assist`、`ui/**`、`tools/**` |
| 上位依据 | `XY-DOC-000`、`XY-ADR-0022`、`XY-ADR-0023` |
| 替代 | `XY-ARCH-007 v2.1`（已归档） |

---

## 0. 边界

1. 根 workspace 是引擎与工具链的唯一常规构建根；`apps/reader-desktop` 是独立 workspace，不加入根 members；
2. 根 workspace 的 11 个 `xy-reader-*` 目标 crate 是共享引擎层；桌面壳只做装配、Binder/投影与 UI 宿主；
3. `apps/xy-doctor` 是根 workspace 的诊断壳，只依赖目标 crate；
4. `apps/browser-assist` 是可选 Windows sidecar（`XY-ARCH-013` / `XY-ADR-0017`），独立 workspace，不属于 `engine_gate` 的 SHELLS；
5. 本规范是依赖矩阵的唯一正文来源；`XY-ENG-002` 与 `engine_gate` 只登记检查映射。

---

## 1. 目录树

```text
xingyue/
├── Cargo.toml                         # 根 workspace：11 crate + xy-doctor + 3 spikes
├── crates/
│   ├── xy-reader-model/               # 领域模型、值对象、错误；零内部依赖
│   ├── xy-reader-rule/                # 规则解析与替换净化
│   ├── xy-reader-js/                  # QuickJS 宿主与 JS 辅助
│   ├── xy-reader-net/                 # HTTP、编码、解析基础
│   ├── xy-reader-text/                # Parley 排版/测量/分页
│   ├── xy-reader-local/               # 本地 TXT/EPUB 等导入
│   ├── xy-reader-render/              # Vello CPU 绘制
│   ├── xy-reader-store/               # SQLite 仓储、迁移、导入导出
│   ├── xy-reader-source/              # 书源执行、发现、搜索、目录/正文编排
│   ├── xy-reader-platform/            # 平台差异：路径、字体注册、系统主题、WebView 边界
│   └── xy-reader-app/                 # 用例、Feature、宿主端口装配、缓存/阅读/设置等
├── apps/
│   ├── reader-desktop/                # Slint 桌面壳；独立 Cargo workspace
│   │   ├── src/{bindings,composition,shell,fixtures}/
│   │   └── ui/{app.slint,theme.slint,page_ui.slint,routes/,pages/,components}/
│   ├── xy-doctor/                     # 诊断壳
│   └── browser-assist/                # 可选 Windows sidecar（WebView 验证）
├── spikes/                            # 评估用 spike，不是生产依赖目标
├── tools/                             # engine_gate.py / ui_gate.py / doc_gate.py 等
└── docs/
```

规则：

- 新代码放到拥有该职责的既有 crate；跨边界能力先补端口和 ADR，不在壳里实现共享逻辑；
- 旧 `xy-*` crate 名（`xy-cli`、`xy-source`、`xy-rule`、`xy-text`、`xy-local`、`xy-render`、`xy-reader-core/data/feature/host` 等）不得恢复，也不得作为目录、成员或依赖出现；
- `spikes/` 可保留历史试验，但生产 crate 不得依赖 spike；`spikes/s2-js-host`、`spikes/s4-ebookrs-eval` 保持 exclude。

---

## 2. 规则表

| 规则编号 | 等级 | 规则 | 检查方式 |
|---|---|---|---|
| `ARCH-DEP-001` | H | 根 members 与内部依赖必须符合 §3 矩阵；默认正常依赖不得超出矩阵；任何成员不得依赖旧 `xy-*` 或非目标 `xy-reader-*` | `engine_gate` G1/G2/G3/G7/G8/G10 |
| `ARCH-PLAT-001` | H | `cfg(target_os)` / `cfg(not(target_os))` / `cfg!(...)` 等源码平台条件仅允许出现在 `xy-reader-platform`；`apps/browser-assist` 作为 Windows sidecar 保留其平台条件为例外；Cargo `[target.'cfg(...)']` 依赖表属于构建期依赖选择，不作为源码平台分支 | `engine_gate` G4 |
| `ARCH-BINDER-001` | H | `apps/reader-desktop/src/bindings/**/*.rs` 生产文件不得直接做网络或文件 I/O，不得引用 `xy_reader_net`、`NetHttpFetcher`、`NetClient`、`std::fs`、`std::net`、`File::`、`OpenOptions`；需要的 I/O 必须经 `src/composition/` 组合根封装 | `engine_gate` G11 |
| `ARCH-LEGACY-001` | H | 旧 `xy-*` 目录、`apps/reader-slice` 旧目录与旧依赖边保持为 0 | `engine_gate` G7/G9 |
| `ARCH-SHELL-001` | H | `apps/reader-desktop`、`apps/xy-doctor` 只能依赖 11 个目标 `xy-reader-*`；壳不承载共享业务实现 | `engine_gate` G10 + 评审 |
| `CODE-FILE-001` | H | 禁止 `utils.rs` / `helpers.rs` / `common.rs` / `misc.rs` 及同名目录下的 `.rs` | `engine_gate` G6 |
| `SIZE-RS-001` | W | 生产 Rust 文件 `>600` 行告警、`>800` 行评审 | `engine_gate` `size_warnings` |
| `SIZE-RS-002` | W | 测试/示例/基准 Rust 文件 `>800` 行告警，不作为阻断 | `engine_gate` `size_warnings` |

平台条件口径（`ARCH-PLAT-001`）：

1. 源码中的 `cfg(target_os = ...)`、`cfg(not(target_os = ...))`、`cfg!(target_os = ...)` 与 `cfg(windows)` / `cfg!(windows)`、`cfg(macos)`、`cfg(android)`、`cfg(unix)` 等目标平台判断都计入；
2. `crates/xy-reader-platform/**` 是唯一共享平台适配层；`apps/browser-assist/**` 是可选 Windows sidecar，其 `#[cfg(windows)]` / `#[cfg(not(windows))]` 保留；
3. 第三方 Cargo `[target.'cfg(...)']` 依赖表不进入 G4 源码检查，由 `Cargo.toml` 审查与 ADR 例外登记约束；
4. 测试中的 `#[cfg(test)]` 不属于平台分支，不触发 G4。

Binder I/O 口径（`ARCH-BINDER-001`）：

1. 扫描范围为 `apps/reader-desktop/src/bindings/**/*.rs` 的生产文件，排除 `*_tests.rs`；
2. 禁止直接引用网络客户端/请求类型或直接调用文件系统 API；UI 事件、代次取消、缓存键、模型投影与调度包装仍可留在 Binder；
3. 字体下载/导入、封面探测/下载/落盘、书源导入输入读取/网络抓取、代理策略应用等 I/O 由 `src/composition/` 提供函数封装，Binder 只调用封装并维护界面状态。

---

## 3. 依赖矩阵（唯一正文）

### 3.1 目标 crate

| crate | 默认正常依赖的内部 crate | 说明 |
|---|---|---|
| `xy-reader-model` | 无 | 零内部依赖；领域模型/错误 |
| `xy-reader-rule` | `model` | 规则解析、替换净化 |
| `xy-reader-js` | `model` | 独立 JS 宿主 |
| `xy-reader-net` | `model` | 网络与解析基础 |
| `xy-reader-text` | `model` | Parley 排版/测量；不反向依赖 UI |
| `xy-reader-local` | `model` | 本地书导入 |
| `xy-reader-render` | `model`、`text` | 排版渲染；不反向依赖平台/UI |
| `xy-reader-store` | `model` | SQLite 持久化与迁移 |
| `xy-reader-source` | `model`、`rule` | 书源执行与发现/搜索/章节编排 |
| `xy-reader-platform` | `model`、`net`、`store`、`text` | 唯一允许平台 `cfg` 的 crate |
| `xy-reader-app` | `model` | 默认构建只依赖 `model`；其他实现依赖仅允许通过非默认 `test-support` feature 启用 |

`xy-reader-app` 的 `test-support` 可选内部依赖白名单：`store`、`platform`、`rule`、`js`、`net`、`source`、`text`、`local`。这些依赖不得进入 `default` feature，也不得进入默认正常依赖。

### 3.2 开发依赖

- `xy-reader-source` 的 dev-dependencies 允许 `xy-reader-js`；
- `xy-reader-app` 的 dev-dependencies 允许自身 `xy-reader-app`（`test-support` feature）；
- 其余内部 dev-dependencies 需先在 `engine_gate` 明确白名单和 ADR，不得只在 Cargo.toml 临时加入。

### 3.3 壳层与 sidecar

- `apps/reader-desktop`（包名 `xingyue-reader-desktop`）：可依赖 11 个目标 crate；平台适配经 `xy-reader-platform`，不得直接写平台分支；网络/文件 I/O 经 `composition`，不得放进 Binder；
- `apps/xy-doctor`（包名 `xy-doctor`）：属于根 workspace members，只依赖目标 crate；
- `apps/browser-assist`：可选 Windows sidecar，独立 workspace，仅通过受控协议/进程边界与桌面壳协作；其平台依赖按 `XY-ARCH-013` / `XY-ADR-0017` 审查。

---

## 4. 分层与模块划分

### 4.1 引擎 crate 内职责

- `model` 只放领域类型、值对象与错误，不放 I/O、SQLite、HTTP、进程或平台调用；
- `store` 拥有 schema、迁移、事务与仓储；SQL 只在此 crate 与数据库适配边界；
- `source` 负责书源执行编排，不直接依赖平台 UI 或桌面壳；
- `app` 放用例、Feature、跨仓储编排与宿主端口；`features/*` 之间不共享可变全局状态；
- 平台差异封装在 `platform`；`app`/`source` 使用端口接口，不直接调用 Win32/Android API；
- 单个业务模块优先按 use case / feature 分文件；文件大小只作 `SIZE-RS-001/002` 维护信号。

### 4.2 桌面壳目录

- `apps/reader-desktop/src/shell/`：窗口、路由栈、Overlay 优先级、快捷键与壳层状态；
- `apps/reader-desktop/src/bindings/`：按业务域拆分的 Binder，读取 Feature 并投影到 Slint；不直接写 SQL、网络或文件 I/O；
- `apps/reader-desktop/src/composition/`：依赖装配、适配器、平台端口实现，以及字体/封面/书源导入/代理策略等 I/O 封装；
- `apps/reader-desktop/ui/`：根壳、主题、页面、组件与路由装配；业务数据、路由数字和刷新边界留在 Binder/Shell；
- `apps/reader-desktop/ui/pages/` 一页一文件；`ui/components/` 只放跨页面复用组件；`ui/routes/` 放已拆出的路由块（`DiscoverRoute`、`SourceRoute`、`SubscriptionRoutes`、`SubscriptionWorkspace`）。

### 4.3 拆分原则

- 以职责/变化原因拆分，不以凑行数拆分；
- 超过 `SIZE-RS-001` 评审线或 `SIZE-UI-001` 评审线的文件在评审时说明：继续保留的理由、拆分计划、下一次触及时的动作；
- 历史大文件（如 `ReaderPage.slint`、`BookshelfPage.slint`、`ui_model.rs`）按任务逐步拆分，不在治理改造中一次性重写；
- 拆文件不产生空壳转发；被拆出的模块必须有明确 owner 和测试。

---

## 5. 依赖与文件命名检查

- 文件/目录主名不得是 `utils`、`helpers`、`common`、`misc`；命名主题必须体现业务职责；
- 测试目录命名使用业务或测试类型（`tests/`、`examples/`、`benches/`），不得被当作生产模块复用；
- 新 crate、新模块或新平台分支必须先补 ADR/规范再落代码；不得先合入再补文档。

---

## 6. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v2.0 | 2026-12-30 | 原目录与模块划分基线（已归档）。 |
| v2.1 | 2027-01-01 | 按 `XY-DOC-000` / `XY-ADR-0022` 收敛为现行唯一依赖矩阵；移除新文件 400 行硬门禁与逐文件棘轮，改为 `SIZE-RS-001/002` 告警；补充 `browser-assist` sidecar 与壳层边界；补充当前桌面目录与拆分原则。 |
| v2.2 | 2027-01-01 | 按 `XY-ADR-0023` 扩展 `ARCH-PLAT-001` 至 `cfg!`/平台名称条件并登记 Cargo target 表与 `browser-assist` 例外；新增 `ARCH-BINDER-001`（G11）；明确 Binder I/O 经 `composition` 封装。 |
