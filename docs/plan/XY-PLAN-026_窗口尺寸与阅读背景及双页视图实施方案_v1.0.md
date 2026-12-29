# XY-PLAN-026：窗口尺寸、阅读背景统一与双页视图实施方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-026 |
| 日期 | 2026-12-29 |
| 状态 | **实施中（未关闭）**：代码、文档与原型已落任务分支；门禁与共享层单测通过，装饰开关轻量路径已修复（`XY-IMPL-074`），Linux GitHub 构建与虚拟显示首轮实测通过（`XY-IMPL-075`），Windows 真机验收、长书/书签/搜索/目录等其余测试与偏差未完成 |
| 来源 | 用户确认只做原汇总第 1、2、4 项：①首次窗口尺寸自适应；②阅读背景统一；④双页视图与页缝/纸张边界显示控制。第 3 项（页眉页脚精简）与第 5 项（顶底栏自动显隐）明确延后，不纳入本方案 |
| 主要范围 | Windows 桌面端（`apps/reader-desktop`）；阅读背景同步 Android 主题底色口径与 Android 原型；双页视图仅 Windows 桌面端 |
| 相关规范 | `XY-DESIGN-005`（补充窗口尺寸）、`XY-DESIGN-006`（补充 9 阅读背景与视图模式）、`XY-DESIGN-008`（Koodo 对照参考）、`XY-ARCH-008`、`XY-SPEC-002`、`XY-SPEC-003`、`XY-SPEC-004` |
| 原型 | `docs/design/ui-prototype-paper-ink-integrated-v1.html`（Windows 主原型，已同步视图模式与背景）；`docs/design/ui-prototype-paper-ink-android-v1.html`（Android 参考原型，仅同步阅读背景） |

---

## 0. 结论摘要

1. **窗口尺寸**：Windows 首次默认从 `1280 × 800` 改为 `1050 × 660` 逻辑像素，首次居中；启动与恢复均按显示器工作区限制（默认不超过工作区 90%），最小保持 `720 × 520`，并记录/恢复位置；旧 `window-state.conf` 增加 `version=2` 迁移，旧默认 `1280 × 800` 近似值按新默认重置，不丢导航恢复信息。
2. **阅读背景**：以排版光栅 `RenderTheme.background` 为唯一底色真源，统一桌面壳 `reader-bg`、阅读页容器/渐变、Android 阅读底色和原型色板；四套主题底色为 `米白 #F5EFE3`、`护眼 #F2E8D5`、`墨夜 #121417`、`豆沙 #F0E2DC`。
3. **双页视图**：术语统一为 **视图模式**，不是“页面模式”。在「阅读设置 → 排版」顶部新增：
   - 视图模式：`单页` / `双页` 两枚分段按钮；
   - 下面：`隐藏页缝` / `隐藏纸张边界` 两枚独立开关按钮（激活态表示“已隐藏”；默认不隐藏）；
   - 排版底层仍按单页栏宽分页，再由桌面壳把相邻两页成对显示为对开双页（2k + 2k+1），不改 `xy-text` 为多栏排版；切换单/双页通过原文锚点重定位；
   - 双页装饰（页缝、纸张边界）在 Slint 层绘制，不烘焙进页图，开关即时生效且不重排；`上下滚动` 模式下禁用双页与装饰按钮；窗口宽度 `< 840` 时双页临时回退单页显示但保留偏好。

> 术语纠偏：本方案所有 UI 文案、字段注释和文档统一使用「视图模式（View Mode）」。`页面模式` 容易与 `Route`/页面模型混淆，不使用；`PageTurnMode` 仍专指「翻页模式（覆盖 / 左右滑动 / 上下滚动）」。

---

## 1. 问题基线（2026-12-29，基于当前仓库）

### 1.1 窗口首次尺寸过大

- 当前常量：`apps/reader-desktop/src/layout.rs` 的 `DESKTOP_DEFAULT_WIDTH = 1280.0`、`DESKTOP_DEFAULT_HEIGHT = 800.0`；`apps/reader-desktop/ui/app.slint` 的 `preferred-width: 1280px`、`preferred-height: 800px`。
- 启动路径：`main.rs` 先 `load_window_memory(&dir)`，再以内存宽高计算排版视口；`shell/window.rs::create_window` 直接 `set_size(LogicalSize::new(width, height))`，只做 `720×520`～`7680×4320` 的常量 clamp，没有按显示器工作区限制，也没有显式居中。
- 实测：1920×1080 @125% 首次打开外框约 `1589 × 1037`，顶部约 `y=161`，底部超出屏幕约 118px。根因是 `1280 × 800` 逻辑像素在 125% 下约占 `1600 × 1000` 物理像素，加标题栏/边框接近整屏高度。
- 现有 `window-state.conf` 仅存 `width/height/maximized/route/...` 导航字段，没有版本号、坐标与保存时缩放因子；`WindowMemory` 也没有位置字段。

### 1.2 阅读背景轻微色差

- 渲染页图：`crates/xy-reader-render/src/lib.rs` `RenderTheme` 的 `background` 为页面底色：米白 `#F5EFE3`、护眼 `#F2E8D5`、墨夜 `#121417`、豆沙 `#F0E2DC`。
- 桌面壳：`apps/reader-desktop/ui/theme.slint` 的 `reader-bg` 为：米白 `#F7F3EA`、护眼 `#EADFC7`、墨夜 `#1B1A17`、豆沙 `#F0E2DC`。
- 结果：米白单栏时页图两侧出现 `#F7F3EA` 与页内 `#F5EFE3` 的可见轻微色差；护眼与墨夜差异更大。双栏截图恰因页图/容器同属一套色而观感统一。

### 1.3 双页并排缺乏可辨识结构

- 当前只有单页页图（`ReaderUi.reader-page-image` + `reader-cells`），没有双页页图、右页单元格模型或页缝/纸张边界。
- 若直接把两页内容并在一起而不画页缝/纸张边界，会看起来像“一页两栏”；需要明确的对开双页语义和装饰开关。

### 1.4 Koodo Reader 可验证参考

- Koodo 主窗口/阅读窗口默认 `1050 × 660` 逻辑像素（Electron DIP）；实测 125% 缩放外框约 `1330 × 840`，来自 `1050×1.25 + 边框/阴影`，并非默认 `1330×840`。
- Koodo 阅读设置排版页顶部提供 `View mode`（中文「视图模式」）单页/双页/滚动按钮，以及 `Page gap`（页间距）和 `Show page border`（显示版框）选项；窗口记录尺寸/位置/缩放并检查 `workArea` 可见性。
- 星阅只借鉴默认尺寸、工作区/可见性校验、双页设置结构与装饰分离思路，不照搬无边框窗口和 Koodo 的三项模式（星阅「翻页模式」独立为覆盖/左右滑动/上下滚动）。

---

## 2. 目标与非目标

### 2.1 本轮目标

- **G1**：Windows 1080p @125% 首次打开约 `1312 × 825` 物理像素，居中且完整位于工作区内；小屏自动收缩；保留用户上次尺寸/位置与最大化状态。
- **G2**：四套阅读主题在 Windows 上页图与容器背景 RGB 完全一致；Android 阅读底色/加载占位与页图背景一致；原型色板同步。
- **G3**：Windows「阅读设置 → 排版」新增视图模式（单页/双页）与两个装饰开关（隐藏页缝/隐藏纸张边界）；单双页切换、窗口缩放、章节切换、进度/书签/搜索定位、选区/查词、缓存内存窗口全部有明确口径与验收项。

### 2.2 明确不做（本轮范围外）

- 第 3 项：页眉 `21:14 0.15%`、页脚 `95% 44,655 字 / 第13页/第14页 / 13/150` 的精简、对比度与信息重复问题，延后。
- 第 5 项：顶栏/底栏边缘热区、自动显隐、移动端唤出，延后。
- 不修改系统标题栏/窗口边框样式（不改无边框/自绘标题栏）。
- 不做 Android 双页视图，不新增 Android 视图模式入口。
- 不改排版引擎为多栏（`columns=2`）或流式多栏；不改数据库 schema。
- 不新增页间距滑杆、页面缩放、滚动模式双页、跨页选区（首版不跨页，列后续）。
- 不修改阅读页三点菜单/底栏结构。

---

## 3. 模块一：Windows 首次窗口尺寸与工作区自适应

### 3.1 常量与纯计算规则（Shell）

在 `apps/reader-desktop/src/layout.rs` 新增/调整（具体命名实施时按模块现状落位）：

| 常量 | 当前 | 目标 |
|---|---|---|
| `DESKTOP_DEFAULT_WIDTH` | `1280.0` | **`1050.0`** |
| `DESKTOP_DEFAULT_HEIGHT` | `800.0` | **`660.0`** |
| `DESKTOP_MIN_WIDTH/HEIGHT` | `720.0 / 520.0` | 不变 |
| `DESKTOP_MAX_WIDTH/HEIGHT` | `7680.0 / 4320.0` | 保留为安全上限，不再作为工作区适配依据 |
| `WINDOW_WORK_AREA_RATIO` | 无 | **`0.90`** |
| `WINDOW_VISIBLE_MIN_W/H`（恢复位置判定） | 无 | **`120 × 48` 物理像素**（标题栏可抓取） |
| `WINDOW_STATE_VERSION` | 无 | **`2`** |

首次启动（无有效用户状态）计算：

```text
work = 主显示器工作区（逻辑像素，已排除任务栏）
min_w = min(720, work.w)，min_h = min(520, work.h)        // 极小屏允许低于常规下限以不溢出
w = min(1050, floor(work.w * 0.90))
h = min(660,  floor(work.h * 0.90))
w = max(w, min_w)，h = max(h, min_h)
x = work.x + (work.w - w) / 2
y = work.y + (work.h - h) / 2
```

典型结果（工作区为扣除任务栏后的约值）：

| 显示器/缩放 | 逻辑工作区 | 首次结果（逻辑） | 物理外框约值 | 说明 |
|---|---|---|---|---|
| 1920×1080 @125% | ~1536×824 | `1050×660`，居中 `x≈243,y≈82` | ~`1312×825` | 对齐 Koodo 截图体感，不溢出 |
| 1920×1080 @100% | ~1920×1040 | `1050×660`，居中 `x≈435,y≈190` | ~`1050×660` | 留白充分 |
| 1366×768 @100% | ~1366×728 | `1050×655`，居中 | ~`1050×655` | 高度受 90% 工作区限制 |
| 1280×720 @100% | ~1280×680 | `1050×612`，居中 | ~`1050×612` | 不压任务栏 |
| 720×520 极小可用区 | 720×520 | `648×468`（允许低于常规最小） | — | 优先保证不出屏 |

> 说明：1080p @125% 的 `1536×824` 以 Windows 实际 `rcWork` 换算为准；`125%` 下 `1050×660` 逻辑窗口物理约 `1312×825`。

### 3.2 工作区能力归属：`xy-reader-platform`，不在 Shell 写 `cfg(windows)`

- 现状：`XY-ARCH-008` 规定 `cfg(target_os)` 仅允许在 `xy-reader-platform`；Slint 1.19 的 `Window` 只公开尺寸/位置/缩放与 `set_position`，**没有显示器工作区查询 API**。
- 方案：在 `crates/xy-reader-platform/src/` 新增平台能力（建议 `window_work_area.rs`，名称实施时定）：
  - 数据契约（平台无关）：`WorkArea { x: i32, y: i32, width: u32, height: u32, scale_factor: f32 }`（物理像素 + 缩放）；`WindowRect { x: i32, y: i32, width: u32, height: u32 }`。
  - API：`primary_work_area() -> Option<WorkArea>`、`work_areas() -> Vec<WorkArea>`、`monitor_scale_for_point(x,y)`（可选）、`work_area_for_rect(rect)`（用于恢复校验）。
  - Windows 实现：`windows-sys` 增补 `Win32_Graphics_Gdi`、`Win32_Foundation` feature；调用 `MonitorFromPoint(MONITOR_DEFAULTTOPRIMARY)` / `MonitorFromRect`、`GetMonitorInfoW` 取 `rcWork`，`GetDpiForMonitor`（或窗口创建后 `GetDpiForWindow`）取 DPI 并除以 96 换算逻辑工作区；调用失败返回 `None`。
  - 非 Windows/查询失败降级：使用默认 `1050×660`，不做居中（不新增非 Windows 行为回归风险）；后续 Linux/macOS 可各自实现。
- 纯逻辑（`compute_initial_window_state`、`clamp_restored_window_state`、`migrate_window_state`）放在 `apps/reader-desktop/src/layout.rs` 或新 `shell/window_state.rs`，输入都是普通数值，便于 Linux 单测覆盖；Shell 只调用平台能力后把结果传入纯函数。

### 3.3 `window-state.conf` v2 格式与迁移

继续使用数据目录明文 key=value（便于诊断），新增字段：

```ini
version=2
width=1050
height=660
x=304          # 物理像素；仅在可选恢复位置时写入
y=102
scale_factor=1.25
maximized=false
route=...
# 其余既有导航字段保持原样（book_id / detail_key / ...）
```

保存规则：

- 仅在**非最大化**时写 `width/height/x/y/scale_factor`；最大化只写 `maximized=true`，不覆盖普通尺寸（沿用现有 `last_normal_width/height` 语义并补位置）。
- `x/y` 取 `window.window().position()` 的物理像素；`scale_factor` 取当前窗口缩放；退出或关闭请求时一次性写入。
- 最大化恢复维持现有做法：首帧之前不调用 `set_maximized`，首帧后 `set_maximized(true)`，并在最后一次普通尺寸/位置基础上恢复。

启动恢复规则（按顺序）：

1. **读取版本**：`version=2` 正常恢复；无 `version` 视为 v1 旧状态。
2. **v1 → v2 迁移**：
   - 若 `width/height` 在旧默认 `1280×800` 的 `±2%` 容差内（即 `1254.4–1305.6 × 784–816`），判定为“未自定义的旧默认”，替换为首次默认 `1050×660` 并居中；保留导航字段（`route/book_id/detail_key/...`）。
   - 否则视为用户自定义尺寸：保留，但按当前工作区执行 90% 上限收缩；没有位置信息，居中。
   - 迁移完成后仅在下一次正常保存时写入 `version=2`；读完旧文件不立刻覆盖导航以外的用户状态。
3. **尺寸 clamp**：
   - 工作区最大值 `max_w = floor(work.w * 0.90)`、`max_h = floor(work.h * 0.90)`；
   - 常规最小 `min_w = min(720, work.w)`、`min_h = min(520, work.h)`；
   - 若 `max_w >= min_w`：`w = saved.w.min(max_w).max(min_w)`；否则（极小屏）`w = max_w`；高度同理。
4. **位置校验**：仅当 `version=2` 且 `x/y` 存在时尝试恢复位置。把保存的物理窗口矩形（宽高按保存的 `scale` 换算）与当前 `work_areas()`（物理坐标）求交；任一显示器上可见区域达到 `120×48` 物理像素则接受该位置；否则丢弃 `x/y`，在主显示器工作区居中。跨显示器缩放变化时按 `new_scale / saved.scale_factor` 缩放窗口尺寸和相对位置，再执行 clamp。
5. **最大化**：保持 `maximized` 且普通尺寸按上面规则计算；不因最大化时的屏幕尺寸污染普通窗口记忆。

### 3.4 创建与观察流程调整

- `main.rs`：`load_window_memory` 返回解析后的 `WindowMemory`；在创建窗口前调用纯函数结合平台工作区得到 `initial placement`；`reader_viewport_size` 使用最终逻辑宽高（与现有流程一致）。
- `shell/window.rs::create_window`：
  1. `ReaderSliceWindow::new()`；
  2. 设置 `logical size`（最终逻辑宽高）；
  3. 若 placement 有位置，`window.window().set_position(slint::WindowPosition::Physical(...))`；否则不设位置，由平台/居中结果决定；
  4. 现有 `install_window_observer` 继续 100ms 轮询更新 `LayoutClass`、最大化/普通尺寸、稳定 3 tick 后重排阅读视口；新增位置跟踪仅用于保存，避免每 tick 写盘。
- 不改变 `LayoutClass` 断点（`<600 / <840 / <1200 / <1600 / else`），`1050` 逻辑宽度落到 `Expanded`（`840–1199`），侧栏+内容仍有合理布局；需在 Windows 实测书架/发现/订阅/阅读页在 `1050×660` 下的可用性，如有局部溢出按既有断点规则修复，不在本方案扩大断点。

### 3.5 模块一验证

- 纯函数单测：
  - `1920×1080@125%` 工作区 `1536×824` → `1050×660`、`x=243,y=82`；
  - `1280×680` → `h=612`；
  - 极小工作区 `600×480` → 不超过 `600×480` 且仍可创建；
  - v1 `1280×800` 精确/容差内 → 迁移为 `1050×660` 并保留导航字段；v1 `1000×700` 保留；
  - v2 位置完全离屏 → 丢弃坐标居中；部分可见 → 接受；
  - 最大化状态不覆盖普通宽高。
- Windows 真机验收：1080p@125% 首次打开窗口完整可见、居中、底部不压任务栏；拖到副屏/拔掉副屏重启不出屏；最大化后还原尺寸正确；旧配置文件首次启动迁移正确。

---

## 4. 模块二：阅读背景统一（Windows + Android 底色同步）

### 4.1 唯一真源与色值表

以 `crates/xy-reader-render/src/lib.rs::RenderTheme` 的 `background` 为唯一真源，壳/原型必须逐项相等（不得四舍五入或“接近”）：

| 阅读主题 | 主题枚举 | 页图/容器底色（真源） | 页图墨色 `ink` | 当前桌面 `reader-bg` | 目标桌面 `reader-bg` | 备注 |
|---|---|---|---|---|---|---|
| 米白 | `ReadingTheme::Paper` | `#F5EFE3` | `#2B2B2B` | `#F7F3EA` | **`#F5EFE3`** | 消除单栏两侧轻微色差 |
| 护眼 | `ReadingTheme::EyeCare` | `#F2E8D5` | `#3B322A` | `#EADFC7` | **`#F2E8D5`** | 当前偏黄偏差最大 |
| 墨夜 | `ReadingTheme::Dark` | `#121417` | `#E6E1D8` | `#1B1A17` | **`#121417`** | 当前偏暖棕 |
| 豆沙 | `ReadingTheme::Bean` | `#F0E2DC` | `#5B403A` | `#F0E2DC` | `#F0E2DC` | 已一致，保持 |

### 4.2 Windows 改动点

- `apps/reader-desktop/ui/theme.slint`：`reader-bg` 按 `theme-index` 改为上表目标值；补充（或复用）页面装饰 token：
  - `reader-page-border`：纸张边界描边色（米白 `#E2D6C3`、护眼 `#DDCDB6`、墨夜 `#2A2E34`、豆沙 `#E0CDD5`；具体值实施时可从 `ink` 12% 派生，但需同步设计规范表）；
  - `reader-page-shadow` 或统一 `0 2px 10px rgba(0,0,0,0.06)`；
  - `reader-seam`：页缝线色（米白 `#D8CCB8`、护眼 `#D2C0A5`、墨夜 `#252A30`、豆沙 `#D9C2CB`）。
  - 不改变 `reader-ink`、`reader-muted`、chrome 卡片色（`reader-panel`/`reader-border`）与书架全局 token。
- `apps/reader-desktop/ui/pages/ReaderPage.slint`：
  - 阅读页根容器/页图外背景使用 `reader-bg`；顶部/底部 chrome 的渐变底色继续用 `reader-bg`；`reader-page-frame`/视口无独立底色。
  - 页图仍由光栅渲染输出，不在 Slint 重绘页图底色。
- `apps/reader-desktop/ui/pages/SettingsPage.slint` / 阅读主题卡片色板（若有硬编码 swatch）：同步为 canonical 四色，避免设置里看到的颜色与阅读页不一致。
- iOS/Android 不引入桌面视图模式；`ReaderSettings.reading_theme` 继续共享枚举。

### 4.3 Android 底色同步（仅背景）

- Android 阅读页当前以页图铺满，但主题选择卡/加载占位/安全区/页图未覆盖时仍可能出现 `#EFE8DC`、`#E7E1CE`、`#151916` 等旧色。将 Android 阅读容器/占位底色与主题卡同步为 canonical：米白 `#F5EFE3`、护眼 `#F2E8D5`、墨夜 `#121417`、豆沙 `#F0E2DC`。
- 不修改 Android 阅读行为、不新增视图模式入口；Android 始终单页。
- 原型同步：
  - `ui-prototype-paper-ink-integrated-v1.html`：`.impl-reader` 的 `paper/eye/night/bean` 背景与主题卡 swatch 已改为 canonical；
  - `ui-prototype-paper-ink-android-v1.html`：reader 四主题背景与主题卡 swatch 已改为 canonical（不添加双页控件）。

### 4.4 验收

- 四套主题在 Windows 阅读页分别截图取色：页图内部背景像素与页图外侧/窗口容器像素 RGB 完全一致（允许抗锯齿边缘除外）。
- 切换主题、进入/退出设置抽屉、缩放窗口、单/双页切换后无闪色差条。
- Android 原型/真机主题卡与阅读底色一致；不出现“米白背景旧值 `#EFE8DC`”。
- 保持既有正文对比度（米白 `#2B2B2B` on `#F5EFE3`、护眼 `#3B322A` on `#F2E8D5` 等与原页图一致，不新增无障碍回归）。

---

## 5. 模块四：双页视图与页缝/纸张边界设置（Windows 主要范围）

### 5.1 术语与数据模型

在 `crates/xy-reader-model/src/reader/reader_settings.rs` 扩展 `ReaderSettings`（`#[serde(default)]`，旧 JSON 缺字段自动取默认，不需 schema 迁移）：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReaderViewMode {
    Single,
    Double,
}

impl Default for ReaderViewMode { fn default() -> Self { Self::Single } }

// ReaderSettings 新增：
pub view_mode: ReaderViewMode,      // 默认 single；UI 文案「视图模式」
pub hide_page_seam: bool,           // 默认 false；UI 文案「隐藏页缝」
pub hide_page_border: bool,         // 默认 false；UI 文案「隐藏纸张边界」
```

- `ReaderSettingsFeature` 新增 `set_view_mode(ReaderViewMode)`、`set_hide_page_seam(bool)`、`set_hide_page_border(bool)`，沿用现有 `update` 持久化 `reader.settings` 路径；保存失败保留旧值并走现有安全错误提示。
- `reset_defaults()` 将三项重置为 `single / false / false`。
- 与 `PageTurnMode` 关系：`PageTurnMode`（覆盖/左右滑动/上下滚动）不删除、不新增枚举；`scroll` 模式下视图模式按钮禁用，但保存值保留，切回分页后恢复。

### 5.2 排版设置 UI（对齐 Koodo 风格，UI 文案按要求）

位置：`apps/reader-desktop/ui/components/ReaderLayoutSettings.slint` 的「排版」子页**顶部**，位于「字号与字间距」之前：

```text
排版
┌─────────────────────────────────────────────┐
│ 视图模式                                     │
│ ┌───────────────┬───────────────┐           │
│ │   ▭ 单页      │   ▭▭ 双页     │           │  ← 两枚分段按钮，单选；图标示意单页/对开
│ └───────────────┴───────────────┘           │
│ ┌────────────────────┬────────────────────┐ │
│ │ ☐ 隐藏页缝          │ ☐ 隐藏纸张边界     │ │  ← 两枚独立开关按钮；激活=已隐藏
│ └────────────────────┴────────────────────┘ │
│ 页缝与纸张边界仅双页视图可用。               │  ← 动态说明
│                                             │
│ 字号与字间距                                 │
│ ...既有控件保持不变...                       │
└─────────────────────────────────────────────┘
```

交互与状态：

- **视图模式**：`单页` / `双页` 两枚按钮（`ReaderSettingsSheet` 复用现有 `ir-seg` 风格；`ReaderPage` 侧以 Slint 组件实现，禁止新业务状态落 Slint）；默认 `单页`，高亮当前项；点击即保存并触发重排。
- **隐藏页缝 / 隐藏纸张边界**：位于视图模式下方同一行两列（窄宽可换行/上下两行）；独立 toggle 按钮，`aria-pressed`/激活高亮表示“隐藏生效”；默认均关闭（页缝与边界都显示）。
- **禁用态**：
  - 当前视图为 `单页`：两枚装饰按钮禁用并变淡，但仍可见（保留位置，用户知道存在该能力）；说明文案「页缝与纸张边界仅双页视图可用。」；保存的隐藏值不清除。
  - `翻页模式 = 上下滚动`：视图模式与两个装饰按钮全部禁用；说明文案「上下滚动模式下视图模式、页缝与纸张边界不可用。」；当前生效按单页滚动渲染。
  - 双页 + 窗口宽度 `< 840` 逻辑像素：装饰按钮仍可按保存值显示但实际按单页临时显示；说明文案「窗口较窄，双页已临时按单页显示；拉宽窗口后恢复双页。」（与 §5.4 自动回退一致）。
- **立即生效**：不提供“应用”按钮；切换视图模式/装饰后立即更新阅读页并持久化；`重置阅读设置` 包含恢复三项默认。
- **布局设置页滚动**：新增 4 行后仍保持设置抽屉内部滚动，不挤压原有滑杆/对齐/页边距项。

### 5.3 双页排版与渲染几何

#### 5.3.1 原则：单页栏宽分页 + 壳层成对显示

不上 `xy-text` 多栏排版（`XY-SPEC-002` 现有 `columns=1` 与 `Parley` 单栏分页保持不变），而是：

- 双页模式下，把每页排版视口宽度改为“对开单页宽”，`xy-text` 照常输出每页 `PageScene`、`ChapterLayout.pages` 与页图；页数变为单页模式下的约两倍。
- 桌面 Binder 连续渲染当前对开两页（左 `p=2k`、右 `2k+1`），Slint 并排显示；翻屏以“对开跨页”为单位步进 2 页。
- 这样书签/进度锚点、搜索定位、选区几何、缓存键都继续基于单页 `page_index`，不需要重写排版器。

#### 5.3.2 视口常量与计算公式

在 `apps/reader-desktop/src/layout.rs` 新增：

```rust
pub(crate) const READER_SPREAD_GAP: f32 = 28.0;          // 双页页缝/间距，逻辑像素
pub(crate) const READER_SPREAD_SIDE_MARGIN: f32 = 24.0;  // 对开左右外边距
pub(crate) const READER_DOUBLE_PAGE_MAX_WIDTH: f32 = 620.0; // 单页排版视口上限（含排版左右边距）
pub(crate) const READER_SPREAD_MAX_WIDTH: f32 = 1268.0;  // 2*620 + 28
pub(crate) const READER_DOUBLE_MIN_WINDOW_WIDTH: f32 = 840.0; // 低于此宽度临时回退单页
```

`reader_viewport_size(window_width, window_height)` 保持单页口径：`w = clamp(window_width, 320, 768)`、`h = (window_height - 84).max(220)`。

新增 `reader_spread_viewport_size(window_width, window_height)`：

```text
total_avail = min(window_width - 2*24, 1268)
page_w = clamp(floor((total_avail - 28) / 2), 320, 620)
page_h = (window_height - 84).max(220)
```

典型结果：

| 窗口逻辑尺寸 | 单页视口宽 | 双页每页视口宽 | 说明 |
|---|---|---|---|
| `1050×660`（新默认） | `768`（内容列 720） | `487` | 两页各约 24 字/行 @17px，接近 Koodo 截图密度 |
| `1280×800` | `768` | `602` | 宽裕双页 |
| `1360+` | `768` | `620`（上限） | 对开总宽 1268 |
| `840×520`（双页下限） | `768` | `382` | 可用但较窄，再窄回退单页 |
| `720×520` | `720` | 临时回退单页 | 保持可用性 |

#### 5.3.3 页配对、翻屏与页码

- 页配对（从 0 起）：跨页索引 `spread = floor(page_index / 2)`；左页 `2*spread`，右页 `2*spread+1`；若右页超出 `page_count - 1`，右页留空（仅显示空白纸/空白区域，不重复正文）。
- 翻屏：左右点击区/方向键/底栏上下屏按钮在双页模式下按 `±2` 页；上一跨页/下一跨页到达章首/章末按既有自动切章规则处理（切章后落到新章对应首/末跨页）。
- 页码显示：
  - 开页状态显示 `第 1–2 / N 页`；最后一跨页只有左页时显示 `第 N / N 页`；
  - 进度比例按可见最右页 `min(2k+1, page_count-1)` 的 `(right+1)/page_count` 计算，或统一用章节字符偏移投影进度，实施时保持投影函数唯一来源；不允许单/双页切换时进度条百分比突变到错误位置。
- **重锚（关键）**：单页 ↔ 双页切换会改变每页宽度，页数/页码不可作为恢复依据；必须按当前可见首字符的章节字符偏移（或既有 `anchor_support` 的原文锚点）重排后定位到包含该偏移的页，再计算跨页。切换视图模式、从设置抽屉关闭返回阅读页均不丢当前位置。
- 书签、阅读搜索、目录定位：定位到目标 `page_index` 后打开其所属跨页 `spread = page_index / 2`；书签只在会话/磁盘记录 canonical `page_index`，不存跨页索引；显示/跳转时映射到跨页。
- 章节切换/退出重进：沿用按字符偏移保存进度，双页恢复后定位到包含偏移的跨页。

#### 5.3.4 单/双页切换与缓存失效

- `view_mode` 改变导致每页排版视口宽度改变：调用 `host.update_reader_viewport(page_w, page_h)` 并重排当前章；同时清空当前章几何窗口与分页位图窗口（`clear_geometry_window` / `reset_reader_memory` 或等价路径），避免旧页宽几何/位图串页；相邻章预排按新视口重建/重新调度。
- 渲染缓存键继续覆盖布局指纹、视口宽高、主题、DPR、字体/繁简指纹与视图模式（单页/双页实际只改视口宽高，需确认指纹包含视口，现有布局缓存键包含 `viewport`；实施时补测试断言旧键不命中）。
- 装饰开关（`hide_page_seam`/`hide_page_border`）只改变 Slint 层的 gap/描边/阴影属性，**不触发**排版、页图重渲染、几何/位图缓存失效或锚点变化；切换即时（单帧内完成）。
- 双页页图本身仍渲染单页内容，不含页缝/纸张边界；页图背景与容器同色（模块二），因此隐藏装饰时不会出现“白边残留”。

### 5.4 视口窄宽自动回退

- 持久化的 `view_mode=double` 在窗口宽度 `< 840` 逻辑像素时，**有效显示**临时回退为单页：排版视口改回单页宽度 `reader_viewport_size`，并按字符偏移重锚；不修改 `ReaderSettings.view_mode` 保存值。
- 回到 `≥840` 后自动恢复双页并再次按锚点重排；`irSyncLayoutUi` 说明文案提示（见 §5.2）。
- 目的：避免 `720×520` 最小窗口下每页仅 ~322px 宽导致行宽过窄，同时不反复改写用户偏好。

### 5.5 渲染投影与 Slint 结构（遵守 `XY-ARCH-008` 边界）

`ReaderUi` 新增只读投影（具体属性命名实施时按 `ui_model` 约定微调，语义不得变）：

- `reader-view-spread: bool` — 当前实际是否双页显示（含窄宽回退后结果）；
- `reader-page-image-left`（或沿用 `reader-page-image` 作为左页/单页）+ `reader-page-image-right: image`；
- `reader-cells-left` / `reader-cells-right: [ReaderCharCell]`（或带 `page` 字段的合并模型，见下）；
- `reader-hide-page-seam: bool`、`reader-hide-page-border: bool`；
- `reader-spread-gap: length`（默认 28px；隐藏页缝时由 Slint 层置 0）；
- `reader-page-label` 已有则复用/由 Binder 投影 `第 1–2 / 12 页`。

Binder 改动（`apps/reader-desktop/src/bindings/reader.rs`、`reader_memory.rs`）：

- `rebuild_reader_page` 拆出单页渲染函数，双页分支依次渲染 `left=2*spread`、`right=2*spread+1`（若存在），分别投影页图与单元格；右页不存在时投影空图/空 cells。
- `ReaderPageGeometry` 的单元格坐标仍为各自单页坐标；Slint 侧按“页容器内坐标 + 页容器原点”做选区/查词命中，因此需要把每页 cells 分开或为 `ReaderCharCell` 增加 `page_side`（0 左/1 右）；推荐沿用两个模型分别投影，避免修改既有 62 项模型。
- 选区/查词：
  - 首版仅允许在**同一页内**选择；从某页开始长按/拖动超出该页边界时钳制到该页，不跨页选择正文（跨页选区列后续，保持现有选区/词典契约不回归）。
  - 单击/点击空白区域不误触；页内坐标换算到 `ReaderTextLayout` 时减去页容器左/上偏移。
- 书签/进度/搜索/目录：继续走既有 Anchor/章节字符偏移接口；双页时 UI 显示范围文案，底层 canonical `page_index` 不变。
- 内存窗口：双页当前跨页的 2 张原图属于当前窗口原图集合；相邻跨页保持 0.5× 缩略图策略；`PagedBitmapCache` 预算沿用 Phase 5（32 MiB 目标）不擅自提高；超预算时先返回缩略占位再按既有 `reader_page_upgrade` 升级。需新增“跨页切换时 left/right 两页同步升级/取消旧定时器”的代次校验，避免旧右页覆盖新跨页。
- 滚动模式：`settings.page_turn_mode == Scroll` 时继续走连续布局渲染，`reader-view-spread=false`，不调用双页分支。

Slint 装饰绘制（`apps/reader-desktop/ui/pages/ReaderPage.slint` 或抽 `ReaderSpreadFrame.slint`）：

```text
阅读页画布背景 = reader-bg
单页：现有 Image（最大 720 内容列）居中，无页缝/纸张边界
双页：horizontal-box centered, spacing = 隐藏页缝 ? 0 : 28px，clip=false
  ├─ 左页容器（宽 page_w，高 page_h）
  │    background: reader-bg
  │    border: 隐藏纸张边界 ? 0px : 1px solid reader-page-border
  │    drop-shadow: 隐藏纸张边界 ? none : 0 2px 10px rgba(0,0,0,0.06)
  │    Image(page-image-left) + cells 命中层
  ├─ 页缝（居中 1px reader-seam，隐藏页缝时 invisible；不占布局宽度）
  └─ 右页容器（同左；空页时仅空白纸/空容器，显示规则同左）
```

- 页缝隐藏只收缩页面间距，不改变每页排版宽度（因此不重排）：两页内边缘向中心靠拢，外层容器仍居中；纸张边界隐藏只移除描边/阴影；两者相互独立、可同时开启。
- 页容器 `clip: true` 保证文本不溢到页间；装饰元素不参与点击/选区命中（`pointer-events` 语义在 Slint 用不可交互容器/下层处理）。
- 所有颜色、间距、圆角使用 `theme.slint` token，不在 `ReaderPage.slint` 硬编码十六进制颜色；`app.slint` 行数保持 ≤760，若新增逻辑较多拆独立组件。

### 5.6 模块四验证与验收

自动化（不依赖 GUI）：

- `ReaderSettings`：旧 JSON 缺 `view_mode/hide_page_seam/hide_page_border` 反序列化默认 `single/false/false`；round-trip 保持；非法枚举值回退 `single`；`reset_defaults` 重置三项。
- `layout.rs`：`reader_spread_viewport_size` 对 `1050×660 / 1280×800 / 840×520 / 720×520` 的输出与上表一致；`<840` 有效视图回退单页。
- Binder：双页页配对 `0/1, 2/3, ...` 与末页单页；右页越界投影空图；装饰开关变化不调用页图重建（用调用计数/代次断言）；切视图/切章清几何与位图并重锚。
- `XY-SPEC-003` 契约字段清单与 `ReaderUi` 实际属性/回调一致；`ui_gate`/`engine_gate` 通过。

Windows 真机/原型验收：

- 1080p@125% `1050×660` 窗口打开阅读页 → 设置 → 排版：顶部见「视图模式」单页/双页及下方「隐藏页缝」「隐藏纸张边界」按钮；默认单页、两装饰按钮禁用。
- 切到双页：阅读页显示左右两页，中间有 28px 页缝+1px 中线，每页有 1px 纸张边界+轻阴影；页码 `第 1–2 / N 页`；左右翻屏跨 2 页；最后一页右侧为空白/仅左页。
- 开启隐藏页缝：间距收拢、中线消失，正文不重排、页码不变；开启隐藏纸张边界：描边/阴影消失，底色与容器无缝；两者同时开启仍不重排。
- 切换单页/双页：不丢当前阅读位置（按字符偏移重锚）；书签/搜索定位打开正确跨页；选词/查词在各自页内正常；切到上下滚动按钮禁用，切回恢复原视图偏好。
- 窗口拉到 `<840` 自动单页并提示，拉宽自动恢复双页；关闭重开保持视图模式与隐藏开关，重置设置恢复默认。
- 主题四色：页图内外背景 RGB 相等，双页隐藏边界后无残留异色；Android 原型色板同步通过。

---

## 6. 实施切片与影响文件

| 阶段 | 内容 | 主要文件 | 完成标准 |
|---|---|---|---|
| Phase 0（本轮） | 方案 + 规范 + 原型同步 | 本文件、`XY-DESIGN-005/006/008`、`XY-ARCH-008`、`XY-SPEC-002/003/004`、两个原型 HTML、总索引 | 文档/原型一致；不改生产代码/依赖/schema |
| Phase 1 | 窗口尺寸与工作区能力 | `xy-reader-platform` 新增工作区模块与 Cargo feature；`layout.rs` 纯函数；`shell/window.rs`、`main.rs`、`ui/app.slint`；`XY-IMPL-*` 记录 | 单测 + Windows 1080p@125% 真机通过 |
| Phase 2 | 阅读背景统一 | `ui/theme.slint`、`ReaderPage.slint`、主题卡片 swatch、Android 主题 token/占位（若 Android 代码在仓内） | Windows 四主题像素采样一致；Android 色板一致 |
| Phase 3 | 设置模型与排版页 UI | `xy-reader-model`（`ReaderViewMode` + 三字段 + 单测）、`xy-reader-app::ReaderSettingsFeature`、`ReaderUi` 投影/回调、`ReaderLayoutSettings.slint`、`ReaderSettingsSheet.slint` | 设置保存/恢复/重置/禁用态通过；UI 契约同步 |
| Phase 4 | 双页排版视口与页图渲染 | `layout.rs`、`bindings/reader.rs`、`reader_memory.rs`、`ReaderPage.slint`（双页容器/装饰）、`PagedBitmapCache` 当前窗口适配 | 双页显示/翻屏/重锚/空页/缓存清理通过 |
| Phase 5 | 选区/书签/搜索与内存窗口收口 | `reader_page.rs` 坐标、`bindings/reader.rs` 选区、`reader_page_upgrade.rs` 代次、测试证据 | 同页选区/查词、书签/搜索/进度、双页升级无串帧 |
| Phase 6 | 回归与文档收口 | 全 workspace 测试、`ui_gate`/`engine_gate`、Windows 真机截图、`XY-IMPL-*`、总索引 | 验收清单全通过后关闭计划 |

依赖注意：Phase 1 若在 `xy-reader-platform` 使用 `GetMonitorInfoW`/`GetDpiForMonitor`，需在现有 `windows-sys` 依赖补 `Win32_Graphics_Gdi`、`Win32_Foundation` 特性；属于 Windows 平台层依赖，不新增跨平台 crate，不改变依赖方向。

---

## 7. 风险与缓解

| 风险 | 影响 | 缓解 |
|---|---|---|
| Slint 1.19 无工作区 API，Win32 DPI 换算偏差 | 启动窗口仍略偏/略大 | 平台层返回物理工作区+DPI，纯函数换算逻辑单测覆盖；Windows 1080p@100/125/150% 真机实测；失败安全降级默认 `1050×660` |
| 双页切换改变页宽导致阅读位置跳变 | 体验断裂 | 统一用章节字符偏移锚点重排；切换前记录锚点、重排后定位包含锚点的跨页 |
| 双页缓存峰值上升 | 内存回归 | 沿用 32 MiB 分页位图预算与缩略占位升级；当前跨页两张原图纳入同一窗口，不无条件扩大预算；实测 RSS |
| 双页右页升级/章节切换旧任务覆盖新画面 | 闪回旧页 | 沿用 generation + 书/章/视图/页键复核；取消旧升级定时器；新增双页代次测试 |
| 选区/查词坐标在左右页错位 | 选词错字 | 每页独立 cells + 页容器原点换算；首版限制同页选区；左右页命中加单测 |
| 装饰开关触发布局重排 | 画面跳动 | 页宽计算与页缝/边界 token 解耦；装饰只改 Slint gap/描边/阴影；Binder 调用计数测试断言不重建页图 |
| 旧 `window-state.conf` 异常导致启动出屏 | 老用户无法操作 | v2 迁移 + 工作区可见性校验 + 越界居中；保留导航恢复字段 |
| 与 `XY-PLAN-025` 缓存实现冲突 | Phase 5 档案混乱 | 复用现有几何/位图缓存接口，清窗口入口不新增第二套缓存；实施记录单独编号并回写本方案 |

---

## 8. 文档与原型同步清单（Phase 0 已完成）

- 新增本方案：`docs/plan/XY-PLAN-026_窗口尺寸与阅读背景及双页视图实施方案_v1.0.md`。
- `docs/design/XY-DESIGN-005`：追加窗口默认尺寸、工作区自适应、状态迁移与验收补充。
- `docs/design/XY-DESIGN-006`：追加「补充 9」阅读背景 canonical、设置 → 排版视图模式/隐藏页缝/隐藏纸张边界 UI、双页视觉规格与验收。
- `docs/design/XY-ARCH-008`：追加边界说明（工作区能力归 `xy-reader-platform`；视图模式设置归共享 model/app；双页装饰归桌面 Shell/Slint）。
- `docs/spec/XY-SPEC-002`：追加 §13 双页视图排版口径（单页分页 + 配对显示、视口公式、非多栏）。
- `docs/spec/XY-SPEC-003`：§2.13.4 追加视图模式投影/回调与 `ReaderSettings` 字段补充。
- `docs/spec/XY-SPEC-004`：追加对应验收项（计划目标态）。
- `docs/design/XY-DESIGN-008`：补记 Koodo `View mode / Page gap / Show page border` 与默认窗口实现证据，注明仅参考。
- 原型：
  - `docs/design/ui-prototype-paper-ink-integrated-v1.html`：四主题底色改 canonical；阅读设置 → 排版顶部新增视图模式（单页/双页）+ 隐藏页缝/隐藏纸张边界按钮；双页原型显示双页容器、页缝、纸张边界、窄宽回退提示；禁用态与重置逻辑同步。
  - `docs/design/ui-prototype-paper-ink-android-v1.html`：仅同步四主题阅读背景与主题卡色板（不添加双页/视图模式）。
- 文档总索引：登记 `XY-PLAN-026` 与本次同步，更新当前焦点说明。

---

### 8.1 实施状态（2026-12-30，`XY-IMPL-073`）

- 已在工作区落代码（未提交 Git）：窗口工作区与 `window-state.conf` v2、Windows 阅读背景 token、`ReaderViewMode` 设置、排版页视图模式/隐藏页缝/隐藏纸张边界 UI、双页渲染/缓存/翻页/页码与同页选区隔离，并按门禁拆分文件。
- 已通过：`ui_gate`（`app.slint=759`，0/0）、`engine_gate`（v1.6，0/0）、`cargo fmt --all -- --check`、共享层 `xy-reader-model/render/platform/app --lib` 单测、桌面 `cargo check --tests`。
- 未完成/偏差（详见 `XY-IMPL-073 §3–§6`）：①「隐藏页缝/隐藏纸张边界」已按 `XY-IMPL-074` 改走 `run_decoration_action` 轻量路径（仅保存设置 + 更新两个 Slint 布尔属性，不调用 `commit_settings`/`sync_reader_settings`/`rebuild_reader_page`），代码已符合“不重排/不重建”，待运行态/真机复验；②桌面测试二进制因环境链接 OOM 未运行，`window_tests` 5 项/`layout_tests` 8 项与 Windows 真机未验收；③跨屏 DPI 缩放未实现；④双页书签/搜索/目录与跨页选区边界未专项验证；⑤Android 仅原型同步，生产代码未同步 canonical 背景；⑥`XY-SPEC-003 §2.13.4` 命名已按实际接口修正。计划保持**实施中/未关闭**。

## 9. 待确认事项

1. 双页页宽上限 `620` 与页缝 `28` 是否符合观感；若需要可在实施前调整常量而不改架构。**（实施按默认值落地，用户未另行调整）**
2. 窗口恢复位置在跨屏 DPI 混合场景的精度要求：本方案首版按“可见即接受、不可见居中”处理，是否接受该边界。**（实施按此边界，但未做 new_scale/saved_scale 尺寸缩放；如要求跨屏精确缩放需另补）**
3. 双页首版仅同页选区是否可接受；跨页选区如需要可另立后续切片。**（实施按同页选区落地，未专项验证跨页拖选边界）**
4. `window-state.conf` 的 `version=2` 迁移对旧默认 `1280×800` 采用 ±2% 容差，是否确认。**（实施按 ±2% 落地）**

---

## 10. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-29 | 首次发布：只覆盖原汇总第 1、2、4 项；明确第 3、5 项延后；同步窗口尺寸/背景/双页视图方案、规范与原型；未改生产代码/依赖/schema |
