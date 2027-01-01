# XY-ADR-0023：架构边界与规范例外确认

| 项目 | 内容 |
|---|---|
| 编号 | XY-ADR-0023 |
| 日期 | 2027-01-01 |
| 状态 | 已接受 |
| 决策者 | 项目负责人 |
| 关联文档 | `XY-PLAN-037`、`XY-ARCH-007 v2.2`、`XY-ARCH-008 v1.2`、`XY-ENG-001 v2.1`、`XY-ENG-002 v2.1`、`XY-IMPL-105` |

## 背景

`XY-ADR-0022` 建立文档分层、规则编号与门禁约束后，按新文档体系复核当前代码与规范，发现几类边界不一致：

1. 桌面壳源码仍直接写平台条件：`bindings/storage_settings.rs` 的 `cfg!(target_os = "windows")` 与 `composition/browser_assist.rs` 的 `cfg!(windows)`，与 `ARCH-PLAT-001`“平台分支只能出现在 `xy-reader-platform`”冲突；
2. Binder 直接做网络或文件 I/O：`bindings/font_tasks.rs`、`bindings/shelf_covers.rs`、`bindings/source_import.rs` 含 `std::fs`、`xy_reader_net`、`NetHttpFetcher`、`File` 等，与 `XY-ARCH-007 §4.2`“Binder 不直接写 SQL/网络”不一致；`bindings/network_settings.rs` 还直接构造 `xy_reader_net::ProxyPolicy`；
3. `XY-ARCH-008 v1.1 §2.1` 写成“桌面端主导航固定五项”且笼统写“桌面左侧/窄屏底部导航宽度统一为 72px”，与实际实现和 `XY-DESIGN-005` 不符：桌面侧栏为 4 个阅读目的地 + 顶栏账户菜单，窄屏底部为 5 项，72px 只指桌面侧栏；
4. `XY-ENG-002 v2.0` 要求 CI 使用 `--locked`，但 `.github/workflows/ci.yml` 多处未加；`engine_gate` G4 只匹配部分 `cfg(target_os)` 字面量，漏掉 `cfg!`、`cfg(windows)` 等写法，也没有阻断 Binder 直接 I/O 的规则；`doc_gate` 仅覆盖 8 份核心规范，未检查已列入索引的补充现行文档；
5. 现有合理实现需要明确例外：`apps/browser-assist` 作为 Windows sidecar 保留平台 `cfg`；第三方 Cargo `[target.'cfg(...)']` 依赖表属于构建期依赖选择，不作为源码平台分支；`app.slint` 根壳静态路由标题与页顶偏移、`page-font-size: 17px` 默认回退和系统字体预览的 `font-family: ""` 属于展示默认值例外；测试支撑模块的 `#![allow(dead_code)]` 不属于生产源码。

## 备选方案

| 方案 | 说明 | 优点 | 缺点 |
|---|---|---|---|
| A 保持现状，只记录差异 | 不修改代码和门禁，把差异写进说明 | 改动最小 | 边界继续被绕过，后续新增代码会继续把 I/O 和平台判断放进 Binder/壳层；CI 与规范脱节 |
| B 放宽规范以匹配现状 | 删除平台隔离与 Binder I/O 约束 | 文档与现状一致 | 失去共享层与壳层边界，平台适配和网络/文件 I/O 继续散落，后续跨平台成本更高 |
| C 规范升级 + 分层修复 + 门禁补齐（采用） | 新建本 ADR；平台能力下沉到 `xy-reader-platform`，Binder I/O 迁移到 `composition`，补齐规则、门禁和 `--locked` CI | 保留架构边界，实现与规范一致，门禁可复核 | 需要一次小范围模块迁移和规范升版；短期待验证范围增大 |

## 决策

采用方案 C：

1. **平台能力下沉**：`xy-reader-platform` 新增 `storage_location_change_supported()` 与 `webview2_runtime_supported()`，桌面壳通过 `composition` 调用；`apps/reader-desktop` 源码不再直接写平台 `cfg`；`bindings` 只消费组合根暴露的能力；
2. **Binder I/O 迁移**：字体下载/导入、封面探测/下载/缓存写盘、书源导入输入读取/网络抓取、网络代理策略应用统一迁入 `apps/reader-desktop/src/composition/`；Binder 保留 UI 状态、代次取消、事件投影与调度包装，网络参数、缓存路径、缓存键、LRU、超时、错误文案和回调签名保持不变；
3. **规范同步**：
   - `XY-ARCH-007` 升版 v2.2：`ARCH-PLAT-001` 覆盖 `cfg!`/`cfg(windows)` 等源码平台条件；登记 `apps/browser-assist` 与 Cargo target 表例外；新增 `ARCH-BINDER-001`（H，`engine_gate` G11）；
   - `XY-ARCH-008` 升版 v1.2：明确桌面侧栏 4 项 + 顶栏账户菜单、窄屏底部 5 项、72px 仅桌面侧栏；明确根壳静态路由标题/页顶偏移和 `UI-TOKEN-001` 的展示默认值例外；
   - `XY-ENG-001` 升版 v2.1：澄清 `CODE-ERR-001` 的 `#![allow(dead_code)]` 只允许出现在测试支撑/测试夹具，生产源码仍禁止；
   - `XY-ENG-002` 升版 v2.1：登记 `engine_gate v2.1`（G4 扩展、G11 新增）、`doc_gate v1.1`（覆盖补充现行文档）与 CI `--locked`；
   - 上述规范旧版移入 `docs/archive/` 并登记；`XY-DESIGN-005/006`、`XY-SPEC-003`、`app.slint` 路由标题映射、token 默认值、Cargo target 依赖和规模告警阈值均不因本次决策改变；
4. **门禁与 CI 同步**：`engine_gate` G4 识别 `cfg!(target_os=...)`、`cfg!(windows/macos/android/unix)`、`#[cfg(...)]` 平台形式，排除 `crates/xy-reader-platform/**` 与 `apps/browser-assist/**`，Cargo target 表不纳入 G4；新增 G11 扫描 `apps/reader-desktop/src/bindings/**/*.rs` 生产文件，禁止直接网络/文件 I/O 依赖；`doc_gate` 增加补充现行文档链接和规则编号检查；CI 根/桌面/`xy-doctor` 构建与测试命令补 `--locked`（`cargo fmt` 不加）；
5. **验收与记录**：新增 `XY-IMPL-105` 实施记录与 `docs/test/evidence/arch-boundary-20270101/` 门禁 JSON 证据；修复完成后运行格式检查、定向测试与门禁，未运行项如实列出，不写成通过。

## 理由

1. 平台判断集中在 `xy-reader-platform`，可保证桌面壳、`xy-doctor` 和共享 crate 不各自维护平台分支；`cfg!` 与 `#[cfg(windows)]` 只是不同语法，不应成为门禁漏洞；
2. Binder 的职责是 Slint 投影与意图转发；把网络/文件 I/O 下沉到 composition 后，Binder 仍保留原有 UI 状态机与事件编排，不改变用户可见行为和回调契约；
3. 文档必须描述真实结构：桌面 72px 侧栏是 4 项图标轨，窄屏底部才是 5 项；根壳 `app.slint` 的静态路由标题与页顶偏移、字号默认回退和系统字体预览是展示层必要默认值，不应被业务状态规则误伤；
4. `--locked` 与门禁扩展可在 CI 中机械复核，避免规范、脚本和实际工作流再次漂移；规模阈值仍保持告警，不在本次收紧。

## 后果

- 正向：架构边界成为可执行门禁；桌面壳不再直接写平台 `cfg`；Binder 不再直接触网/读盘；CI 锁文件一致性可检查；补充现行文档也进入 `doc_gate`；
- 成本：桌面壳新增若干 composition 模块，`shelf_covers.rs`/`font_tasks.rs`/`source_import.rs` 的测试需同步调整导入路径；本地编译与测试时间增加；
- 未决/后续：本 ADR 不改变 UI 布局、Route/Overlay、`XY-SPEC-003`、token 默认值、Cargo target 依赖或规模告警阈值；完整 workspace 测试与 GitHub Actions 结果以实际运行记录为准，未运行前不得宣称通过。

## 修订记录

| 日期 | 说明 |
|---|---|
| 2027-01-01 | 初版，随 `XY-PLAN-037` WP1–WP5 实施生效。 |
