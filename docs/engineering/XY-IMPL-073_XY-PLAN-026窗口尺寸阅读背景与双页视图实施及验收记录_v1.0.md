# XY-IMPL-073：XY-PLAN-026 窗口尺寸、阅读背景与双页视图实施及验收记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-073 |
| 日期 | 2026-12-30 |
| 依据 | `XY-PLAN-026 v1.0`、`XY-DESIGN-005/006/008`、`XY-ARCH-008`、`XY-SPEC-002/003/004`、`XY-IMPL-071/072`、总索引 §3 文档维护规则 |
| 范围 | 只做用户确认的第 1、2、4 项（窗口尺寸、阅读背景、双页视图）；第 3 项页眉页脚、第 5 项顶底栏自动显隐不做 |
| 状态 | **实施中，未关闭**：生产代码、文档与原型已落工作区，基础门禁与共享层单测通过；桌面端测试二进制未链接运行、Windows 真机未验收，并存在 3 项实施偏差（见 §4） |

## 1. 基线说明（“上一次 GitHub 编译 Win 版”的可见基线）

| 项目 | 结论 | 依据/限制 |
|---|---|---|
| 本地 `main` / `origin/main` / `github/main` 最后提交 | `13ee1a6`（2026-12-29 21:51:47 +0800，`feat(cache): XY-PLAN-025 Phase6 缓存 UI 子页/离线浮层/数据与存储`） | `git log -1`；`origin` 为 Gitee，`github` 为 `git@github.com:ye-215/xingyue-review.git` |
| 最后一次 `windows-build` 对应的实际 commit/run | **无法核实** | 当前环境无 GitHub 认证（`gh`/API 不可用），不能读取 Actions run 记录；本记录以 `13ee1a6` 作为“可见基线” |
| 本轮改动的 Git 状态 | 全部仍为未提交工作区改动 | `git status --short`；因此 `13ee1a6` 之后的 GitHub Windows 构建**不包含**本轮 `XY-PLAN-026` 代码/文档/原型 |
| 基线之后的工作归因 | 包含本轮 `XY-PLAN-026` 全部改动，并混有此前未提交的缓存/存储/Cargo 相关改动 | 工作区中 `cover_memory.rs`、`cover_surface.rs`、`reader_cache_*`、`storage_settings.rs`、`composition/storage_location.rs`、`composition/native_source/cache.rs` 等修改不属于本方案直接文件，提交前须按系列拆分 |
| 构建配置 | 本轮曾临时在 `apps/reader-desktop/Cargo.toml` 增加 `[profile.dev.package.xingyue-reader-desktop] codegen-units = 1` 辅助链接，归档前已撤回 | 当前该文件相对 `13ee1a6` 无差异 |

> 口径：若用户所指“上一次 GitHub 编译 Win 版”对应其他 commit，以 Actions 实际 run 的 `head_sha` 为准；但本轮所有改动都尚未提交，任何 `13ee1a6` 及之前的 Windows 构建均不包含本轮成果。

## 2. 基线之后执行的任务、操作与验证结果（逐项）

| # | 任务 | 已执行操作 | 验证内容与结果 | 结论 |
|---|---|---|---|---|
| 1 | 方案、规范与原型（Phase 0） | 新增 `XY-PLAN-026`；更新 `XY-DESIGN-005/006/008`、`XY-ARCH-008`、`XY-SPEC-002/003/004`；修改 Windows 整合原型与 Android 纸墨原型 | 文档/原型静态检查；原型用 Playwright/chromium 临时截图核对布局与禁用态，但截图在 `/tmp/xingyue-*.png`，未归档进仓库 | 🟡 文档/原型已落；截图证据未留档 |
| 2 | 窗口首次尺寸与工作区能力（模块一） | 新增 `xy-reader-platform::window_work_area`（`primary_work_area/work_areas`），补 `windows-sys` 的 `Win32_Graphics_Gdi/Foundation/UI_HiDpi`；新增 `composition/work_area.rs` 隔离平台引用；`layout.rs` 新增 `initial_window_placement` 等纯函数；`shell/window_state.rs` 落地 `window-state.conf` v2 解析/迁移/可见性/居中；`shell/window.rs`、`main.rs` 接入；新增 `layout_tests.rs` 8 项、`window_tests.rs` 5 项 | `cargo check --tests`（桌面）通过；平台 crate 单测 24 项通过；`layout_tests` 8 项曾在拆分前用临时 `/tmp/layout-check` 执行通过，拆分回仓库后**未重跑**；`window_tests` 5 项仅编译通过，**未执行**；Windows 1080p@125% 真机未验证 | 🟡 |
| 3 | 阅读背景 canonical（模块二） | `xy-reader-render::RenderTheme.background` 作为真源；桌面 `theme.slint` 改为 Paper `#F5EFE3`、EyeCare `#F2E8D5`、Dark `#121417`、Bean `#F0E2DC`；`ReaderPage`/设置主题卡 swatch 同步；Android 原型同步色板 | `ui_gate`、`engine_gate` 通过；**未做** Windows 四主题像素/截图采样；**Android 生产代码未改**：`apps/android/ui/app.slint:2674` 非 desktop 分支仍用 `XyTokens.reader-chrome`（`#1a1917`），desktop 分支 `bean` 回落 `#f5efe3`，无豆沙色，主题卡仅三主题；Android 真机未验证 | 🟡 Windows 代码已改、未实测；Android 仅原型同步，代码未达 canonical |
| 4 | 设置模型与应用能力（模块四-设置） | `xy-reader-model` 新增 `ReaderViewMode { Single, Double }`、`view_mode/hide_page_seam/hide_page_border`、sanitize/默认/JSON 兼容；`ReaderSettingsFeature` 新增 `set_view_mode/set_hide_page_seam/set_hide_page_border`；`ReaderSettingsSheet` 重置覆盖三项 | `xy-reader-model`/`xy-reader-app` lib 单测通过（`reader_settings.rs` 含默认值、序列化、重置断言）；工作区 `reader.settings` 未新增 schema；未做设置持久化重启真机验证 | 🟡 单测已过，重启/真机未验 |
| 5 | 排版页 UI 与 Slint 投影 | `ReaderLayoutSettings.slint` 顶部新增「视图模式」单页/双页分段按钮 + 「隐藏页缝」「隐藏纸张边界」开关；`page_ui.slint`/`ReaderPage.slint` 新增投影与回调；`app.slint` 装配 | `python3 tools/ui_gate.py` → `app.slint=759 行；errors=0 warnings=0`（≤760）；术语为「视图模式」；滚动模式禁用、单页禁用装饰按钮、`<840` 窄宽回退逻辑已接入；未做实际 UI 点击与截图验收 | 🟡 静态门禁通过、真 UI 未验 |
| 6 | 双页排版视口、渲染、缓存与翻页（模块四-主流程） | `layout.rs` 双页视口公式与单页 max768；`main.rs` 启动按设置同步视口；`bindings/reader.rs` 双页左右页图/几何/页码/翻页步进/占位升级；`bindings/reader_spread.rs`、`reader_rebuild.rs`、`reader_view_settings.rs` 拆分；`reader_memory.rs`/`reader_memory_spread.rs` 双页窗口；`render/bitmap_window.rs` 支持双页当前原图配对并修复切回单页右页原图丢失；`feature_spread.rs` 双页翻页；`ReaderPage.slint` 双页容器、页缝、纸张边界 | `cargo fmt --all -- --check` 通过；桌面 `cargo check --tests` 通过；`xy-reader-render --lib` 10 项通过（含 `pair_window_keeps_two_current_originals_and_adjacent_thumbnails`）；`xy-reader-app --lib` 34 项通过；`xy-reader-platform --lib` 24 项通过；**桌面完整测试二进制未链接运行**（3.9GiB 环境曾链接 OOM）；预览中未验证跨页实际翻屏/占位升级/窄宽回退 | 🟡 共享层与编译通过、桌面运行与真机未验 |
| 7 | 选区、查词、书签、搜索、目录边界 | 左右页使用独立 `reader-page-image`/`reader-cells` 与 `reader-cells-right`，新增 `reader-selection-side` 与右页 `reader-long-press-right`/`reader-select-extend-right`；首版只允许同页选择；书签/目录/搜索沿用章节字符偏移锚点 | 仅代码检查与编译；**未做**双页选区/查词自动化，**未做**书签/搜索/目录在双页下的专项测试或真机核对；跨页拖选边界钳制未专项验证 | ❌/🟡 设计语义具备，验证缺失 |
| 8 | 门禁合规整改与重构 | 按 `XY-ARCH-008/009` 文件规模/边界拆分：`composition/work_area.rs` 隔离 `cfg(target_os)`；`window_state.rs`/`window_tests.rs` 拆出窗口状态；桌面 Binder/阅读内存/布局测试/Feature 双页方法拆文件 | `python3 tools/ui_gate.py` 0/0（`app.slint=759`）；`python3 tools/engine_gate.py` 0/0（v1.6，members=15，target_crates=11/11）；`cargo fmt --all -- --check` 通过；未新增 Route/页面 ID/global/Overlay/schema；`app.slint ≤760` | ✅ 静态门禁与边界符合；未见新增超标（以门禁结果为准） |
| 9 | 文档状态同步与提交 | 编写本记录；同步 `XY-PLAN-026`、`XY-SPEC-003 §2.13.4`、`XY-SPEC-004`、总索引 | 文档同步后仅需复核链接/编号；**Git 尚未提交**，未推送 Gitee/GitHub，未触发 Windows 构建 | 🟡 已同步、未提交 |
| 10 | 明确未做的第 3、5 项 | 不执行页眉页脚精简、不做顶底栏自动显隐 | 核对相关 Slint/文档无本轮改动 | ✅ 符合范围 |

## 3. 实际执行的验证命令与结果

| 命令 | 结果 | 覆盖/限制 |
|---|---|---|
| `python3 tools/ui_gate.py` | `ui_gate: app.slint=759 行；errors=0 warnings=0` | Slint 行数/边界/无新增 Route 等静态门禁 |
| `python3 tools/engine_gate.py` | `[engine_gate] v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor'] errors=0 warnings=0` | 架构/Cargo 边界静态门禁 |
| `cargo fmt --all -- --check`（含桌面 fmt） | 通过 | 格式 |
| `CARGO_BUILD_JOBS=1 cargo test -p xy-reader-model -p xy-reader-render -p xy-reader-platform -p xy-reader-app --lib` | 通过；render 10、platform 24、app 34（model 同批通过） | 共享层单测；不代表桌面端运行 |
| `CARGO_BUILD_JOBS=1 cargo check --tests`（`apps/reader-desktop`） | 通过（有既有/新增非阻断 warning） | 仅类型检查，不执行测试 |
| `cargo test --bin xingyue-reader-desktop --no-run`（桌面完整测试） | **未通过/未完成**：3.9GiB 环境链接 OOM（SIGKILL） | `window_tests` 5 项、UI/集成测试均未实际运行 |
| 临时 `/tmp/layout-check` 独立 crate | 8 项布局纯函数单测通过 | 拆分前执行；拆分后未重跑，非仓库正式证据 |
| 原型 Playwright/chromium 静态截图 | 曾执行并检查 | 截图在 `/tmp`，未归档，不作为可追溯验收证据 |
| Windows 真机 1080p@125%/100%/150% | **未执行** | 无 GUI/Windows 环境；首次窗口/恢复/最大化/跨屏 DPI 未验收 |
| Windows/Android 实际界面截图、四主题取色 | **未执行** | 颜色只做了代码与原型静态核对 |

## 4. 发现的问题与偏差（必须登记）

| 编号 | 问题 | 影响 | 是否违反方案/规范 | 当前状态/建议 |
|---|---|---|---|---|
| P-01 | **装饰开关仍触发完整设置应用/章节重排与页图重建**：`set-hide-page-seam`/`set-hide-page-border` 回调走 `run_settings_action -> commit_settings -> sync_reader_settings -> ReaderFeature::apply_settings`；`apply_settings` 会 `reflow_loaded` 重排当前章并触发 `rebuild_reader_page` | 点击「隐藏页缝/隐藏纸张边界」可能造成页面重算、闪动与额外耗时，未达到“装饰开关即时生效且不重排”的目标 | **违反** `XY-PLAN-026 §0/§5.5/§7` 与 `XY-SPEC-003 §2.13.4` “仅改 Slint 装饰，不触发重排/重渲染” | **已修复（2026-12-30，见 `XY-IMPL-074`）**：两项回调改走 `run_decoration_action`，仅保存设置并更新两个 Slint 布尔属性，不调用 `commit_settings`/`sync_reader_settings`/`rebuild_reader_page`；桌面 `cargo check --tests`、`ui_gate`/`engine_gate`、`xy-reader-app --lib` 41 项通过；桌面运行态调用计数测试与 Windows 真机仍未验证 |
| P-02 | **跨屏 DPI 缩放未实现**：`window_state.rs::resolve_startup_memory` 仅用 `saved_scale` 做可见性判断，返回 `saved_scale`，未按 `new_scale / saved_scale` 缩放窗口宽高与相对位置 | 多显示器不同 DPI 间移动后恢复可能尺寸偏大/偏小，位置换算不精确 | 部分偏离 `XY-PLAN-026 §3.3` 第 4 步（方案已列为待确认边界，但实现也未做） | 登记为已知边界；若按方案目标严格验收需补实现，或由用户确认接受“首版可见即接受、不缩放” |
| P-03 | **实际 Slint 接口与 `XY-SPEC-003 §2.13.4` 不一致**：实际回调为 `set-view-mode(int)`、`set-hide-page-seam(bool)`、`set-hide-page-border(bool)`；实际属性为 `reader-view-double`、`reader-view-spread`、`reader-view-narrow`、`reader-hide-page-seam`、`reader-hide-page-border`、`reader-page-image-right`、`reader-cells-right`、`reader-page-label`、`reader-selection-side`；额外回调 `reader-long-press-right`、`reader-select-extend-right`；**无** `reader-spread-gap` 属性（左页/单页继续用 `reader-page-image`/`reader-cells`） | 文档契约与代码命名不一致，后续开发/验收易按文档误用接口 | 文档滞后；需以代码为准同步规格 | 已在本轮同步 `XY-SPEC-003 §2.13.4`，将状态改为“实施记录见 XY-IMPL-073”，并逐项列出实际接口 |
| P-04 | **双页书签/搜索/目录未做专项验证**：书签/目录/搜索仍走章节字符偏移锚点；页面配对是在渲染层 `page - page%2` 与 `floor(page/2)` 隐式体现，没有显式 `page_index -> floor(page_index/2)` 映射测试；Slint/app 锚点模型字段仍是章节偏移而非 `page_index` | 逻辑上可随偏移定位到所在跨页，但“打开双页后落到正确对开页、末页单页、进度/页码一致”未经自动化或真机证明 | 未证明达到 `XY-SPEC-003 §2.13.4` / `XY-PLAN-026` 验收要求 | 未验证；需补双页书签、目录跳转、搜索结果跳转、末页单页、跨章边界专项测试 |
| P-05 | **Android 生产代码未同步 canonical 背景**：仅修改 Android 原型；`apps/android/ui/app.slint:2674` 非 desktop 分支仍用 `XyTokens.reader-chrome`（`#1a1917`），desktop 分支 `bean` 映射 `#f5efe3`，主题卡仅 paper/sepia/dark | Android 真机阅读底色/占位未按“四主题 canonical、豆沙 `#F0E2DC`”统一（Android 阅读页有整页正文图，影响主要在无图占位/空态/壳层） | 未完成 `XY-PLAN-026 §4.3` 的 Android 代码同步目标（用户表述为“背景可以同步安卓端”，属范围项未闭环） | 未改 Android 代码；需确认 Android 设备端主题集合是否支持豆沙后补代码并做真机/截图验证 |
| P-06 | **桌面测试二进制链接 OOM，5 项窗口状态测试与 8 项布局测试未在仓库内实际跑通**：`window_tests.rs` 仅编译通过；`layout_tests.rs` 8 项仅在拆分前 `/tmp/layout-check` 通过 | 窗口 v2 迁移、默认/越界/最小屏、跨屏边界等没有正式测试执行记录 | 验证证据不足，不能标“通过” | 需在大内存环境/Windows 上执行 `cargo test --bin xingyue-reader-desktop` 或拆分轻量测试目标并归档输出 |
| P-07 | **原型/真机证据缺失**：原型截图未归档；Windows 实际双页/背景/窗口截图与颜色采样未做 | 无法证明视觉达到预期（页缝/边界/居中/无出屏） | 不满足总索引 §3“通过/完成须附命令与数量、截图、报告” | 待 Windows 真机验收后补截图/采样与报告 |
| P-08 | **工作区混有非本方案未提交修改，且本轮全部未提交** | 直接提交会把缓存/封面/存储等无关改动混入，GitHub Windows 构建也不会自动包含本轮 | 不符合可追溯交付与提交卫生 | 提交前按系列拆分暂存；建议本方案单独一个提交，并在推送后触发/核对 `windows-build` |

## 5. 逐项“是否符合文档约束”

| 约束/规范 | 核对结果 | 说明 |
|---|---|---|
| `XY-ARCH-008` 平台能力归 `xy-reader-platform`，Shell 不直接写 `cfg(target_os)` | ✅ 静态检查/`engine_gate` 0/0 | 工作区查询在 `window_work_area.rs`，桌面经 `composition/work_area.rs` 调用 |
| 业务状态不进 Slint、不在 Slint 做 IO/估算 | ✅ | 三项设置归 `ReaderSettings`/`ReaderSettingsFeature`；Slint 仅展示/发出意图 |
| 不新增 Route/页面 ID/global/Overlay/schema | ✅ | 仅复用阅读设置排版子页；无新页面/浮层/全局/DB 迁移 |
| `app.slint ≤ 760` | ✅ `app.slint=759` | `ui_gate` 0/0 |
| 术语统一「视图模式」，禁用“页面模式” | ✅ | 文档、原型、Slint 文案均用「视图模式」 |
| 只做 1/2/4，不做 3/5 | ✅ | 未发现页眉页脚精简或顶底栏自动显隐改动 |
| 装饰开关只改 Slint、不重排/不重建页图 | ✅（代码）/🟡（验证） | P-01 已按 `XY-IMPL-074` 改走 `run_decoration_action` 轻量路径，仅保存设置并更新两个 Slint 布尔属性；代码路径核对无重排/重建调用，桌面运行态与真机未验 |
| 背景唯一真源 `RenderTheme.background` 且 Windows/Android 同步 | 🟡 | Windows Slint 已对齐；Android 代码未同步（P-05）；像素采样未做 |
| 窗口默认 `1050×660`、工作区 90%、最小 `720×520`、v1→v2 迁移与 120×48 可见性 | 🟡 | 代码/纯函数测试已写；正式桌面测试与 Windows 真机未跑（P-06/P-07） |
| 双页公式/`<840` 回退/滚动模式禁用/页缝 28/单页上限 768 | 🟡 | 代码/静态门禁通过；布局纯函数仅拆分前临时跑过，UI 未实测 |
| 手机端非本轮范围，不回归 | ✅/🟡 | 未改 Android 业务代码；因此也无 Android 回归风险，但 Android 背景项本身未完成 |

## 6. 能不能达到预期结果（分项判断）

| 用户目标 | 当前判断 | 理由 |
|---|---|---|
| 1. 首次窗口 `1050×660` 自适应工作区并居中，不再超出 1080p@125% 屏幕 | **代码具备，预期可达到；尚未验收，不能宣称已达成** | 平台工作区 + 初始尺寸/居中/90% 收缩 + v2 位置恢复已实现，`cargo check --tests` 通过；但 `window_state`/布局测试未实际跑、Windows 真机未验证，跨屏 DPI 缩放未实现（P-02） |
| 2. 阅读背景统一（Windows 四主题 + Android 底色同步） | **Windows 预期可达到（未取色验收）；Android 未完全达到** | Windows 已把壳/页/主题卡对齐 `RenderTheme.background` 且门禁通过；但无像素采样。Android 仅原型同步，代码仍用旧 `reader-chrome`/无豆沙（P-05） |
| 4. 排版页新增「视图模式（单页/双页）」及「隐藏页缝」「隐藏纸张边界」按钮，双页可读且装饰可即时切换 | **主体功能已落，但严格按方案验收尚不达标** | UI、设置模型、双页渲染/缓存/翻页/页码/选区隔离代码已完成并通过共享层测试与编译；装饰开关重排问题已按 `XY-IMPL-074` 修复为轻量路径（待运行态/真机复验），桌面测试与 Windows 真机未验证（P-06/P-07），书签/搜索/目录双页映射未专项验证（P-04） |
| 3/5 项 | **按约定未做** | 无改动 |

## 7. 尚未完成的任务 / 下一步

1. **P-01 已修复（`XY-IMPL-074`）**：`hide_page_seam`/`hide_page_border` 已改走轻量路径（只持久化设置 + 同步两个 Slint 属性，不调用 `commit_settings`/`sync_reader_settings`/`rebuild_reader_page`）；**剩余**补“调用计数/页面代次不变”自动化测试与 Windows 真机 UI 验证。
2. **补桌面端测试执行**：在大内存环境/Windows 执行 `cargo test --bin xingyue-reader-desktop`（至少 `window_tests` 5 项、`layout_tests` 8 项、双页/选区/缓存测试），归档命令与结果；重跑正式 `layout_tests` 替代临时 `/tmp/layout-check`。
3. **Windows 真机验收**：1080p@100%/125%/150% 首次启动居中不出屏、拖到另一显示器/重启恢复、最大化/还原、`window-state.conf` v1→v2 迁移；四主题背景像素采样；单/双页、隐藏页缝/边界、`<840` 回退、滚动模式禁用、翻页/末页单页/选中/查词/书签/搜索/目录；输出截图与报告。
4. **Android 背景补齐或确认**：确认 Android 端是否支持豆沙主题及阅读页占位/壳层底色；如需，改 `apps/android/ui/app.slint` 与主题卡并做 Android 截图；若 Android 整页正文图覆盖、设备端不支持豆沙，由用户确认将 Android 目标缩为“原型同步/现有三主题”并在文档注明。
5. **文档收口**：已同步本记录、`XY-PLAN-026` 状态、`XY-SPEC-003 §2.13.4` 实际接口/状态、`XY-SPEC-004` 验收项、总索引 v5.76；待真机/桌面测试完成后再把 🟡 更新为最终结果。
6. **Git 提交与远端验证**：按系列拆分工作区（本方案与缓存/封面/存储改动分开），提交并推送 Gitee/GitHub；核对/触发 `windows-build`，记录实际 run 的 commit、构建结果与 artifact 链接。

## 8. 结论

- 自可见基线 `13ee1a6` 之后，本轮完成了 `XY-PLAN-026` 的方案/规范/原型、窗口工作区与窗口状态 v2、Windows 阅读背景 token、视图模式设置与排版页 UI、双页排版视口/渲染/缓存/翻页/页码/选区隔离代码，并通过 `ui_gate`、`engine_gate`、`cargo fmt`、共享层 lib 单测与桌面 `cargo check --tests`。
- **不能写“全部完成/达到预期”**：Windows 真机与桌面端测试二进制未执行；装饰开关重排问题已按 `XY-IMPL-074` 修复但缺运行态/真机复验；Android 生产代码背景未同步；双页书签/搜索/目录与跨页选区边界未专项验证；所有改动未提交，`13ee1a6` 对应的 GitHub Windows 构建不包含本轮内容。
- 计划 `XY-PLAN-026` 保持 **实施中/未关闭**，待桌面测试、Windows 真机证据归档、Android 背景与双页书签/搜索/目录等剩余项闭环后再评估关闭。