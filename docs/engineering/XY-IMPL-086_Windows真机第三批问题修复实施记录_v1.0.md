# XY-IMPL-086：Windows 真机第三批问题（WIN-017～WIN-025）修复实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-086 |
| 日期 | 2026-12-30 |
| 对应方案 | [`XY-PLAN-029`](../plan/XY-PLAN-029_Windows真机第三批问题修复方案_v1.0.md) |
| 基线 | `task/remove-legacy-text-engine-20261230`，基线提交 `10dfb21` |
| 状态 | 已实现并完成 Linux 侧编译/单测 ·待 `build-win-003` Windows 真机复核 |

## 1. 实施摘要

- **规则（WIN-017）**：扩展 CSS 索引伪类 `:eq/:gt/:lt/:first/:last`、`:containsOwn`/`:matchesWholeOwnText`；裸 JS 自动识别；`||` 允许 CSS + JS 兜底混用。对用户 711 条样本（686 文本/25 非文本，436 条文本+启用发现+exploreUrl 非空）诊断：Search 可编译 685/711，余下为真实不支持的字段/连接符/URL 参数；不伪造解析成功。
- **WebView（WIN-018）**：`install_component_bundle` 支持官方 zip 解压安装 exe+DLL；sidecar 输出增加 `user_agent`（协议 `#[serde(default)]` 兼容旧组件）；`NetClient` 记录挑战求解 origin UA，成功重放与同域请求附带求解 Cookie 并采用 WebView UA；`windows_host.rs` 读取 `navigator.userAgent`。
- **异步与性能（WIN-019/021/024）**：发现页分类/书单/刷新/加载更多全部后台线程执行，代次作废旧结果；发现书单每页 20；发现源列表首屏 36 条并可加载更多；桌面源引擎并发 32、每主机请求 32、编译缓存 1024、默认超时 15s；搜索单源超时 ≤8s、总超时 15s，流式批次继续边搜边显示；搜索/发现 UI 主线程不再同步网络。
- **UI（WIN-020/022/023/024/025）**：发现分类区固定单行多胶囊+右侧 `⌄` 展开按钮，悬浮面板随行数增高、最多 5 行后滚动、默认选中首个分类；发现左栏源卡显示名称/分组/类型两行文字，筛选掉无 exploreUrl/非文本源；订阅页宽屏删除页内重复“订阅”大标题；搜索路由隐藏全局顶栏与页内大空态，由搜索页自带返回/标题/精确搜索/分组按钮；发现页右上改为独立三点 `⋯` 图标按钮；`PaperIcon` 不支持的 `▾` 替换为已支持的 `⌄`。

## 2. 主要文件

- 规则：`crates/xy-reader-rule/src/{exec/css.rs,ir/compile.rs,ir/compile/compile_parts.rs,ir/compile/connectors.rs}`。
- 搜索/引擎：`crates/xy-reader-source/src/search_batch.rs`、`crates/xy-reader-source/examples/s7_source_bench/*`、`crates/xy-reader-app/src/test_support/native_source/discovery.rs`、`apps/reader-desktop/src/composition/native_source/{mod.rs,discovery.rs}`。
- WebView：`crates/xy-reader-model/src/ports/challenge.rs`、`crates/xy-reader-net/src/{challenge_solve.rs,client.rs}`、`crates/xy-reader-net/tests/challenge_assist.rs`、`crates/xy-reader-platform/{Cargo.toml,src/browser/{assist.rs,assist_control.rs,mod.rs}}`、`apps/browser-assist/src/{protocol.rs,main.rs,windows_host.rs}`、`apps/reader-desktop/src/composition/browser_assist.rs`。
- 发现/应用层：`crates/xy-reader-store/src/explore/repository.rs`、`crates/xy-reader-app/src/{assemble.rs,features/explore/feature.rs,features/explore/feature/refresh.rs}`、`crates/xy-reader-app/tests/o_explore.rs`、`apps/reader-desktop/src/{async_tasks.rs,bindings/explore.rs}`。
- UI：`apps/reader-desktop/ui/{app.slint,pages/DiscoverPage.slint,pages/SearchPage.slint,components/DiscoverPanels.slint,explore_ui.slint,routes/DiscoverRoute.slint,routes/SubscriptionWorkspace.slint}`。

## 3. 验证结果（Linux 云主机）

| 命令 | 结果 |
|---|---|
| `cargo test -p xy-reader-rule` | 通过（本轮规则改动前一次执行通过，改动后编译纳入桌面依赖检查） |
| `cargo check -p xy-reader-source --all-targets` / `cargo check -p xy-reader-net -p xy-reader-platform` | 通过（本轮实现期间执行） |
| `cargo test -p xy-reader-app --test o_explore` | 6 passed / 0 failed（断言按每页 20 本、无 exploreUrl 不入发现列表更新） |
| 桌面 `cargo check --bins`（含 Slint 编译） | 通过，0 error（仅既有 dead_code 告警） |
| `browser-assist cargo check --all-targets`（Linux host） | 通过 |
| `cargo fmt --all`（根/桌面/组件）与 `git diff --check` | 通过 |

说明：3.9 GiB 云主机未运行桌面完整测试；Windows 目标编译由 GitHub Actions 完成，真机复核见 §4。

## 4. Windows 构建与真机复验

### 4.1 构建成功（2026-12-31）

- 提交 `a7cf872`（fix(windows): WIN-017~025 书源规则/WebView/发现分类与后台加载/搜索性能修复），标签 `build-win-003`。
- GitHub `windows-build` run `52791474112`：**Success**，产物已同步至预发布 `windows-build-latest`：
  - `xingyue-reader-desktop.exe`：51,140,096 B，SHA-256 `d3cf07d08cb89cc22e87f908c07ba3f3cd4bd0b67a6cc886f0fa1bc1747aca39`；
  - `xingyue-browser-assist-windows.zip`：304,369 B，SHA-256 `72ddd61a80006b6657f67c09d17ed5915969eb29153374b6d25fdcbbb1c2e737`，内含 `browser-assist.exe`（481,792 B）与 `WebView2Loader.dll`（160,880 B）；
  - `VERSION.txt`：`xingyue-reader-desktop 0.1.0`、`browser-assist 0.1.0`、`commit a7cf872d2b749d6a8b7a59923780de26323d2113`、`tag build-win-003`。
- 本地下载目录：`/home/user/Doubao/chats/38462004644105474/win-build/build-win-003/`，已用 `sha256sum` 与 `SHA256.txt` 逐项核对一致并核对 zip 内含两个文件。
- CI `#93`（run `52791460590`）首次失败：`xy-reader-net/tests/challenge_assist.rs` 构造 `ChallengePage` 缺少新增 `user_agent` 字段；已补 `user_agent: "TestWebView/1.0"` 并本地 `cargo test -p xy-reader-net --test challenge_assist` 3 passed、`cargo check --workspace --all-targets` EXIT 0。
- CI `#94`（run `52794100850`，提交 `f61d223`）仍失败：本地逐 crate 复跑定位到 `xy-reader-app/tests/e3_js_compat.rs::s2_selftest_19_cases_equivalent_new_js` 的 `css_selector` 用例（`@css:.item:first-child a` 期望「剑来」实际空串）；根因新增 Jsoup `:first` 识别把标准 CSS `:first-child` 前缀误剥离成 `-child`。已为 `:first`/`:last` 增加词边界判断（后接字母/数字/`-`/`_` 时不剥离），本地 `cargo test -p xy-reader-app --test e3_js_compat` 1 passed；其余目标测试均通过（仅该 1 项失败）。

### 4.2 真机复验（待用户执行）

按 `XY-PLAN-029 §4` 清单在 Windows 真机复验：711 条书源解析/搜索、WebView 组件 zip 安装与挑战重试、发现分类单行+悬浮面板/默认第一分类、书单每页 20 本、源卡文字、订阅单标题、搜索边搜边显与 15s 收敛、发现页右上三点图标；结果回填本节与 `01_issue_register.md`。
