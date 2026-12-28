# XY-IMPL-050：UI 改造 Phase 6A 阅读设置拆分子页与排版控件实现记录 v1.0

- **日期**：2026-12-26
- **状态**：已完成（Phase 6A；下一步 Phase 6B 阅读搜索/缓存/日志浮层，或按计划与 Phase 7 顺序推进）
- **依据**：`XY-PLAN-016 v1.0（补充 9）`、`XY-ARCH-008 v1.0`、`XY-DESIGN-005 v1.0`、`XY-DESIGN-006 v1.0（补充 5）`、`XY-SPEC-003 v1.5（补充）`、`XY-PLAN-015 v1.0（补充 2）`、整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`
- **证据**：`docs/test/evidence/ui-redesign-20261226/phase6a_readersettings.md`、`docs/test/evidence/ui-redesign-20261226/phase6a-reader-settings/`（21 张）

## 1. 目标与范围

按整合原型与 `XY-PLAN-016 Phase 6A` 将阅读设置从单页 360px 抽屉拆为「首页 + 阅读主题 / 字体 / 排版 / 简繁设置 / 翻页模式」五子页：首页 5 入口 + 摘要 + 重置；子页显示返回箭头 + 子页标题 + 关闭按钮；排版子页包含字号、字间距/行间距/段落间距三行统一滑杆、首行缩进开关、对齐方式 4 段、正文/页眉/页脚四边边距，并在底部诚实标注未接线预览参数。

只改 UI 组件/装配、Binder 投影、会话状态与既有 `ReaderSettings` 消费链（含新增豆沙主题枚举与渲染映射），不改 Core/Data/Feature 业务语义与 schema；不新增 Route/Overlay；既有换源/目录/书签/词典/字体详情行为不回归。已接线项必须真实生效，未接线项只做本地 UI 预览并明确标注，不伪装已作用于正文。

## 2. 布局与交互口径

- **抽屉容器**：右侧悬浮抽屉沿用 `width = min(360px, width - 24px)`、`x = width - drawer-width - 16px`、`y=16`、`height = height - 32px`、圆角 22、`Theme.overlay-medium` 遮罩；各子页在 `ScrollView` 内，880×640 / 720×520 下可内部滚动到底部，不溢出窗口。
- **首页**：标题「设置」+ 关闭按钮；5 个入口行（图标 + 标题 + 当前值摘要 + ›）：阅读主题、字体、排版、简繁设置、翻页模式；摘要随当前状态实时更新（主题名 / 当前字体名 / `字号 N px · 行距 X.XX · 对齐方式` / `简繁 · 转换开启/关闭` / 当前翻页模式）；「恢复默认设置」调用既有重置回调；底部说明「字体、主题、字号、字距、行距、段距、缩进与简繁设置即时生效并保存在本机；对齐、页边距与自动翻页当前为界面预览。」。
- **子页头与返回**：进入任一子页显示返回箭头 + 子页标题 + 关闭按钮；子页内返回回到首页；Esc 在子页先回首页、再按 Esc/点关闭/点遮罩关闭抽屉并回阅读页；重新打开设置恒回首页（`reader-settings-page` 归 0）。
- **阅读主题子页**：4 张主题卡（米白默认、护眼、墨夜、豆沙），选中卡带描边与 ✓；说明仅改变阅读页背景与文字颜色，不影响书架；点击主题调用既有主题切换并 toast「已切换阅读主题：名称」；豆沙新增色板（reader-bg `#F0E2DC`、fg `#5B403A`、muted `#8A6E65`、panel `#FAF3F0`、border `#D9C1B8`、chip `#EAD5CD`、accent `#8A4F43`，阅读 chrome 同步豆沙粉系）并接通 `RenderTheme::bean()`。
- **字体子页**：抽出可复用 `ReaderFontPage`（字体选择标题、四来源固定顺序 FontOptionCard 列表、导入字体入口、导入说明、字体详情与内部返回）；保留底部字体弹层 `ReaderFontSettings` 兼容；字体选择/下载/导入/详情/删除沿用既有 Binder `font_catalog` 与回调，不虚构元数据或下载结果。
- **排版子页**：
  - 字号行：左侧「字号」+ 右侧 `A- / 当前 px / A+`，调用既有字号增减回调，持久化并触发正文重排。
  - 三行滑杆统一「名称 56px 左对齐 + 滑轨 flex + 数值 56px 右对齐」无小字说明；支持点击与拖动，键盘 Left/Right 单步、Home/End 最小/最大。
  - 口径：字间距范围 0–0.50em、步进 0.01em、默认 0，内部 0–50 对应 `em = value/100`，显示两位小数；行间距范围 1.00–3.00、步进 0.05、默认 1.60，内部 0–40 对应 `1.0 + step*0.05`；段落间距范围 0.00–3.00em、步进 0.10、默认 0.50，内部 0–30 对应 `em = step*0.1`；三者均已接入 `ReaderSettings`，改动即保存并重排正文。
  - 缩进行：显示「缩进 / 当前状态」，点击接既有首行缩进开关（0.0/2.0em 两态持久化），真实生效。
  - 对齐方式：左对齐/两端对齐/居中/右对齐 4 段本地预览，不写后端（`XY-PLAN-015` 后续排版接线消费）。
  - 页边距：正文/页眉/页脚三 tab + 上/右/下/左四格步进（0–120 px，默认 正文 28/28/24/24、页眉 12/6/24/24、页脚 6/12/24/24），三 tab 各自保留本地值；说明明确「页边距当前为界面预览，暂不改变实际排版」。
  - 底部说明「部分排版参数为界面预览，实际排版接线见 XY-PLAN-015 Phase 6+」；不宣称对齐/页边距/自动翻页已作用于正文。
- **简繁设置子页**：复用 `ReaderScriptSettings`（`show-title: false` 由抽屉头显示标题）：简体/繁体分段 + 繁简转换开关，默认简体 + 关闭；开启后简体模式自动 t2s、繁体模式自动 s2t，已在既有后端接线中真实生效并持久化；说明文案沿用规范；不恢复已删除的合规提示。
- **翻页模式子页**：覆盖翻页/左右滑动两项复用既有翻页模式接线；上下滚动为弱化项，点击 toast「上下滚动将在后续阶段提供」（对应 `XY-PLAN-015` Phase 7 独立阶段）；自动翻页开关为本地预览并 toast 说明，不伪装已接入真实翻页；底部统一说明。
- **ReaderPage 瘦身**：移除原设置内联块及仅旧块使用的本地组件，仅挂载 `ReaderSettingsSheet` 并转发全部设置回调；`ReaderPage.slint` 1686 → **1389 行**（下降 297 行），`app.slint` 705 行（≤760 门禁）。

## 3. 变更文件

| 类型 | 文件 | 说明 |
|---|---|---|
| 新增 | `apps/reader-slice/ui/components/ReaderSettingsSheet.slint` | 设置抽屉宿主：首页 + 5 子页、设置行/主题卡/翻页卡/开关行私有组件、子页头与返回、ScrollView、回调转发与可访问性/键盘焦点 |
| 新增 | `apps/reader-slice/ui/components/ReaderLayoutSettings.slint` | 排版子页：字号行、`LayoutSliderRow` 三滑杆、缩进行、`LayoutSegButton` 对齐 4 段、页边距三 tab 四格步进、底部预览说明 |
| 重构 | `apps/reader-slice/ui/components/ReaderFontSettings.slint` | 抽出可复用 `ReaderFontPage`（列表/导入/详情与内部返回）；原底部弹层 `ReaderFontSettings` 改在 ScrollView 内复用该页，保留兼容；内联返回按钮宽 70→90px 修复裁剪 |
| 修改 | `apps/reader-slice/ui/components/ReaderScriptSettings.slint` | 新增 `show-title` 属性（抽屉内隐藏组件自带标题，由抽屉头显示），供子页复用 |
| 修改 | `apps/reader-slice/ui/theme.slint` | 新增豆沙主题（theme-index=3）reader 色板/chrome 同步与 `reader-swatch-bean`、`reader-swatch-bean-ink`、`reader-swatch-dark-ink` token |
| 修改 | `apps/reader-slice/ui/pages/ReaderPage.slint` | 挂载 `ReaderSettingsSheet`、新增 `settings-page` 属性与 `set-reader-settings-page` 回调，删除旧设置内联块与 `ReaderSettingRow`/`ReaderSliderRow`/`ReaderThemeSwatch`；1389 行 |
| 修改 | `apps/reader-slice/ui/page_ui.slint` | `ReaderUi` 新增 `reader-settings-page`（in-out）与 `set-reader-settings-page(int)` |
| 修改 | `apps/reader-slice/ui/app.slint` | ReaderPage 装配绑定 `settings-page` 与 `set-reader-settings-page` 回调（705 行） |
| 修改 | `apps/reader-slice/src/bindings/settings.rs` | 豆沙主题 index 3 双向映射；字间距内部步进 0–50（em=step/100）并显示两位小数；行距 0–40 / 段距 0–30 口径保持 |
| 修改 | `apps/reader-slice/src/bindings/reader.rs` | `render_theme_for` 映射 `ReadingTheme::Bean → RenderTheme::bean()`；投影 `set_reader_settings_page`（抽屉关闭归 0）；`dismiss_top_overlay` 子页非 0 时先归零；打开设置先重置首页 |
| 修改 | `apps/reader-slice/src/app_state.rs`、`src/main.rs` | 新增 `reader_settings_page: i32` 会话状态并初始化 0 |
| 修改 | `apps/reader-slice/src/shell/overlay.rs` | 新增只读 `top_dismiss_target()` 供 Esc 判断最上层待关闭浮层 |
| 修改 | `apps/reader-slice/src/ui_model.rs` | 补齐 `set_reader_settings_page` / `get_reader_settings_page` / `on_set_reader_settings_page` / `invoke_set_reader_settings_page` 投影 |
| 修改 | `crates/xy-reader-model/src/reader/reader_settings.rs` | `ReadingTheme` 新增 `Bean` 变体（serde snake_case=`bean`）及测试覆盖 |
| 修改 | `crates/xy-render/src/lib.rs` | 新增 `RenderTheme::bean()`（背景 `[0xF0,0xE2,0xDC]`、墨色 `[0x5B,0x40,0x3A]`、分隔 `[0x9A,0x80,0x76]`、图像填充/描边暖粉系） |
| 修改 | `docs/design/XY-DESIGN-006_*.md` | §1.1 补设置抽屉首页+五子页结构与排版控件口径、豆沙主题、预览边界；§1.3 滚动模式入口口径对齐；补充 5 变更记录 |
| 修改 | `docs/design/XY-ARCH-008_*.md` | §11.1 登记 Phase 6A 组件拆分/装配与无新 Route/Overlay |
| 修改 | `docs/spec/XY-SPEC-003_*.md` | §2.13.4 补 Phase 6A UI 契约与 `ReadingTheme::Bean`/`RenderTheme::bean()`，追加变更记录 |
| 修改 | `docs/plan/XY-PLAN-016_*.md` | 升 `v1.0（补充 9）`，Phase 6A 标记完成、§12 对照表回填、§15 实施结果；下一步 Phase 6B |
| 修改 | `README.md`、`00-项目文档总索引.md` | 顶部/版本快照与文档地图同步 Phase 6A（索引 v4.73） |

## 4. 实测发现与修复

- **Slint `VerticalLayout` 内文字纵向拉伸**：子页中多个位于 `VerticalLayout` 的顶层 `Text`（主题页说明、排版页分组标题/说明、字体页说明、首页底部说明、翻页页「翻页方式」与底部说明）未设明确高度，导致内容不足一屏时文字盒被拉高、卡片掉到屏幕中部或出现大段空白；`vertical-stretch: 0` 无效，统一按既有组件惯例补显式高度（如 16/18/32/34px），修复后各子页紧凑贴合顶部。
- **横向 `HorizontalLayout` 加 `alignment: center` 挤压弹性子项**：首页行图标/文字/箭头居中坍缩，滑杆轨道宽度塌成 0、字号行堆积在中间、页边距 `− 28 +` 紧挤；移除外层横向布局的 `alignment: center`（保留内部纵向居中），恢复「图标左 + 文字居中段 + 箭头右」「名称 56px + 轨道 flex + 数值 56px」。同时在 `ReaderLayoutSettings.slint` 顶部注释纠正为「对齐、页边距为本地预览」，避免与底部说明矛盾。
- **翻页模式子页顶部大空白**：`翻页方式` 标签与底部说明缺少显式高度导致拉伸；补 `height: 16px / 32px` 后 4 项紧贴顶部。
- **字体详情返回按钮裁剪**：`ReaderFontPage` 内联「‹ 字体列表」按钮 `width: 70px` 过窄，文字左侧 chevron 被裁；改 `90px` 后完整显示（`1280x800-font-detail-back-fixed.png`）。
- **字距步进口径**：内部步进由 0–50 承接 0–0.50em 步进 0.01em，显示两位小数（`0.00 em`），避免旧 0.1em 步进与规范不一致。
- **预览文案诚实性**：页边距原说明「修改后按实际可用区域重新排版」会误导为已接线，改为「页边距当前为界面预览，暂不改变实际排版。」；对齐与自动翻页只做本地高亮/开关并保留底部统一说明。
- **Esc 与状态归零**：抽屉内子页 Esc 先回首页、再关抽屉；`sync_reader_overlays` 在抽屉关闭时把 `reader-settings-page` 归 0，重新打开恒为首页；`shell/overlay.rs` 新增只读 `top_dismiss_target()` 不改变现有 `OverlayStack` 关闭顺序。

## 5. 验证与证据

- `python3 tools/ui_gate.py`：通过，`ui_gate: app.slint=705 行；errors=0 warnings=0`。
- `taskset -c 0 cargo build -j 1 --manifest-path apps/reader-slice/Cargo.toml`：通过（最终 4m00s；仅既有 `ReaderPage.slint ReaderAction` 未使用警告）。
- `taskset -c 0 cargo test -j 1 --manifest-path apps/reader-slice/Cargo.toml`：`23 passed; 0 failed; 2 ignored`（ignored 为 live 字体下载与 Phase 6 性能基准）。
- 定向测试：`xy-reader-model` reader_settings **5 passed**；`xy-render` **12 passed**；`xy-reader-app --test r_appearance` **5 passed**。
- Xvfb 实测（fixture `/home/user/ui-p6a-data`，窗口 1280×800 / 880×640 / 720×520）：
  - 1280×800：设置首页 5 入口 + 摘要 + 重置 + 说明；主题子页 4 卡与豆沙切换真实生效 + toast；字体子页四来源/导入入口/思源宋体已下载使用中/详情返回完整；排版子页三滑杆对齐、字号 17→18、字距 0→0.24em、行距 1.60→2.20、段距 0.50→0.80em、缩进开关、对齐/页边距预览、页眉 tab 加号 12→13；简繁子页简体/繁体 + 转换开关真实改变正文；翻页子页覆盖/左右滑动/上下滚动（toast 提示）/自动翻页预览；关闭抽屉后阅读页真实重排并翻页；
  - 880×640：设置首页完整、排版子页内部滚动到底部说明；
  - 720×520：设置首页完整、排版子页内部滚动到底部、翻页子页上下滚动 toast。
  - 截图 21 张归档 `docs/test/evidence/ui-redesign-20261226/phase6a-reader-settings/`，步骤说明见 `phase6a_readersettings.md`。
- 重启恢复：豆沙主题、18px、字距 0.24em、行距 2.20、段距 0.80em、无缩进、繁体+转换开启、思源宋体在重启后保持；思源宋体文件落盘 11,626,108 字节且 `fonts.json` 记录 SHA-256 与 `active_font`，验证字体持久化与切换。

## 6. 取舍与已知边界

- **已接线真实生效**：阅读主题（含豆沙）、字体选择/下载/导入/详情/删除、字号、字间距、行间距、段落间距、首行缩进、简繁模式与转换、覆盖/左右滑动翻页模式、重置设置；均走既有 `ReaderSettings`/Binder 持久化与正文重排。
- **本地界面预览（未接线，UI 已诚实标注）**：对齐方式（左右/两端/居中/右对齐）、正文/页眉/页脚四边页边距、自动翻页开关；待 `XY-PLAN-015` 后续排版接线消费，不在本轮伪造生效。
- **上下滚动**：按 `XY-PLAN-015` Phase 7 独立阶段保留弱化入口与 toast 提示，不提前放出空转页面。
- **字体下载**：思源宋体下载在本轮测试网络环境完成并校验落盘；不声称弱网/断网重试已自动化覆盖（live 下载测试仍为 ignored 手动项）。
- **非目标**：未改换源弹层/目录/书签/词典/字体详情既有语义，未新增 Route/Overlay，未改 Core/Data/schema；预览参数后端接线不在此阶段承诺。

## 补充注记（2026-12-28，OBS-050，`XY-PLAN-021 §13`）

- 阅读日志上限统一为 30 条；最新整合原型旧 80 条模态与 20 条浮层说明已清理并改为 30 条。
