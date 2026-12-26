# Phase 6A 阅读设置拆分子页与排版控件实测证据（2026-12-26）

- 环境：`vm`，Xvfb `:101` 1920×1080；窗口分别以 `window-state.conf` 设为 1280×800（默认）、880×640、720×520 启动；隔离 fixture 数据目录 `/home/user/ui-p6a-data`（由 Phase 5 fixture 复制，含示例书《星阅示例书》3 章；不写生产数据）。
- 入口：启动书架 → 点击《星阅示例书》进入阅读页 → 点正文呼出顶底栏 → 点底栏设置齿轮（1280×800 约 `721,752`）打开右侧设置抽屉。
- 取色/排版测试前置：前段实测已将阅读设置改为豆沙主题、字号 18px、字间距 0.24em、行间距 2.20、段间距 0.80em、取消首行缩进、繁体 + 繁简转换开启、思源宋体；这些值在同一数据目录的重启后保留，用于验证持久化与真实重排。

## 1280×800

- 设置首页（米白初始态）：标题「设置」+ 关闭按钮；5 个入口行（阅读主题「米白」、字体「系统默认」、排版「字号 17 px · 行距 1.60 · 两端对齐」摘要、简繁设置「简体 · 转换关闭」、翻页模式「覆盖翻页」）；「恢复默认设置」按钮；底部说明「字体、主题、字号、字距、行距、段距、缩进与简繁设置即时生效并保存在本机；对齐、页边距与自动翻页当前为界面预览。」（`1280x800-settings-home-paper.png`）。
- 阅读主题子页：返回箭头 +「阅读主题」+ 关闭按钮；4 张主题卡（米白/护眼/墨夜/豆沙），选中卡带描边与 ✓；说明「阅读主题仅改变阅读页的背景与文字颜色，不影响书架的其它页面。」（`1280x800-settings-theme.png`）。点击「豆沙」→ 阅读页正文/顶底栏/抽屉面板/图标全部切换为豆沙色，toast「已切换阅读主题：豆沙」（`1280x800-theme-bean-toast.png`）；`theme.slint` 新增豆沙色板与 `reader-swatch-*` token，`ReadingTheme::Bean` 与 `RenderTheme::bean()` 同步接通。
- 字体子页：标题「字体」；系统默认 + 思源宋体 + 霞鹜文楷 + 霞鹜文楷屏幕版，当前思源宋体显示「使用中/当前字体」，元数据含版本/大小；下方字体导入入口 + `.ttf/.otf` 说明（`1280x800-settings-font.png`）。此前点击「下载」触发的思源宋体下载已完成：`fonts.json` 记录 `active_font=builtin:source-han-serif-cn`、`size_bytes=11626108`、SHA-256 与许可证文件，磁盘存在 `fonts/builtin/source-han-serif-cn/2.003R/SourceHanSerifCN-Regular.otf`（11,626,108 字节）；重启后仍显示已下载/使用中。
- 字体详情：卡内「详情」进入详情态，展示预览卡与名称/完整名/版本/字重/大小/覆盖/授权字段、「查看许可证」「查看来源」「删除字体」；已修复内联返回按钮宽度（70→90px），「‹ 字体列表」不再被裁剪（`1280x800-font-detail-back-fixed.png`）。
- 排版子页（初始/默认值）：字号 A- 17px A+；字间距/行间距/段落间距三行均为「左侧名称 56px + 中间滑轨 flex + 右侧数值 56px 右对齐」无小字，初始 `0.00 em / 1.60 / 0.50 em`；缩进行、对齐方式 4 段（左对齐/两端对齐/居中/右对齐）、页边距「正文/页眉/页脚」三 tab + 上右下左四格、底部统一预览说明（`1280x800-settings-layout.png`）。
- 排版子页真实交互与效果：
  - A+ → 18 px，正文重排（`第 1/3 屏`）；
  - 点击字间距轨道 → `0.24 em`（内部 0–50、步进 0.01em、两位小数）；点击行间距 → `2.20`；点击段落间距 → `0.80 em`；点击缩进行 →「不缩进」，正文首行缩进消失；正文重排并实际生效（`1280x800-layout-adjusted.png`）；
  - 点击对齐方式「两端对齐」仅本地预览高亮（后端未接线）；点击页边距「页眉」tab 显示 12/6/24/24，点击加号 `上 12 → 13` 仅预览，说明改为「页边距当前为界面预览，暂不改变实际排版。」（`1280x800-layout-adjusted.png` 同图可见页眉 tab 与 13/6/24/24；未单独保留早前裁剪图）。
- 简繁设置子页：当前「简体」选中、「繁简转换」关闭显示「已关闭 · 保持原文」（`1280x800-settings-script.png`）；点击「繁体」并打开开关 → 显示「已开启 · 按当前文字自动转换」，正文由简体实时转换为繁体（「切換與退出重進恢復」「驗證書架」等，`1280x800-script-traditional-convert.png`）。
- 翻页模式子页：覆盖翻页（选中）/左右滑动/上下滚动（弱化 + 说明「整章连续滚动，作为后续独立阶段实现」）与自动翻页开关（已关闭 · 界面预览），底部说明翻页模式仅影响阅读页翻屏方式、自动翻页尚未接入（`1280x800-settings-pagemode.png`）；点击「上下滚动」toast「上下滚动将在后续阶段提供」（720×520 取证 `720x520-settings-pagemode-scroll-toast.png`；1280 为同一代码路径）。
- 设置首页（豆沙状态）：5 行摘要同步反映「豆沙 / 思源宋体 / 字号 18 px · 行距 2.20 · 两端对齐 / 繁体 · 转换开启 / 覆盖翻页」（`1280x800-settings-home-bean.png`）。
- 关闭抽屉后阅读页：豆沙背景 + 18px + 字距 0.24 + 行高 2.20 + 段距 0.80 + 无缩进 + 思源宋体真实生效（`1280x800-reader-after-settings.png`，第 1/3 屏）；下一页显示第 7–13 段（`1280x800-reader-page2.png`，第 2/3 屏），证明排版重排与翻页联动正常。
- Esc/关闭顺序：子页内 Esc 返回设置首页（`1280x800-esc-back-home.png`）；再 Esc/点击遮罩/点关闭按钮关闭抽屉并回到阅读页；重新打开设置回到首页（`reader-settings-page` 会话状态归 0）；`shell/overlay.rs` 新增 `top_dismiss_target()` 支持该行为。

## 880×640

- 设置首页完整显示 5 行 + 重置 + 说明，抽屉宽 360px、x = width - 抽屉宽 - 16px（`880x640-settings-home.png`）。
- 排版子页顶部/三滑杆/缩进/对齐可见，右侧有滚动条；内容在抽屉内可滚动到底部说明（`880x640-settings-layout.png`、`880x640-settings-layout-scroll.png`），不溢出屏幕。
- 阅读页在 880 宽下正文按真实可用区域重排（第 2/5 屏，豆沙/字号/间距/简繁转换均生效）；该张阅读页截图不列入本阶段正式证据，阅读页重排回归留待 Phase 7 全量回归。

## 720×520

- 设置首页：5 行 + 重置 + 两行说明完整落在抽屉内，无溢出（`720x520-settings-home.png`）。
- 排版子页：顶部字号/三滑杆/缩进/对齐可见（`720x520-settings-layout.png`）；抽屉内滚轮滚动到底部可见页边距四格与预览说明（`720x520-settings-layout-scroll.png`）。
- 翻页模式子页：点击「上下滚动」显示 toast「上下滚动将在后续阶段提供」（`720x520-settings-pagemode-scroll-toast.png`），不伪装可用。

## 门禁 / 构建 / 测试

- `python3 tools/ui_gate.py`：`ui_gate: app.slint=705 行；errors=0 warnings=0`。
- `taskset -c 0 cargo build -j 1 --manifest-path apps/reader-slice/Cargo.toml`：成功（最终 4m00s；仅既有 `ReaderPage.slint ReaderAction` 未使用警告）。
- `taskset -c 0 cargo test -j 1 --manifest-path apps/reader-slice/Cargo.toml`：`23 passed; 0 failed; 2 ignored`。
- 定向测试：`xy-reader-model` reader_settings 5 passed；`xy-render` 12 passed；`xy-reader-app --test r_appearance` 5 passed。
- 归档截图：`phase6a-reader-settings/` 共 21 张（1280×800 14 张、880×640 3 张、720×520 4 张）。
- 已知说明：对齐方式/页边距/自动翻页为本地界面预览并在 UI 文案标注，后端接线归 `XY-PLAN-015` 后续 Phase；字体下载成功来自本轮测试网络环境，不宣称弱网/断网回退；未单独复测 Windows/Android 实机。
