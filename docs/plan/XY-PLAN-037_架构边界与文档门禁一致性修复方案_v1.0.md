# XY-PLAN-037：架构边界与文档门禁一致性修复方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-037 |
| 版本 | v1.0 |
| 日期 | 2027-01-01 |
| 状态 | 待实施（本次仅建立计划文档并登记索引，未改代码/规范/门禁/CI） |
| 层级 | L3 执行方案（仅约束本任务，不替代现行规范；实施完成后按 `XY-DOC-000` 归档） |
| 关联规范 | `XY-ARCH-007 v2.1`、`XY-ARCH-008 v1.1`、`XY-ENG-001 v2.0`、`XY-ENG-002 v2.0`、`XY-DESIGN-005 v1.0`、`XY-DOC-000 v1.0` |
| 关联决策 | `XY-ADR-0022`（文档体系）；实施时新增 `XY-ADR-0023`（架构边界与例外确认） |
| 目的 | 把代码审计中确认的“代码问题、规范问题、门禁漏检”分开收敛：平台能力下沉到 platform、Binder 只保留投影、规范修正现有合理例外、补门禁与 CI 覆盖，并保持 UI/接口/行为不变 |
| 不包含 | 改页面布局/视觉参数、改 Route/Overlay/UI 契约、改 `XY-SPEC-003` 接口、修改 `app.slint` 路由标题映射、修改 `page-font-size` 默认值、修改 Cargo target 依赖表、立即拆分大型文件、回写历史实现记录 |

---

## 1. 背景与审计结论

### 1.1 当前基线（2027-01-01）

- 分支：`task/adr0020-search-session-20261231`；文档治理提交 `947e5ac`。
- 本地门禁：`engine_gate v2.0` `errors=0/warnings=11`，`ui_gate v2.0` `errors=0/warnings=2`，`doc_gate v1.0` `errors=0/warnings=0`。
- 代码层审计发现 2 类需要处理的问题：桌面壳源码残留平台条件判断、Binder 直接做网络/文件 I/O；另有 CI 与规范不一致、规范表述冲突和门禁覆盖缺口。

### 1.2 处理原则（先判定，再修改）

本次不把所有审计发现都按“代码违规”处理。已确认的判定如下：

| 项 | 判定 | 本计划动作 |
|---|---|---|
| `storage_settings.rs`、`browser_assist.rs` 的 `cfg!` 平台判断 | **新文档更合理** | 代码下沉到 `xy-reader-platform` 能力接口；壳层删除平台判断 |
| `bindings/font_tasks.rs`、`shelf_covers.rs`、`source_import.rs` 直接做网络/文件 I/O | **新文档分层更合理** | 把 I/O 迁到 composition 服务；Binder 只保留快照、任务事件、Slint 状态投影 |
| 桌面导航数量与 72px 表述 | **现有代码更合理** | 不改代码；修正 `XY-ARCH-008`：桌面侧栏 4 项 + 顶栏账户菜单，窄屏底部 5 项，72px 仅指桌面侧栏 |
| `ui/app.slint` 的 18 路 `topbar-title` 与按路由页顶偏移 | **现有代码更合理** | 不改代码；在 `XY-ARCH-008` 明确根壳可保留静态路由展示映射 |
| 测试支撑模块 `#![allow(dead_code)]` | **现有测试实践更合理** | 不改代码；在 `XY-ENG-001` 明确生产源码与测试支撑的边界 |
| `page-font-size: 17px` 默认值、`font-family: ""` 系统字体预览 | **现有代码更合理** | 不改代码；在 `XY-ARCH-008` 明确 token 规则的渲染属性范围与系统字体特例 |
| `reader-desktop` / `xy-reader-js` 的 Cargo `[target.'cfg(...)']` 依赖 | **现有代码更合理** | 不改依赖表；在 `XY-ARCH-007` 明确 Cargo target 第三方依赖不属于运行期平台分支限制 |
| CI 未带 `--locked` | **新文档更合理** | 在 `.github/workflows/ci.yml` 的根/桌面/`xy-doctor` build/test 补 `--locked` |
| `engine_gate` 漏检 `cfg!` / `cfg(windows)` / Binder I/O | **新规范/门禁意图更合理** | 扩展 `engine_gate` 检查并补规则说明 |
| `doc_gate` 只查核心 9 份文档 | **折中** | 保留“核心规范硬门禁”方向，仅把总索引中的现行补充文档纳入链接和规则编号检查 |
| 规模告警（`ui_model.rs`、`ReaderPage.slint` 等） | **新规范 W/review 口径合理** | 本次不拆分；在后续计划或实施记录写拆分评估，不把行数告警当错误 |

### 1.3 待处理问题清单

| 编号 | 级别 | 问题 | 归属 |
|---|---|---|---|
| P-01 | P0 | 桌面壳源码存在 `cfg!(target_os = "windows")`、`cfg!(windows)` | 代码 + 平台能力 |
| P-02 | P0 | Binder 直接创建 `NetHttpFetcher`、读写字体/封面文件、抓取书源 URL | 代码 + 架构边界 |
| P-03 | P1 | `XY-ARCH-008` 导航描述与 `XY-DESIGN-005`、实际 UI 冲突 | 现行规范 |
| P-04 | P1 | CI 命令缺少 `--locked`，与 `XY-ENG-002` 不一致 | CI |
| P-05 | P1 | `engine_gate` G4 不识别 `cfg!`、`cfg(windows)`，也不检查 Binder I/O | 门禁 |
| P-06 | P2 | 规范例外未写清：根壳静态路由映射、测试 `dead_code`、token 默认值、Cargo target 依赖 | 现行规范 + ADR |
| P-07 | P2 | `doc_gate` 未覆盖索引中的现行补充文档 | 门禁 |
| P-08 | W | 生产 Rust/Slint 文件规模 review 告警 | 后续治理，本次不改 |

---

## 2. 目标、非目标与前置决策

### 2.1 目标

1. `apps/reader-desktop/src/**` 不再出现运行期平台条件分支（`cfg!`、`cfg(windows)`、`#[cfg(target_os)]` 等），平台能力由 `xy-reader-platform` 提供。
2. `apps/reader-desktop/src/bindings/**` 的生产代码不再直接创建网络客户端或执行文件 I/O；Binder 只读取 Feature 状态、调用用例/端口、投影 Slint 属性并维护 UI 视图状态。
3. `XY-ARCH-007`、`XY-ARCH-008`、`XY-ENG-001`、`XY-ENG-002` 与代码实际边界一致，旧版归档并登记。
4. `engine_gate` 能识别 `cfg!` / `cfg(windows)` 与 Binder 生产代码 I/O；`doc_gate` 覆盖总索引列出的现行文档链接与规则编号。
5. CI 使用 `--locked` 运行 `XY-ENG-002` 规定的 build/test 命令；本地门禁和格式化通过，托管 CI 结果以实际运行为准。

### 2.2 非目标

- 不修改 `XY-DESIGN-005`、`XY-DESIGN-006` 的页面参数、视觉参数和交互；不改 `Route`/`Overlay`/Slint global 属性/回调名。
- 不改 `XY-SPEC-003` 的 Binder/Feature/UI 契约；如实现过程中发现必须改接口，先停手，按 `XY-DOC-000` 先改契约再实施。
- 不改 `ui/app.slint` 路由标题/页顶偏移，不把静态展示映射搬进 Binder。
- 不改 `page-font-size` 默认值、`font-family: ""` 系统字体预览、`#![allow(dead_code)]` 测试支撑、Cargo target 第三方依赖表。
- 不拆分 `ui_model.rs`、`ReaderPage.slint` 等规模 review 文件；本计划不把规模告警转为硬门禁。
- 不修改历史 `XY-IMPL-*`、旧计划、旧 ADR 正文；不回写归档文档。

### 2.3 前置决策与规范顺序

- 实施第一步新增 `XY-ADR-0023`，记录：平台能力下沉、`ARCH-PLAT-001` 的 `cfg!` 口径、Cargo target 依赖例外、`ARCH-BINDER-001` 分层、导航描述纠正、根壳静态路由展示、token 与测试 `dead_code` 边界、CI `--locked`。
- `XY-ADR-0023` 经项目负责人确认后，先更新并归档现行规范，再实施代码、门禁和 CI；不允许先合入代码后补规范。
- 本计划不设置 `[T]` 临时冻结；完成后按 `XY-DOC-000` 将本文件移入 `docs/archive/plan/` 并在 `docs/archive/README.md` 登记。

---

## 3. 具体修改方案

### 3.1 WP1：平台能力下沉（P0）

**改动文件**

| 文件 | 修改 |
|---|---|
| `crates/xy-reader-platform/src/paths.rs` | 新增公开能力函数 `storage_location_change_supported() -> bool`（内部使用 `cfg!(target_os = "windows")`，平台 crate 内允许）；在 `paths_tests.rs` 补单元测试 |
| `crates/xy-reader-platform/src/browser/assist.rs` | 新增公开能力函数 `webview2_runtime_supported() -> bool`（内部使用 `cfg!(windows)`）；在现有测试中补断言 |
| `apps/reader-desktop/src/composition/storage_location.rs` | 新增 `pub(crate) fn change_supported() -> bool`，转发平台能力；不向 Binder 暴露平台 crate 类型 |
| `apps/reader-desktop/src/bindings/storage_settings.rs` | `lock_reason` 改为调用 `composition::storage_location::change_supported()`，删除 `cfg!(target_os = "windows")` |
| `apps/reader-desktop/src/composition/browser_assist.rs` | `status_text` 改为调用 `xy_reader_platform::browser::assist::webview2_runtime_supported()`，删除 `cfg!(windows)` |

**验收**

- `rg 'cfg!\(|target_os|cfg\(windows' apps/reader-desktop/src --glob '*.rs'` 无命中。
- 平台 crate 的能力函数单测通过；`apps/reader-desktop` 编译/测试通过。
- `apps/browser-assist/src/main.rs` 的 `#[cfg(windows)]` 保留：它是 Windows 专用 sidecar，按 `XY-ARCH-013` 例外，不在本 WP 改动。
- `apps/reader-desktop/Cargo.toml`、`crates/xy-reader-js/Cargo.toml` 的 `[target.'cfg(...)']` 依赖表不改，仅在规范/ADR 中登记为第三方构建期依赖例外。

### 3.2 WP2：Binder 网络/文件 I/O 迁移到 composition（P0）

**目标结构**

```text
apps/reader-desktop/src/
├── bindings/
│   ├── font_tasks.rs        # 仅编排 FontEvent/进度/失败回传与 provider 安装调用
│   ├── fonts.rs             # 保持现有 UI 状态与回调；调用 composition 服务
│   ├── shelf_covers.rs      # 仅 CoverEntry/缓存/投影/任务回填；不再 import 网络或 std::fs
│   ├── source_import.rs     # 仅导入状态/回调/任务编排；输入解析交给 composition
│   └── cover_surface.rs     # UI 线程回填；保持现有调度
└── composition/
    ├── font_transport.rs    # FontTransport、下载/读取字体字节/许可证 I/O（替代 Binder 内 NetHttpFetcher/fs）
    ├── cover_jobs.rs        # 封面远程抓取、缓存探测/写入/删除、文件解码为像素与指纹
    └── source_import_input.rs # URL/本地路径读取与 15s/10MiB/代理网络抓取
```

**具体迁移**

1. `bindings/font_tasks.rs`
   - 移出 `use std::fs`、`xy_reader_net::{...}` 与 `FontTransport`；
   - 在 `composition/font_transport.rs` 提供下载、镜像回退、许可证抓取、字体文件读取/大小校验的接口；
   - Binder 保留 `download_font_worker` / `import_font_worker` 的事件发送、进度、失败文案和 `RegistryFontProvider` 调用顺序；
   - 更新 `bindings/fonts_live_tests.rs` 的调用路径（测试文件可保留 `#[cfg(test)]` 性质）。
2. `bindings/shelf_covers.rs`
   - 移出 `xy_reader_net` 与所有 `std::fs` 调用（`valid_cover_file`、`write_cover_atomic`、`remove_cover_file`、`remote_cover_relative_path` 的 I/O 部分、`record_remote_cover`）；
   - `composition/cover_jobs.rs` 负责：本地封面探测、远程封面缓存命中/下载/原子写入/损坏清理、缓存登记、解码为 RGBA 像素及降采样；向 Binder 返回纯数据结果（路径、指纹、像素、错误类别）；
   - Binder 保留 `CoverEntry`、`CoverMemoryCache`、内存预算、`slint::Image` 包装、`cover_surface` 调度；`bindings/cover_decode.rs` 的纯像素降采样逻辑同步迁入或由 composition 调用；
   - 更新 `shelf_covers_tests.rs`、`cover_decode.rs` 测试与 `cover_surface.rs` 调用点。
3. `bindings/source_import.rs`
   - 移出 `resolve_import_input_with_proxy`、`fetch_import_text` 及 `xy_reader_net`/`std::fs` 相关导入；
   - `composition/source_import_input.rs` 接收 raw 输入与 `ProxyHandle`，负责 URL 抓取、`file://`/本地路径判断、限长读取并返回 `Result<String, String>`；
   - Binder 保留 `ImportJobOutcome`、UI busy/status 状态、代次取消与 `ImportBookSources` 调用。
4. `composition/mod.rs` 增加对应 `mod` 声明；`bindings/mod.rs` 仅移除已迁出的内部模块声明（如实现需要保留兼容路径，可保留薄转发但不得含网络/文件调用）。

**约束**

- 不新增 crate 依赖；不改变网络参数（字体 60s/64 MiB、书源 15s/10 MiB、封面 15s/2 MiB、代理/取消/重试策略保持一致）。
- 不改变错误文案、超时、缓存路径、缓存 key、缓存统计、封面 LRU/Missing TTL、下载并发控制和 Slint 回调签名。
- 生产 `bindings` 不直接 `use xy_reader_net`、`std::fs`、`std::net`，不构造 `NetHttpFetcher`/`NetClient`/`File`；测试文件 `*_tests.rs` 另行排除于门禁扫描。

**验收**

- `rg 'xy_reader_net|NetHttpFetcher|NetClient|std::fs|std::net|File::|OpenOptions' apps/reader-desktop/src/bindings --glob '*.rs' --glob '!*_tests.rs'` 无命中。
- 桌面壳测试覆盖：字体下载/导入失败与成功路径、封面本地/远程缓存/失效/清理、书源 URL/文件/粘贴输入；本次未实际跑到的 GUI 场景在 `XY-IMPL-105` 写未验项。
- `cargo fmt --all -- --check`、目标 crate/桌面测试及 GitHub CI 通过；`engine_gate` 新规则通过。

### 3.3 WP3：ADR 与现行规范同步（P0，先于代码）

| 文档 | 目标版本 | 具体修改 |
|---|---|---|
| `docs/adr/XY-ADR-0023_架构边界与规范例外确认_v1.0.md` | 新建 | 记录 §2.3 的决策；引用 `XY-ADR-0022` 与 `XY-ADR-0017`（browser-assist sidecar 例外）；写明不改变 UI/接口契约 |
| `docs/design/XY-ARCH-007_目录组织与模块划分规范_v2.2.md` | v2.2（v2.1 归档） | ① `ARCH-PLAT-001` 覆盖 `cfg!`、`cfg(windows)` 等非 platform 源码分支；说明 Cargo `[target.'cfg(...)']` 第三方依赖例外；② 新增 `ARCH-BINDER-001`（H）：生产 `src/bindings/**` 不直接网络/文件 I/O，检查方式 `engine_gate` G11；③ 补 composition 服务落位与 `apps/browser-assist` 例外说明 |
| `docs/design/XY-ARCH-008_多平台UI架构规范_v1.2.md` | v1.2（v1.1 归档） | ① 修正第 2.1 节：桌面侧栏 4 项 + 顶栏账户菜单，窄屏底部 5 项，72px 仅桌面侧栏；与 `XY-DESIGN-005` 对齐；② 明确根壳可保留静态路由→标题/页顶偏移展示映射（`UI-STATE-001` 的根壳边界）；③ 明确 `UI-TOKEN-001` 只限制实际颜色/`font-size` 渲染属性，Binder 投影默认值和系统字体预览属已登记例外 |
| `docs/engineering/XY-ENG-001_代码与命名规范_v2.1.md` | v2.1（v2.0 归档） | 明确 `CODE-ERR-001` 的 `#![allow(dead_code)]` 禁止范围仅生产源码；`tests/support`、`test_support` 与 `*_tests.rs` 测试支撑可保留并有说明；不放宽生产代码检查 |
| `docs/engineering/XY-ENG-002_架构门禁与CI检查规范_v2.1.md` | v2.1（v2.0 归档） | 更新 G4 说明（识别 `cfg!`/`cfg(windows)`，Cargo target 表不在 G4）；登记 G11 `ARCH-BINDER-001`；确认 `engine_gate v2.1`、`doc_gate v1.1`、CI `--locked` 命令；不重复声明规则正文 |

**文档同步要求**

- 旧版本用 `git mv` 移入 `docs/archive/design/` 或 `docs/archive/engineering/`，并在 `docs/archive/README.md` 追加登记；
- 更新 `00-项目文档总索引.md` 的版本号与链接、`tools/doc_gate.py` 的 `ACTIVE_DOCS` 文件名；
- `XY-DESIGN-005`、`XY-DESIGN-006`、`XY-SPEC-003` 不改；如实现发现需要新增公开接口，停止代码改动并先走契约升版；
- `XY-ARCH-013` 仅在平台新增函数被其公开契约引用时追加一条落位注记，不改变 sidecar 边界。

### 3.4 WP4：门禁与 CI 修正（P1）

#### 3.4.1 `.github/workflows/ci.yml`

按 `XY-ENG-002` 补齐：

- 根 workspace：`cargo test --workspace --locked`
- 桌面壳：`cargo build --locked`、`cargo test --locked --no-fail-fast`
- `xy-doctor`：`cargo build -p xy-doctor --locked`、`cargo test -p xy-doctor --locked`
- `cargo fmt` 不加 `--locked`；其他已有门禁/夹具/基准步骤保持。

#### 3.4.2 `tools/engine_gate.py`（拟升 v2.1）

- G4 扩展为识别非 platform 源码中的 `cfg!(target_os = ...)`、`cfg!(windows|macos|android|unix)`、`#[cfg(windows|...)]` 等平台条件（排除 `crates/xy-reader-platform/**`、`apps/browser-assist/**` 的 Windows sidecar 例外；Cargo `[target.'cfg(...)']` 表不纳入 G4）。
- 新增 G11 `ARCH-BINDER-001`：扫描 `apps/reader-desktop/src/bindings/**/*.rs` 生产文件（排除 `*_tests.rs`），命中 `xy_reader_net`、`NetHttpFetcher`、`NetClient`、`std::fs`、`std::net`、`File::`、`OpenOptions` 即 error；错误信息给出文件和行号。
- 不改变既有依赖矩阵、members、旧 `xy-*`、禁用文件名、壳层边界和规模告警逻辑；`errors_count` 仍只由硬错误决定。
- 本地用本次实际文件运行验证，并输出 JSON 到 `docs/test/evidence/arch-boundary-20270101/engine_gate.json`。

#### 3.4.3 `tools/doc_gate.py`（拟升 v1.1）

- 维持核心 8 份规范 + 总览的完整检查；
- 新增 `CURRENT_EXTRA_DOCS`（来自总索引“补充现行文档”）：`XY-ARCH-010`、`XY-ARCH-011`、`XY-ARCH-013`、`XY-SPEC-002`、`XY-SPEC-005`、`XY-SPEC-006`、`XY-SPEC-007`、`XY-COMPAT-001`、`XY-ADR-0000`；对这些文档做相对链接可解析和规则编号唯一性检查，不对长文档正文跑旧标记告警；
- 更新 `ACTIVE_DOCS` 为 WP3 新版本文件名；`doc_gate` 输出新增 `checked_docs` 统计口径说明；证据写入同一目录的 `doc_gate.json`。

#### 3.4.4 `tools/ui_gate.py`

- 本次不修改扫描范围和阈值：继续检查桌面 `ui/**` 硬编码颜色/字号与 `let _ =`、`#![allow(dead_code)]` 等既有硬检查；
- 不把测试支撑的 `#![allow(dead_code)]` 或 `page-font-size` 默认值纳入 error，按 WP3 的规范例外处理；如后续要扩范围，另立任务。

### 3.5 WP5：实施记录、证据与索引收口（P1）

- 新建 `docs/engineering/XY-IMPL-105_架构边界与文档门禁修复实施记录_v1.0.md`（编号接续 `XY-IMPL-104`），至少包含：
  - 范围、commit、改动文件列表；
  - 三条命令的结果：`python3 tools/engine_gate.py`、`python3 tools/ui_gate.py`、`python3 tools/doc_gate.py`；
  - 格式化/目标 crate 测试/桌面壳测试/CI run 结果；
  - 证据路径 `docs/test/evidence/arch-boundary-20270101/`；
  - 未验项与偏差（未实际运行的 GUI/真机/全量测试必须写未验，不写“已通过”）。
- 更新 `00-项目文档总索引.md`：加入本计划入口，完成后替换为 `XY-IMPL-105` 摘要并移除完成计划入口；若按新体系归档本计划，在 `docs/archive/README.md` 登记。
- 不修改历史 `XY-IMPL-104`、旧门禁证据、旧规范归档正文。

---

## 4. 执行顺序

| 步骤 | 内容 | 前置条件 | 完成标志 |
|---|---|---|---|
| 1 | 新建并接受 `XY-ADR-0023` | 项目负责人确认本计划 | ADR 登记到 ADR 索引且状态为已接受 |
| 2 | 更新 4 份现行规范并归档旧版，更新 `doc_gate`/索引 | 步骤 1 | `doc_gate` 无错误，新版本链接可达 |
| 3 | WP1 平台能力下沉 | 步骤 2 | 桌面壳无平台 `cfg!`，平台/桌面测试通过 |
| 4 | WP2 Binder I/O 迁移 | 步骤 3 | Binder 生产代码无网络/文件 I/O，调用链测试通过 |
| 5 | WP4 门禁与 CI 修正 | 步骤 2、3、4 的代码落位 | `engine_gate`/`doc_gate` 新规则通过，CI `--locked` 运行 |
| 6 | WP5 证据、实现记录、索引收口 | 步骤 5 | 新证据与 `XY-IMPL-105` 落盘，所有未验项如实登记 |

---

## 5. 验证计划

### 5.1 本地必须执行

```bash
python3 tools/engine_gate.py
python3 tools/ui_gate.py
python3 tools/doc_gate.py
cargo fmt --all -- --check
cd apps/reader-desktop && cargo fmt -- --check
```

定向检查：

```bash
rg 'cfg!\(|target_os|cfg\(windows' apps/reader-desktop/src --glob '*.rs'
rg 'xy_reader_net|NetHttpFetcher|NetClient|std::fs|std::net|File::|OpenOptions' \
  apps/reader-desktop/src/bindings --glob '*.rs' --glob '!*_tests.rs'
```

### 5.2 测试与 CI

- 平台能力改动：`cargo test -p xy-reader-platform --locked`（或平台 crate 的定向测试）。
- Binder 迁移：优先跑桌面壳相关单测/`cargo check`；完整根 workspace 测试、独立桌面壳 build/test、`xy-doctor` 由推送后的 GitHub Actions 运行并记录 run 号。
- 若本地内存不足以完成完整 workspace 链接，不得将未完成写成通过；以实际执行的命令和 CI 结果分层记录。
- 完成后还需在 Linux 桌面实机或现有可运行环境对字体/封面/书源导入做至少一次冒烟验证；未验证的 Windows 真机和 GUI 场景列为未验项。

### 5.3 完成定义

- `engine_gate`：0 error；`ui_gate`：0 error；`doc_gate`：0 error；
- 生产 Binder 无网络/受禁文件 I/O；桌面壳无运行期平台 `cfg!`/`cfg(windows)`；
- 4 份规范新版本生效，旧版归档登记，`XY-ADR-0023` 已登记；
- CI 已用 `--locked` 运行并成功，或明确记录未运行原因；
- `XY-IMPL-105`、证据、索引与未验项齐全。

---

## 6. 风险与回滚

| 风险 | 缓解 |
|---|---|
| 迁移 `font_tasks`/`shelf_covers` 改变网络超时、缓存路径或错误文案 | 保留常量与错误分类，逐函数搬移，先补/复用测试再迁移；按 WP 分开提交便于回滚 |
| 封面解码迁入 composition 后 Slint 图像构造线程/类型出错 | 保持“后台解码为 RGBA，UI 线程包装 `slint::Image`”的现有线程模型；搬迁后跑 cover_decode/cover_surface 测试并做 GUI 冒烟 |
| 平台能力函数新增后影响 `xy-reader-platform` 公开 API 或依赖检查 | 只新增函数不删除现有接口；检查 `engine_gate` 依赖矩阵和平台 crate 单测 |
| `engine_gate` 新规则误伤测试/Windows sidecar | G11 排除 `*_tests.rs`，G4 显式保留 `crates/xy-reader-platform/**`、`apps/browser-assist/**` 例外，并在规则正文登记理由 |
| `doc_gate` 新版本文件名与旧文件归档不同步导致链接失败 | WP3 与 `doc_gate` 文件清单同一提交更新；先跑 `doc_gate` 再提交 |
| 规模告警被误当作任务阻塞 | 明确 P-08 本次不处理；只记录现状，不提高或降低现有 W/review 阈值 |

---

## 7. 本次文档建立记录

- 2027-01-01：新建本计划 `v1.0`，仅记录方案、判定、执行顺序和验收；**未修改代码、规范正文、门禁脚本、CI 或历史记录**。
- 同步登记：`00-项目文档总索引.md` 增加本计划入口。实施前如发现规范版本或文件已变化，先复核最新工作区再执行。
