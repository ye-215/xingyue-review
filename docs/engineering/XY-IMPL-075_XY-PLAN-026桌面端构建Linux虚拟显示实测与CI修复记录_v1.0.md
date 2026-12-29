# XY-IMPL-075：XY-PLAN-026 桌面端构建、Linux 虚拟显示实测与 CI 修复记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-075 |
| 日期 | 2026-12-30 |
| 依据 | `XY-PLAN-026 v1.0`、`XY-TEST-004`、`XY-IMPL-073/074`、`XY-SPEC-004 §8` |
| 范围 | GitHub Windows/Linux 构建产物核验、CI 工作流修复、Linux 虚拟显示下运行与界面实测、文档同步 |
| 状态 | Linux 产物与部分界面实测通过；CI 根 workspace 测试已通过；`ci #58` 桌面壳步骤仍失败（见 `XY-IMPL-076` 已切换 `ubuntu-22.04` 复验）；Windows 真机与其余测试项仍待执行 |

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
5. **已定位并修复**：桌面壳 `cargo fmt -- --check` 失败 → `9c2ca98` 提交既有 rustfmt 改动，待 `ci #58` 复验。
6. **体验观察（P3）**：Linux 下窗口默认出现在 `(2,40)` 未居中，属计划明确的不新增非 Windows 行为；Windows 真机仍须验收居中/工作区收缩。
7. **文档口径修正**：`XY-TEST-004` 实际编号为 7 组 71 项（T-BUILD 6 + T-WIN 13 + T-BG 6 + T-SET 12 + T-SPREAD 14 + T-INT 10 + T-REG 10），索引旧条目「10 组 78 项」为误计，本轮同步修正。

## 5. 未完成项

- `XY-TEST-004` 中 Windows 真机全部项（T-WIN）、Windows PE 静态检查、长书跨章/书签/搜索/目录/选区、滚动模式、四主题、字号行距、缓存/换源回归；
- 桌面完整测试二进制（此前 3.9GiB 环境 OOM 未运行）与全量测试截图/录屏证据；
- Windows 构建 exe 下载核验；
- `XY-IMPL-073` 遗留：跨屏 DPI 缩放未实现、Android 生产代码背景未同步。