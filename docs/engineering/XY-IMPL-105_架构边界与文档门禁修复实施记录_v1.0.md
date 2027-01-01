# XY-IMPL-105：架构边界与文档门禁修复实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-105 |
| 日期 | 2027-01-01 |
| 状态 | 已实施（本地门禁、格式与定向构建检查通过；GitHub Actions CI 通过） |
| 关联 | `XY-PLAN-037`、`XY-ADR-0023`、`XY-ARCH-007 v2.2`、`XY-ARCH-008 v1.2`、`XY-ENG-001 v2.1`、`XY-ENG-002 v2.1` |
| 基线 | 分支 `task/adr0020-search-session-20261231`，实施前 HEAD `a9bc920`（计划提交） |
| 实现提交 | `c36790b`（`refactor(arch): sink platform capabilities and binder io into composition`） |

## 1. 范围

按 `XY-PLAN-037` 完成 WP1–WP4，并落盘本实施记录与 WP5 索引收口：

- WP1：把桌面壳直接写的平台条件判断下沉到 `xy-reader-platform` 能力接口；
- WP2：把 Binder 中字体、封面、书源导入输入的网络/文件 I/O 迁移到 `composition`；
- WP3：新建 `XY-ADR-0023`，升版并归档 `XY-ARCH-007/008`、`XY-ENG-001/002` 四份现行规范；
- WP4：`engine_gate v2.1`（G4 扩展 + G11）、`doc_gate v1.1`、CI 补 `--locked`；
- WP5：门禁 JSON 证据、本实施记录、计划归档与总索引收口。

不包含：UI 布局/视觉参数、Route/Overlay、`XY-SPEC-003` 公开契约、`app.slint` 路由标题映射、token 默认值、Cargo target 依赖表、规模告警阈值、历史实现记录/旧证据/旧归档正文。

## 2. 改动

### 2.1 WP1 平台能力下沉

- `crates/xy-reader-platform/src/paths.rs` 新增 `storage_location_change_supported()`；新增 `paths_tests.rs` 覆盖 Windows/非 Windows 目标判断；
- `crates/xy-reader-platform/src/browser/assist.rs` 新增 `webview2_runtime_supported()`，并在 `browser/assist/tests.rs` 补测试；`lib.rs` 导出新能力；
- `apps/reader-desktop/src/composition/storage_location.rs` 新增 `change_supported()` 转发平台能力，`bindings/storage_settings.rs` 改经 composition 调用，移除 `cfg!(target_os = "windows")`；
- `apps/reader-desktop/src/composition/browser_assist.rs` 改调用 `webview2_runtime_supported()`，移除 `cfg!(windows)`。

### 2.2 WP2 Binder I/O 迁移

- 新增 `composition/font_transport.rs`：承载字体下载/镜像回退/许可证读取/字体字节读取与网络参数；`bindings/font_tasks.rs` 仅保留进度/结果 `FontEvent`、失败文案与 provider 安装编排；`bindings/fonts_live_tests.rs` 改调 composition 接口；
- 新增 `composition/cover_jobs.rs`：承载远程封面探测/抓取/原子写入/损坏清理、缓存元数据登记、解码与降采样；`bindings/cover_decode.rs` 以 `git mv` 迁至 `composition/cover_decode.rs`；`bindings/shelf_covers.rs` 保留 `CoverEntry`/缓存投影/`cover_version_key`，`bindings/cover_surface.rs` 改为从 composition 调用 `prepare_cover_job`；`bindings/shelf_covers_tests.rs` 同步导入路径；
- 新增 `composition/source_import_input.rs`：承载 URL/本地路径/`file://` 判断、15s/10MiB 限长读取、代理注入与错误文案；`bindings/source_import.rs` 仅保留导入状态、代次取消与回调编排；
- `composition/network_bootstrap.rs` 导出 `apply_proxy_policy`，`bindings/network_settings.rs` 改经 composition 应用代理策略，不再直接引用 `xy_reader_net::ProxyPolicy`；
- `composition/mod.rs` 声明新模块；`bindings/mod.rs` 移除已迁出的 `cover_decode` 声明。网络超时、大小上限、缓存路径/键、LRU、重试与回调签名保持原值。

### 2.3 WP3 决策与规范

- 新建 `docs/adr/XY-ADR-0023_架构边界与规范例外确认_v1.0.md`，状态“已接受”；在 `XY-ADR-0000 v2.0` 登记；
- 归档旧版并新建现行规范：
  - `XY-ARCH-007 v2.2`：`ARCH-PLAT-001` 覆盖 `cfg!`/平台名称条件；登记 `browser-assist` 与 Cargo target 表例外；新增 `ARCH-BINDER-001`（H，G11）；
  - `XY-ARCH-008 v1.2`：修正桌面 4 项 + 顶栏账户菜单/窄屏 5 项与 72px 范围；明确根壳静态路由标题/页顶偏移、`page-font-size: 17px` 默认回退与 `font-family: ""` 系统字体预览例外；补 Binder I/O 经 composition；
  - `XY-ENG-001 v2.1`：澄清 `CODE-ERR-001` 的 `#![allow(dead_code)]` 仅限测试支撑/夹具，生产源码仍禁止；补分层与 `--locked`；
  - `XY-ENG-002 v2.1`：登记 `engine_gate v2.1`（G4 扩展、G11）、`doc_gate v1.1`、CI `--locked`；
- 更新 `docs/archive/README.md`、`00-项目文档总索引.md`、`docs/guide/XY-OVERVIEW-001...v2.0.md` 的版本、链接与归档登记。

### 2.4 WP4 门禁与 CI

- `tools/engine_gate.py v2.1`：G4 扩展识别 `cfg!`/`cfg(...)` 中的平台条件（忽略字符串内容）；新增 G11 扫描 `apps/reader-desktop/src/bindings/**/*.rs` 生产文件（排除 `*_tests.rs`）禁止 `xy_reader_net`、`NetHttpFetcher`、`NetClient`、`std::fs`、`std::net`、`File::`、`OpenOptions`；JSON 增加 `binder_io` 字段；
- `tools/doc_gate.py v1.1`：`ACTIVE_DOCS` 更新为新版文件名；新增补充现行文档 `ARCH-010/011/013`、`SPEC-002/005/006/007`、`COMPAT-001`、`ADR-0000` 的存在性、相对链接与规则编号检查；输出 `supplementary_docs`/`checked_docs`；
- `.github/workflows/ci.yml`：根 workspace `cargo test --workspace --locked`；桌面 `cargo build --locked`、`cargo test --locked --no-fail-fast`；`xy-doctor` 的 build/test 补 `--locked`；`cargo fmt` 不加 `--locked`。

### 2.5 提交文件清单

- 门禁/CI/规范/证据：`.github/workflows/ci.yml`、`tools/engine_gate.py`、`tools/doc_gate.py`、`00-项目文档总索引.md`、`docs/guide/XY-OVERVIEW-001_项目总览_架构流程与文档地图_v2.0.md`、`docs/archive/README.md`、`docs/adr/XY-ADR-0000_ADR模板与决策索引_v2.0.md`、`docs/adr/XY-ADR-0023_架构边界与规范例外确认_v1.0.md`、`docs/design/XY-ARCH-007_目录组织与模块划分规范_v2.2.md`、`docs/design/XY-ARCH-008_多平台UI架构规范_v1.2.md`、`docs/engineering/XY-ENG-001_代码与命名规范_v2.1.md`、`docs/engineering/XY-ENG-002_架构门禁与CI检查规范_v2.1.md`、四个归档旧版文件、`docs/test/evidence/arch-boundary-20270101/{engine_gate,ui_gate,doc_gate}.json`；
- 平台 crate：`crates/xy-reader-platform/src/{lib.rs,paths.rs,paths_tests.rs,browser/assist.rs,browser/assist/tests.rs}`；
- 桌面壳：`apps/reader-desktop/src/composition/{mod.rs,font_transport.rs,cover_jobs.rs,cover_decode.rs,source_import_input.rs,storage_location.rs,browser_assist.rs,network_bootstrap.rs}`、`apps/reader-desktop/src/bindings/{mod.rs,font_tasks.rs,fonts_live_tests.rs,shelf_covers.rs,shelf_covers_tests.rs,cover_surface.rs,source_import.rs,network_settings.rs,storage_settings.rs}`。

## 3. 验证

### 3.1 本地命令与结果（2027-01-01）

| 命令 | 结果 |
|---|---|
| `python3 tools/engine_gate.py --json` | `v2.1`：`errors_count=0`、`warnings_count=11`（均为既有 `SIZE-RS-001` 行数告警/评审）；`binder_io.checked_files=75`、`binder_io.errors_count=0` |
| `python3 tools/ui_gate.py --json` | `v2.0`：`app.slint=760`，`errors_count=0`、`warnings_count=2`（`BookshelfPage.slint` 881、`ReaderPage.slint` 1604 既有规模告警） |
| `python3 tools/doc_gate.py --json` | `v1.1`：`active_docs=8`、`supplementary_docs=9`、`checked_docs=18`、`checked_links=45`、`declared_rules=18`，`errors_count=0`、`warnings_count=0` |
| `cargo fmt --all -- --check`（仓库根） | 通过 |
| `cd apps/reader-desktop && cargo fmt -- --check` | 通过 |
| `cargo test -p xy-reader-platform --locked` | 通过：单测 38 passed；集成 `tests/fonts.rs` 8 passed（含新增平台能力测试） |
| `cd apps/reader-desktop && cargo check --locked` | 通过（既有 dead_code/lifetime 等警告，另见 §4） |
| `cd apps/reader-desktop && cargo check --tests --locked` | 通过（7 条警告；测试代码类型检查完成，未链接测试二进制） |
| `python3 -m py_compile tools/engine_gate.py tools/ui_gate.py tools/doc_gate.py` | 通过 |
| `git diff --check` | 通过 |
| `rg 'cfg!\\(|target_os|cfg\\(windows' apps/reader-desktop/src --glob '*.rs'` | 无命中 |
| `rg 'xy_reader_net|NetHttpFetcher|NetClient|std::fs|std::net|File::|OpenOptions' apps/reader-desktop/src/bindings --glob '*.rs' --glob '!*_tests.rs'` | 无命中 |
| GitHub Actions `ci`（run `53140452560`，commit `9135e5d`，job `fmt-test-gates`） | `success`：根 workspace fmt/test（含 `xy-doctor` 成员）、桌面壳 fmt/build/test、`xy-doctor` fmt/build/test、UI/引擎/文档门禁、夹具与基准冒烟步骤均通过 |

门禁 JSON 证据：`docs/test/evidence/arch-boundary-20270101/engine_gate.json`、`ui_gate.json`、`doc_gate.json`。

### 3.2 未验项与偏差

- **本地桌面完整测试受环境限制**：本地执行 `cd apps/reader-desktop && cargo test --locked --no-fail-fast` 时，测试二进制链接阶段被系统 `SIGKILL`（内存不足）中断，未取得本地测试结果；已用 `cargo check --tests --locked` 验证测试代码可编译。随后推送后 GitHub Actions run `53140452560`（commit `9135e5d`，job `fmt-test-gates`）执行桌面 `cargo test --locked --no-fail-fast` 成功，作为托管 CI 结果记录，不把本地 SIGKILL 写成通过；
- **根 workspace 本地完整测试未运行**：改动仅涉及平台 crate（已本地单测）与桌面壳；`cargo test --workspace --locked` 已在 GitHub Actions 上述 run 中执行通过；
- **GUI/真机未验**：本批不改 UI 布局/视觉，未启动桌面 GUI 或 Windows 真机复测；
- **编译警告**：桌面 `cargo check --tests --locked` 仍有既有的 `dead_code`/`mismatched_lifetime_syntaxes` 警告，以及迁移后 `CoverJobResult.abs_path/relative_path` 暂未被 Binder 读取的警告；不影响门禁硬错误，后续清理不改变本批结果；
- **`XY-PLAN-037` 归档口径**：计划正文按归档规则不改写，状态字段保留原文；完成状态以本实施记录和索引为准。

## 4. 回退方式

代码与门禁改动均在提交 `c36790b`：如需回退，恢复该提交涉及的桌面壳 `bindings`/`composition`、平台 crate 与 `tools/{engine_gate,doc_gate}.py`、`.github/workflows/ci.yml`，再把四份现行规范链接切回归档旧版并恢复旧规范文件即可；无数据迁移或数据库 schema 变化。
