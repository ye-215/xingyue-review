# XY-IMPL-075：XY-PLAN-026 桌面端构建、Linux 虚拟显示实测与 CI 修复记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-075 |
| 日期 | 2026-12-30 |
| 依据 | `XY-PLAN-026 v1.0`、`XY-TEST-004`、`XY-IMPL-073/074`、`XY-SPEC-004 §8` |
| 范围 | GitHub Windows/Linux 构建产物核验、CI 工作流修复、Linux 虚拟显示下运行与界面实测、文档同步 |
| 状态 | Linux 产物与部分界面实测通过；GitHub `ci #63`（commit `49c49fc`，run `52591946789`）全流程通过；Windows 真机与其余测试项仍待执行 |

## 1. 本轮任务与提交

基线：任务分支 `task/windows-build-plan026-20261230`，起点提交 `5f961d8`（此前 `acfcadc` 已产出可用 Windows 构建）。

| 提交 | 说明 |
|---|---|
| `1bb1a46` | 新增 `XY-TEST-004` 测试清单、新增 `.github/workflows/linux-build.yml`（Linux release 构建/打包/发布） |
| `8249c87` | `ci.yml` 的 `fmt-test-gates` 增加 Linux 桌面构建系统依赖（修复 `fontconfig` 缺少 pkg-config 包） |
| `b663fdb` | `linux-build.yml` 固定 `ubuntu-22.04`（glibc 2.35）匹配本地验证机，修复 `ubuntu-latest` 产物要求 `GLIBC_2.43` 无法运行的问题 |
| `6cecd2c` | 三个工作流增加按路径触发过滤：Windows/Linux 构建仅在 `apps/reader-desktop/**`、`crates/**`、`Cargo.toml`、`Cargo.lock` 及自身 workflow 变更时触发；`ci` 仅在 Rust/Cargo/tools/自身 workflow 变更时触发；均保留 `workflow_dispatch` |
| `18a5866` | `ci.yml` 安装 `fonts-noto-cjk` 并 `fc-cache -f`（修复 Linux 默认字体解析测试无 Noto CJK 失败） |
| `9c2ca98` | 将桌面壳 8 个既有未提交改动应用 rustfmt（纯格式/导入排序）以通过 CI 桌面壳 `cargo fmt -- --check` 门禁 |
| `3c3ad2e` | 构建工作流改按需触发 + `concurrency` 取消旧运行；`ci.yml` 切 `ubuntu-22.04`（详见 `XY-IMPL-076`） |
| `5cd8149` | 修复图片资产测试：非图片字节返回 `Decode`、真实其他图片格式返回 `UnsupportedFormat`；替换为合法 1×1 PNG 夹具 |
| `dc6bfab` | `ci.yml` 桌面测试失败时把失败摘录写入 step summary 与错误注解，便于未登录查看 |
| `593ccce` | 修正搜索命中测试第二处期望偏移（`ALPHA` 字符偏移 11，非末尾 `alpha` 的 17） |
| `49c49fc` | 兼容 Ubuntu 22.04 的 Python 3.10：`engine_gate.py` 回退 `tomli`，CI 安装 `python3-tomli` |
| （文档提交） | 新增本记录并同步索引、计划、验收清单 |

> 说明：`18a5866` 仅修改 `ci.yml`，推送后只触发 `ci #57`，未再触发 windows-build/linux-build，验证了路径过滤生效。

## 2. GitHub 构建与 CI 状态

### 2.1 Windows 构建

- `windows-build #6`（run `52569107987`，commit `acfcadc`）：build/package/upload/publish 全部 success，预发布资源 `windows-build-latest` 可用。
- 后续 `#7`~`#10` 由文档/CI 提交触发，属旧触发范围过宽；已在 `6cecd2c` 加路径过滤，后续仅源码变更触发。
- **未完成**：Windows exe 未下载做 PE/哈希/版本/依赖静态检查与启动（当前 Linux 环境无 Wine/Windows）。

### 2.2 Linux 构建

- `linux-build #1`（run `52572206414`，`ubuntu-latest`）：构建/打包/上传成功，但产物 `requires GLIBC_2.43`，本地 Ubuntu 22.04（glibc 2.35）无法运行。
- `linux-build #3`（run `52574072964`，job `162673469017`，`b663fdb`，`ubuntu-22.04`）：全部步骤 success（publish 最后核实为 success）。
- 产物：`https://github.com/ye-215/xingyue-review/releases/download/linux-build-latest/xingyue-reader-desktop-linux-x86_64.tar.gz`
  - tar.gz SHA-256：`b9404d742e161e7cb148333d5e53ff229e33f1127fe549313a5e12f17f59251d`
  - 解包二进制：`xingyue-reader-desktop`，ELF 64-bit LSB pie、x86-64、stripped，BuildID `6d80a295049445106ee7f3b00617ee89d5c0a0a9`
  - 二进制 SHA-256：`abadf6dd7fcf517f7139d4edba0d5e8d468d6ca5128356ee271ae821056a42d0`（与 `SHA256.txt` 一致）
  - `ldd` 全部依赖可解析（`libfontconfig`/`libfreetype`/`libgcc_s`/`libm`/`libc`）。

### 2.3 CI 失败定位与修复

| 运行 | 现象 | 定位 | 处理 |
|---|---|---|---|
| `ci #53` | `fmt-test-gates` 44s 失败 | `yeslogic-fontconfig-sys` 构建 panic：`pkg-config` 找不到 `fontconfig` | `8249c87` 安装 `pkg-config/libfontconfig1-dev` 等桌面构建依赖 |
| `ci #54/#55/#56` | `fmt-test-gates` 在「根 workspace fmt + test」以 exit 101 失败 | 安装依赖后仍失败；本地 `cargo test --workspace` 全通过，最可能为 `xy-reader-platform` 的 `system_default_font_resolves_on_this_platform` 在 runner 上缺少 Noto CJK（`resolve_system_default_font().expect("Linux host should resolve Noto CJK SC")`）；日志需登录态未能直接读取，**待 `ci #57` 验证** | `18a5866` 增加 `fonts-noto-cjk` |
| `ci #58` | commit `9c2ca98`，run `52578240461`，job `162688018487` | 根 workspace 成功；「独立桌面壳 fmt/build/test」约 4 分 35 秒后失败（已排除 fmt，属构建或桌面测试失败，日志需登录态未取得） | `XY-IMPL-076` 将 `ci.yml` 的 `runs-on` 改为 `ubuntu-22.04` 后复验 |
| `ci #57` | commit `18a5866`，run `52576919649`，job `162683432469` | 「根 workspace fmt + test」**成功**（17:39:31→17:42:33，总约 5 分钟），确认 Noto CJK 修复有效；随后「独立桌面壳 fmt/build/test」1 秒失败，定位为桌面壳既有 8 个未提交文件未格式化，CI checkout 的 HEAD 运行 `cargo fmt -- --check` 失败（本地因工作区已含格式化改动而通过） | `9c2ca98` 提交这批纯 rustfmt 改动；推送后触发 `ci #58` 及 Windows/Linux 构建复验 |
| `ci #59` | commit `3c3ad2e`，run `52580100468`，job `162694491086`，`ubuntu-22.04` | 根 workspace 成功；桌面壳测试失败，定位到图片资产 2 项（非图片字节期望 `Decode` vs 实际 `UnsupportedFormat`；手写 `tiny_png()` 的 IDAT 压缩流非法导致合法 PNG 无法解码）与搜索命中 1 项（第二处命中期望 17，实际 11） | `5cd8149` 修复图片测试与夹具；`593ccce` 修正搜索期望 |
| `ci #60` | commit `5cd8149`，run `52585028012`，job `162711558129` | 两个图片资产测试已通过；桌面壳 `64` 项测试结果为 `61 passed; 1 failed; 2 ignored`，仅剩 `find_text_hits_is_case_insensitive_and_limits_results` 断言 `left: 11, right: 17` 失败 | `593ccce` 将第二处命中期望改为 11 |
| `ci #61` | commit `dc6bfab`，run `52588572120` | 带诊断提交仍含旧搜索断言，同一测试失败；其 step summary/注解机制验证可用 | 无需单独修复，以 `593ccce` 结果为准 |
| `ci #62` | commit `593ccce`，run `52589840990` | 桌面壳 fmt/build/test **通过**；随后「引擎切片架构门禁」失败：`ModuleNotFoundError: No module named 'tomllib'`（`ubuntu-22.04` 默认 Python 3.10） | `49c49fc` 让 `engine_gate.py` 回退 `tomli`，CI 安装 `python3-tomli` |
| `ci #63` | commit `49c49fc`，run `52591946789`，`ubuntu-22.04` | **全流程成功**：根 workspace、桌面壳 fmt/build/test、xy-doctor、UI 边界门禁、引擎切片架构门禁、200 源夹具（无私有语料跳过）、bench 冒烟（跳过/按配置）均未阻断 | 无需处理；本地 `python3 tools/engine_gate.py` 复核 `errors=0 warnings=0` |

- 本地验证（当前 Ubuntu 22.04，`cargo test --workspace --no-fail-fast`）：**全部通过，exit 0**；日志保存于 `/tmp/ws_test2.log`（未入库）。
- 本地 `cargo fmt --all -- --check`、`ui_gate`、`engine_gate` 此前提交已通过（`XY-IMPL-074`）。

## 3. Linux 虚拟显示运行实测

### 3.1 环境与启动

- 环境：Ubuntu 22.04.5，现有 `DISPLAY=:99`（Xvfb 1920×1080×24）+ openbox，`LIBGL_ALWAYS_SOFTWARE=1`，隔离数据目录 `XINGYUE_DATA_DIR=/tmp/xy_data`。
- 启动命令：`./xingyue-reader-desktop > /tmp/xy_run.log 2>&1`。
- 进程正常存活，仅有 `xdg desktop settings` D-Bus 不可用日志，不影响 UI。
- 窗口（`xdotool getwindowgeometry`）：`1050×660`，位于 `X=2,Y=40`。Linux 无工作区查询能力，按计划降级为默认尺寸不做居中，符合 `XY-PLAN-026 §3.2`。

### 3.2 实测结果

| 项 | 操作 | 结果 | 判定 |
|---|---|---|---|
| 启动到书架 | 启动后截图 | 书架、侧栏、示例书「星阅示例书」正常显示 | ✅ |
| 打开阅读 | 点击示例书封面 | 进入第一章阅读页，显示「第 1 / 3 屏 · 33.3%」 | ✅ |
| 读取悬浮顶底栏 | 单击正文中间 | 顶栏（返回/书名/章节/来源/更多）与底部悬浮坞（搜索/目录/设置）显示 | ✅ |
| 设置→排版入口 | 点击阅读设置齿轮→「排版」 | 顶部显示「视图模式」单页/双页；下方「隐藏页缝」「隐藏纸张边界」；默认单页、两按钮禁用，并显示提示「页缝与纸张边界仅双页视图可用。」 | ✅ |
| 切换双页 | 点击「双页」 | 进入两页并排，页码变为「第 1 / 4 屏」，每页约 487 逻辑像素；两页间有页缝与纸张边界/轻阴影 | ✅ |
| 隐藏页缝 | 双页下点击「隐藏页缝」 | 按钮进入激活态；页缝收拢/中线消失，排版与页码不变（1/4），无重排闪动 | ✅ |
| 隐藏纸张边界 | 点击「隐藏纸张边界」 | 按钮进入激活态；页面描边/阴影移除，可叠加；页码仍 1/4 | ✅ |
| 阅读背景取色 | 双页模式采样 | 页外背景与页内底色均为 `RGB(245,239,227)`（米白 `#F5EFE3`），无页画布异色条 | ✅ |
| 翻屏 | 点击底部下一页箭头 | 由 1/4 前进到 3/4（跨页步进 2 页），双页连续显示；隐藏装饰状态保持 | ✅ |
| 窄窗口回退 | 双页状态下窗口缩至 `760×600` | 自动按单页显示，显示提示「窗口较窄，双页已临时按单页显示；拉宽窗口后恢复双页。」，双页偏好仍选中 | ✅ |
| 拉宽恢复 | 窗口恢复 `1050×660` | 自动恢复双页，页码 1/4，隐藏页缝/纸张边界状态保持 | ✅ |
| 切回单页 | 点击「单页」 | 恢复单页 1/3，两装饰按钮重新禁用 | ✅ |
| 重启持久化 | 关闭后重新启动、再打开示例书 | 仍为双页、仍隐藏页缝与纸张边界，显示「第 1-2 / 4 页 · 50.0%」 | ✅（设置持久化；`XINGYUE_DATA_DIR` 内 SQLite 生效） |

> 未覆盖/边界：仅使用内置 3 章示例书；未测长书跨章目录跳转、书签、搜索定位、跨页选区/查词、滚动模式/护眼/墨夜/豆沙主题、字号/行距变化后双页重算、缓存/换源；`window-state.conf` 位置恢复因 Linux 无工作区未验证；Windows 工作区 90% 收缩、DPI、任务栏、跨屏与旧状态迁移均未验证。

## 4. 问题与改进

1. **已修复**：`ubuntu-latest` glibc 2.43 产物无法在本地验证机运行 → Linux 构建固定 `ubuntu-22.04`（glibc 2.35）。
2. **已修复**：CI 缺少 fontconfig 开发包 → 安装构建依赖。
3. **已修复**：工作流触发范围过宽导致改文档/CI 也重复构建 Windows/Linux → 三类工作流加 `paths` 过滤。
4. **已定位并修复**：CI 根 workspace 测试缺少 Noto CJK 失败 → 已加 `fonts-noto-cjk`，`ci #57` 根 workspace 步骤成功确认。
5. **已定位并修复**：桌面壳 `cargo fmt -- --check` 失败 → `9c2ca98` 提交既有 rustfmt 改动。
6. **已定位并修复**：桌面壳图片资产测试 2 项失败 → 区分真实其他图片格式与非图片字节的错误映射，替换为合法 PNG 夹具（`5cd8149`）。
7. **已定位并修复**：桌面壳搜索命中测试第二处偏移期望错误 → 改为 11（`593ccce`）。
8. **已定位并修复**：`ubuntu-22.04` 的 Python 3.10 无 `tomllib` 导致 `engine_gate.py` 失败 → 回退 `tomli` 并安装 `python3-tomli`（`49c49fc`）；`ci #63` 全流程通过。
9. **体验观察（P3）**：Linux 下窗口默认出现在 `(2,40)` 未居中，属计划明确的不新增非 Windows 行为；Windows 真机仍须验收居中/工作区收缩。
10. **文档口径修正**：`XY-TEST-004` 实际编号为 7 组 71 项（T-BUILD 6 + T-WIN 13 + T-BG 6 + T-SET 12 + T-SPREAD 14 + T-INT 10 + T-REG 10），索引旧条目「10 组 78 项」为误计，本轮同步修正。

## 5. 未完成项

- `XY-TEST-004` 中 Windows 真机全部项（T-WIN）、Windows PE 静态检查、长书跨章/书签/搜索/目录/选区、滚动模式、四主题、字号行距、缓存/换源回归；
- 桌面壳单元测试已由 `ci #63` 运行通过；本地 3.9GiB 环境链接测试二进制仍 OOM，完整测试截图/录屏证据未补；
- Windows 构建 exe 下载核验；
- `XY-IMPL-073` 遗留：跨屏 DPI 缩放未实现、Android 生产代码背景未同步。
## 6. Linux 标签构建（`build-linux-006`~`008`）与桌面端替换净化实测（续）

### 6.1 标签构建与锁文件修复

| 标签/运行 | 提交 | 结果 | 说明 |
|---|---|---|---|
| `build-linux-006`（#6） | `b6afec0` | ❌ 39 秒失败 | `cargo build --release --locked` 报 `apps/reader-desktop/Cargo.lock` 需更新：根 `Cargo.lock` 已随 `c5388d6` 记录 `fancy-regex`，独立桌面壳锁文件中 `xy-reader-store` 的依赖列表漏了 `"fancy-regex"`（包条目本身已存在）。提交 `1af1843` 仅补该 1 行，并推分支+标签 `build-linux-007` |
| `build-linux-007`（#7，run `52595941821`） | `1af1843` | ✅ 8 分 50 秒成功 | 下载 `linux-build-latest`：tar SHA-256 `ab4eec78243623fabd366525a578d595fee88e21879780946c6f24278bdb353a`；二进制 SHA-256 `4e12c457efdb457e436ceb186a4b4ca43f133f23522cfd28824d0ec8c49fcdda`（与 `SHA256.txt` 一致，需忽略其中 `dist-linux/` 路径前缀）；`VERSION.txt` 记录 commit `1af1843`、built_at `2026-12-29T19:33:07Z`；`ldd` 无缺失 |
| `build-linux-008`（#8，run `52601712775`） | `31cf5b2` | ✅ 成功 | 修复替换框单行问题后的重编：tar SHA-256 `9c455a484a25b4a8620d3b10ea35edfaede3dc9ea683e3007a120c8a0ba9cee7`；二进制 SHA-256 `54869120d265a87cee1efd2449f7c4e96ea82cfcc383c0efaba4f83346307d9f`；`VERSION.txt` commit `31cf5b2`、built_at `2026-12-29T20:05:50Z` |

- `ci #66`（`1af1843`）全流程成功。`ci #68`（被 `build-linux-008` 标签推送触发，run `52601712799`）在「根 workspace fmt + test」exit 101 失败，后续步骤跳过；未登录无法取步骤日志，且 `1af1843..31cf5b2` 仅改 `RulePage.slint`，与 `#66` 根 workspace 代码相同，原因当时未确认。随后给根 workspace 步骤补失败摘要（`5533250`）并触发 `ci #69`（run `52603821307`）：根 workspace、桌面壳 fmt/build/test、门禁全流程**成功**，同一代码树根步骤通过，判断 `#68` 为一次性/瞬态失败，具体根因未取得日志、留待再观察。

### 6.2 build #7：`XY-PLAN-026` 与替换净化 GUI 实测

- 环境：全新数据目录 `/tmp/xy_data_build7`、`DISPLAY=:99`、`LIBGL_ALWAYS_SOFTWARE=1`。
- `XY-PLAN-026` 复测通过：窗口 `1050×660`、位置 `(2,40)`；单页 `第 1/3 屏` → 双页 `第 1/4 屏`；隐藏页缝/隐藏纸张边界即时生效不重排；背景采样 `RGB(245,239,227)`；缩至 `760×600` 自动单页、恢复双页与隐藏状态；重启保持双页+隐藏。截图：`/tmp/xy_shots_build7/01_start.png`、`06_double.png`、`07_hide.png`、`08_narrow.png`、`09_restore_wide.png`、`20_restart.png`（本机临时证据，未入库）。
- **发现桌面端缺陷**：规则中心新建替换净化规则，粘贴 12,342 字符适配版正则保存成功（说明 fancy 回溯校验在 release 桌面端可用），但替换输入框为单行 `LineEdit`，粘贴 `$0\n` 后数据库实际存成 `$0 `（hex `243020`），换行被空格化；手动改为 `$0\n`（hex `24300A`）后点阅读菜单「替换净化」，toast「已应用 1 条替换净化规则，正文已重新净化」，正文拆成独立段落（“第 1 段：…恢复。”后另起段“进度只保存章节定位和字符偏移，不保存页码。”）。截图 `18_rule_saved.png`、`19_reader_with_space_rule.png`、`22_purify_applied.png`。
- **修复**：`apps/reader-desktop/ui/pages/RulePage.slint` 引入 `TextEdit`，替换输入改为多行 `TextEdit { height: 64px; wrap: word-wrap; }`，标签注明“支持多行，换行按真实换行保存”；提交 `31cf5b2`。本地 `python3 tools/ui_gate.py` 通过（`app.slint=759 行 errors=0 warnings=0`）；本地完整 `cargo check` 因 4 GiB 内存下 Slint 编译过慢未完成，改以 `build-linux-008` 验证。

### 6.3 build #8：多行输入修复复验

- 全新数据目录 `/tmp/xy_data_build8` 启动 `build-linux-008` 二进制；规则中心新建 `拆分段落_多行输入实测`，名称通过剪贴板输入，查找内容粘贴 12,342 字符适配版，替换内容粘贴 `$0` + 真实换行，保存成功。
- 读取 `/tmp/xy_data_build8/reader-desktop.db` 表 `replace_rules`：`length(pattern)=12342`、`hex(replacement)=24300A`（即 `$0\n`）、`is_regex=1`、`is_enabled=1`、`scope_content=1` —— 多行输入保存真实换行已验证。
- 打开「星阅示例书」第一章，正文直接呈现：`第 1 段：…恢复。` 后另起缩进段 `进度只保存章节定位和字符偏移，不保存页码。`，后续第 2 段起同样拆分，页码 `第 1/4 屏 · 25.0%`。截图 `/tmp/xy_shots_build8/06_filled.png`（填表）、`07_scrolled.png`（保存区）、`08_saved.png`、`09_reader_before.png`（分段正文）。截图为本机临时证据，未入库。
- 说明：规则改动后若当前章节已缓存，需点阅读菜单「替换净化」重载缓存章节；全新打开书籍时首次加载即生效。
