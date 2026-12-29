# XY-DESIGN-008：外部阅读器主题配色参考（Koodo Reader 源码核实）v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-DESIGN-008 |
| 版本 | v1.0（首版，2026-12-28） |
| 日期 | 2026-12-28 |
| 状态 | **参考资料（非设计依据，非规范）**：只记录外部开源实现的真实配色取值与对比度实测，不定义星阅主题、不改 `XY-DESIGN-006` 主题卡、不改代码/schema；任何落地须先经用户确认并回写对应规范 |
| 适用范围 | 星阅阅读主题（米白/护眼/墨夜/豆沙及后续主题化）的取值参照、深色方案取舍、配色对比度校验基线 |
| 上位依据 | 无（外部资料）；关联 `XY-DESIGN-006 §1.1`（阅读主题子页 4 卡与豆沙色板）、`XY-ARCH-008`（`Theme` 动态浅/深 token） |
| 采集来源 | `https://github.com/koodo-reader/koodo-reader`，`master` @ `14011fb`（2026-12-23），AGPL-3.0；`git clone --depth 1` 只读检索，未修改上游仓库 |
| 复核方法 | 见 §12；本文所有对比度均由本地脚本按 WCAG 2.1 公式计算，可复算 |

---

## 0. 定位与边界

**这份文档解决什么**：星阅做阅读主题时需要可信参照——不是凭感觉给色号，而是拿到真实产品的源码取值 + 可复算的对比度，据此判断"我们的四套主题处在什么水平、要不要调、往哪调"。

**这份文档不是什么**：

- 不是设计规范，不替代 `XY-DESIGN-006`；星阅主题卡仍是米白/护眼/墨夜/豆沙四套，本文不新增、不删除；
- 不构成实施计划；若决定增补主题或调整色值，须另起 `XY-PLAN-*` 或回写 `XY-DESIGN-006`，并按 1.0 冻结期口径确认；
- 不覆盖 Koodo 的 UI 主题（侧栏、弹层、按钮），只覆盖**阅读区**；
- 未在 Koodo 运行态截图验证，仅代码层核实。

## 1. 核查基线

| 项 | 值 |
|---|---|
| 仓库 | `https://github.com/koodo-reader/koodo-reader` |
| 分支 / 提交 | `master` / `14011fb` |
| 提交日期 | 2026-12-23 |
| 许可证 | AGPL-3.0（**只可参考设计，不可复制代码**，避免与星阅 GPL-3.0-or-later 的授权口径混淆） |
| 技术栈 | Electron ^35 + React ^19 + TypeScript ^5.9 + Vite ^6 |
| 最近发布版本 | v2.5.1（2026-12-23） |

本次实际读取的文件：

| 文件 | 用途 |
|---|---|
| `src/constants/themeList.tsx` | 背景色、文字色、强调色三组基础列表 |
| `src/containers/settings/appearanceSetting/component.tsx:120-137` | 切换皮肤时写入的夜间 / 白天背景与文字色 |
| `src/assets/lib/kookit-extra-browser.min.js`（`PresetThemeList`、`HighlightPresetColors`） | 20 套完整阅读主题、高亮与划线色 |
| `src/containers/settings/backgroundSetting/component.tsx:168-171` | 自定义背景图元数据采样逻辑 |
| `src/constants/coverTheme.ts` | 封面底色（非阅读区，仅记录存在） |

## 2. 二十套阅读主题预设

来源：`src/assets/lib/kookit-extra-browser.min.js` 的 `PresetThemeList`，原始值为 `rgba(r,g,b,1)`，下表换算 hex。「达标」列为 WCAG 2.1 等级（≥7 AAA，≥4.5 AA）。

| # | key | 中文名 | 背景 | 正文 | 对比度 | 达标 |
|---|---|---|---|---|---|---|
| 1 | `yellow` | 羊皮 | `#E9D8BC` | `#594429` | 6.6 | AA |
| 2 | `green` | 护眼 | `#C5E7CF` | `#36503E` | 6.6 | AA |
| 3 | `light` | 白天 | `#FFFFFF` | `#000000` | 21.0 | AAA |
| 4 | `night` | 黑夜 | `#2C2F31` | `#FFFFFF` | 13.5 | AAA |
| 5 | `sepia` | 古卷 | `#F5EBDC` | `#5D4037` | 7.9 | AAA |
| 6 | `blue` | 晨雾 | `#E6F0FA` | `#1C3454` | 10.9 | AAA |
| 7 | `purple` | 紫萝 | `#F0E6FA` | `#442A54` | 10.2 | AAA |
| 8 | `pink` | 樱花 | `#FAEBF5` | `#542A44` | 10.2 | AAA |
| 9 | `brown` | 木纹 | `#F0E6D7` | `#4A362A` | 9.2 | AAA |
| 10 | `gray` | 素雅 | `#F0F0F0` | `#404040` | 9.1 | AAA |
| 11 | `darkgreen` | 深林 | `#19231E` | `#C8DCC8` | 11.2 | AAA |
| 12 | `darkblue` | 深海 | `#141E2D` | `#C8D2E6` | 11.0 | AAA |
| 13 | `coral` | 珊瑚 | `#FFEBE6` | `#54322A` | 9.8 | AAA |
| 14 | `mint` | 薄荷 | `#E6FAF5` | `#2A4A40` | 9.0 | AAA |
| 15 | `lavender` | 薰衣 | `#F5F0FF` | `#362A4A` | 11.8 | AAA |
| 16 | `cream` | 奶油 | `#FFFAF0` | `#4A402A` | 9.8 | AAA |
| 17 | `darkbrown` | 深棕 | `#231914` | `#E6D7C8` | 12.2 | AAA |
| 18 | `olive` | 橄榄 | `#F0F5E6` | `#404A2A` | 8.5 | AAA |
| 19 | `rose` | 玫瑰 | `#FFF0F5` | `#542A36` | 10.8 | AAA |
| 20 | `slate` | 石板 | `#EBF0F5` | `#36404A` | 9.2 | AAA |

观察：20 套中 18 套达 AAA，只有「羊皮」「护眼」停在 AA（6.6）。这两套正是最常被当作"纸质感"参照的方案——说明真实产品在纸质暖色上刻意放宽对比度，优先保观感。

## 3. 基础四色对（UI 背景色选择项）

来源：`src/constants/themeList.tsx` 的 `backgroundList` 与 `textList`，按索引一一配对（用户只能成对选，不能任意组合）。

| 配色 | 背景 | 正文 | 对比度 |
|---|---|---|---|
| 纯白 | `#FFFFFF` | `#000000` | 21.0 |
| 深灰 | `#2C2F31` | `#FFFFFF` | 13.5 |
| 米黄 | `#E9D8BC` | `#594429` | 6.6 |
| 护眼绿 | `#C5E7CF` | `#36503E` | 6.6 |

第 1、2 套与第 3、4 套重复：`rgba(255,255,255,1)`/`rgba(0,0,0,1)` 即「白天」，`rgba(44,47,49,1)`/`rgba(255,255,255,1)` 即「黑夜」，与 §4 皮肤切换写入值一致。

## 4. 皮肤切换的写入逻辑

来源：`src/containers/settings/appearanceSetting/component.tsx`

- 切到夜间（或系统深色）：`backgroundColor = rgba(44,47,49,1)`、`textColor = rgba(255,255,255,1)`（第 125 行）
- 切到白天（或系统浅色）：`backgroundColor = rgba(255,255,255,1)`、`textColor = rgba(0,0,0,1)`（第 132 行）

含义：**皮肤（light/night/system）与阅读主题是两套独立状态**，切皮肤会强制覆盖背景与文字色，用户已选主题预设因此被重置。星阅已有 `XY-ARCH-009` 系统主题适配与 `Theme` 动态 token，若后续支持"跟随系统深浅色"，需先明确它与用户手动选主题的优先级，不能出现"用户选了豆沙、系统入夜后被静默改成墨夜"这类不可预期覆盖。

## 5. 强调色（themeColor）

来源：`src/constants/themeList.tsx` 的 `themeList`，11 个固定色 + 自定义取色器，默认 `#0179CA`。

| id | 名称 | 色值 |
|---|---|---|
| 1 | Blue | `#0179CA` |
| 2 | Green | `#008F91` |
| 3 | Red | `#F16464` |
| 4 | Purple | `#6867D1` |
| 5 | Orange | `#F97316` |
| 6 | Pink | `#EC4899` |
| 7 | Yellow | `#EAB308` |
| 8 | Violet | `#8B5CF6` |
| 9 | Sky | `#0EA5E9` |
| 10 | Slate | `#64748B` |

强调色与阅读背景完全解耦：换强调色不影响正文对比度，只作用于按钮、链接、选中态。星阅侧对应 `theme.slint` 的 `accent` / `accent-strong` / `accent-soft` 三层，结构一致但取值自定。

## 6. 高亮与划线预设

来源：`kookit-extra-browser.min.js` 的 `HighlightPresetColors`，每种样式 4 个可选色。

- 背景填充（`background`）：`#F3C9C9` `#FEF3CD` `#CEFACD` `#CDE9FA`
- 下划线 / 删除线 / 波浪线共用：`#FF0000` `#60A5FA` `#FF9900` `#2EFF2E`

取向差异明显：填充走高明度低饱和（避免压住正文），划线走高饱和纯色（保证细线可见）。星阅选区色为 `Theme.reader-selection-bg`（`XY-DESIGN-006 §4.8`），若后续做书签划线/笔记高亮，可直接沿用"填充低饱和 + 线高饱和"的分工。

## 7. 自定义背景图采样

来源：`backgroundSetting/component.tsx:168-171`

用户上传自定义背景图时，会把从图片提取的 `backgroundColor` 与 `textColor` 一并写入元数据（`meta = { name, extension, backgroundColor, textColor }`），选图后连同色值一起应用——背景图与文字色绑定，避免换深色图后文字仍为黑色。星阅当前主题为固定四套、无自定义背景图能力，此项仅登记为后续可选交互参考。

## 8. 星阅现行四套主题的对照（重点）

来源：`crates/xy-render/src/lib.rs` 的 `RenderTheme`（`paper` / `sepia` / `bean` / `dark`），对比度为本次实测。

| 星阅主题 | 索引 | 背景 | 正文 | 正文对比度 | 分割线 | 线对比度 |
|---|---|---|---|---|---|---|
| 米白 `paper` | 0 | `#F5EFE3` | `#2B2B2B` | 12.36（AAA） | `#888888` | 3.10 |
| 护眼 `sepia` | 1 | `#F2E8D5` | `#3B322A` | 10.31（AAA） | `#9A8B78` | 2.73 |
| 墨夜 `dark` | 2 | `#121417` | `#E6E1D8` | 14.17（AAA） | `#555C66` | 2.73 |
| 豆沙 `bean` | 3 | `#F0E2DC` | `#5B403A` | 7.42（AAA） | `#9A8076` | 2.90 |

对照结论：

1. **星阅整体比 Koodo 更保守**：正文对比度 7.4~14.2（全 AAA），Koodo 为 6.6~21.0（两套停在 AA）。星阅的"护眼"=10.31，Koodo 的"护眼"=6.6，同为护眼取向但星阅更强调可读性。
2. **豆沙是最接近 Koodo 纸感区间的一套**：7.42 刚好过 AAA 下限，观感与可读性平衡最好；若后续要新增第 5、6 套主题，参考区间建议落在 **7.0~9.5**（Koodo 的 20 套里有 6 套在此区间：7.9 / 8.5 / 9.0 / 9.1 / 9.2 / 9.2，全部 AAA）。
3. **分割线对比度普遍 2.7~3.1**：远低于 4.5，但这是发丝线的合理取值（非文字元素不受 WCAG 文字条款约束），无需调整。
4. **深色取向不同**：星阅墨夜 `#121417`（近黑中性）对比 14.17；Koodo 三套深色 `#19231E` / `#141E2D` / `#231914`（带色相）对比 11.0~12.2。星阅墨夜更暗、更中性，长时间阅读的光晕风险略高于 Koodo 的带色深灰，是否调整需人工观感验收决定，本文不建议在 1.0 冻结期改动。

## 9. 对比度计算方法（可复算）

- 单通道归一：\(c \le 0.03928\) 时取 \(c/12.92\)，否则取 \(((c+0.055)/1.055)^2.4\)
- 相对亮度：\(L = 0.2126R + 0.7152G + 0.0722B\)
- 对比度：\((L_{亮}+0.05)/(L_{暗}+0.05)\)

阈值出自 WCAG 2.1 §1.4.3（AA，4.5:1）与 §1.4.6（AAA，7:1）。

复核脚本：

```python
import re

def hexof(c):
    m = re.findall(r'[\d.]+', c)          # 从 rgba(...) 取前三段
    return '#%02X%02X%02X' % tuple(int(float(x)) for x in m[:3])

def lum(h):
    h = h.lstrip('#'); r, g, b = [int(h[k:k+2], 16)/255 for k in (0, 2, 4)]
    f = lambda c: c/12.92 if c <= 0.03928 else ((c+0.055)/1.055)**2.4
    return 0.2126*f(r) + 0.7152*f(g) + 0.0722*f(b)

def contrast(a, b):
    la, lb = sorted([lum(a), lum(b)], reverse=True)
    return round((la+0.05)/(lb+0.05), 2)
```

## 10. 可借鉴要点与已知坑

可借鉴：

1. **三层解耦**：阅读区配色（bg + text 成对）× 强调色（独立）× 高亮线色（独立）。星阅现有 `theme.slint` 已是同构结构，无需改动即可受益于这一口径。
2. **纸质暖色可放宽对比度**：Koodo 羊皮/护眼停在 6.6 仍被大量用户接受，说明"观感优先"是可接受取舍，不必一律推到 14+。
3. **深色不用纯黑**：Koodo 深色主题背景均带色相（`#19231E`/`#141E2D`/`#231914`），星阅墨夜为近黑中性，若人工验收认为刺眼，可优先考虑"加一点色相"而非整体提亮。

已知坑：

1. 20 套预设写在预构建产物 `kookit-extra-browser.min.js` 里，上游 TS 源码不在该仓库，无法追溯原始定义与条件逻辑。**星阅主题必须留在可读代码（`RenderTheme` 常量 + `theme.slint` token）里，不要学这种埋 bundle 的做法。**
2. 切皮肤覆盖用户已选背景色，是交互层面的状态覆盖；星阅若引入系统深浅色跟随，必须显式定义优先级。
3. 中文主题名（羊皮/护眼/白天…）取自库内 `title` 字段，是 Koodo 自用命名，不构成行业通用叫法；星阅保留米白/护眼/墨夜/豆沙命名。
4. 许可证 AGPL-3.0：**只借设计判断，不复制其代码或常量文件**。

## 11. 机器可读数据（仅供比对，不直接引入星阅）

```json
[
  {
    "key": "yellow",
    "title": "羊皮",
    "bg": "#E9D8BC",
    "text": "#594429",
    "contrast": 6.6
  },
  {
    "key": "green",
    "title": "护眼",
    "bg": "#C5E7CF",
    "text": "#36503E",
    "contrast": 6.6
  },
  {
    "key": "light",
    "title": "白天",
    "bg": "#FFFFFF",
    "text": "#000000",
    "contrast": 21.0
  },
  {
    "key": "night",
    "title": "黑夜",
    "bg": "#2C2F31",
    "text": "#FFFFFF",
    "contrast": 13.5
  },
  {
    "key": "sepia",
    "title": "古卷",
    "bg": "#F5EBDC",
    "text": "#5D4037",
    "contrast": 7.9
  },
  {
    "key": "blue",
    "title": "晨雾",
    "bg": "#E6F0FA",
    "text": "#1C3454",
    "contrast": 10.9
  },
  {
    "key": "purple",
    "title": "紫萝",
    "bg": "#F0E6FA",
    "text": "#442A54",
    "contrast": 10.2
  },
  {
    "key": "pink",
    "title": "樱花",
    "bg": "#FAEBF5",
    "text": "#542A44",
    "contrast": 10.2
  },
  {
    "key": "brown",
    "title": "木纹",
    "bg": "#F0E6D7",
    "text": "#4A362A",
    "contrast": 9.2
  },
  {
    "key": "gray",
    "title": "素雅",
    "bg": "#F0F0F0",
    "text": "#404040",
    "contrast": 9.1
  },
  {
    "key": "darkgreen",
    "title": "深林",
    "bg": "#19231E",
    "text": "#C8DCC8",
    "contrast": 11.2
  },
  {
    "key": "darkblue",
    "title": "深海",
    "bg": "#141E2D",
    "text": "#C8D2E6",
    "contrast": 11.0
  },
  {
    "key": "coral",
    "title": "珊瑚",
    "bg": "#FFEBE6",
    "text": "#54322A",
    "contrast": 9.8
  },
  {
    "key": "mint",
    "title": "薄荷",
    "bg": "#E6FAF5",
    "text": "#2A4A40",
    "contrast": 9.0
  },
  {
    "key": "lavender",
    "title": "薰衣",
    "bg": "#F5F0FF",
    "text": "#362A4A",
    "contrast": 11.8
  },
  {
    "key": "cream",
    "title": "奶油",
    "bg": "#FFFAF0",
    "text": "#4A402A",
    "contrast": 9.8
  },
  {
    "key": "darkbrown",
    "title": "深棕",
    "bg": "#231914",
    "text": "#E6D7C8",
    "contrast": 12.2
  },
  {
    "key": "olive",
    "title": "橄榄",
    "bg": "#F0F5E6",
    "text": "#404A2A",
    "contrast": 8.5
  },
  {
    "key": "rose",
    "title": "玫瑰",
    "bg": "#FFF0F5",
    "text": "#542A36",
    "contrast": 10.8
  },
  {
    "key": "slate",
    "title": "石板",
    "bg": "#EBF0F5",
    "text": "#36404A",
    "contrast": 9.2
  }
]
```

## 12. 复核方法

```bash
git clone --depth 1 https://github.com/koodo-reader/koodo-reader.git koodo
cd koodo
# 20 套预设
grep -oE 'PresetThemeList:.{0,3000}' src/assets/lib/kookit-extra-browser.min.js | head -c 3000
# 高亮与划线预设色
grep -oE 'HighlightPresetColors:.{0,300}' src/assets/lib/kookit-extra-browser.min.js
# 基础四色对
sed -n '1,25p' src/constants/themeList.tsx
# 皮肤切换覆盖逻辑
sed -n '115,140p' src/containers/settings/appearanceSetting/component.tsx
```

星阅侧对照值来源：`crates/xy-render/src/lib.rs`（`RenderTheme::paper/sepia/bean/dark`），对比度用 §9 脚本复算。

## 13. 未覆盖与待补

- 未核对 Koodo 的 UI 主题（侧栏、弹层、按钮）配色变量，本文件只覆盖阅读区。
- 未核对 `backgroundSetting` 里内置背景图清单及其采样色值。
- 未与 Legado、KOReader 的真实预设做三方对照；如需横向基线，另起补充。
- 未在 Koodo 或星阅运行态截图验证色值与界面实际呈现是否一致（仅代码层核实）。
- 未提出任何星阅主题改动方案；是否新增主题、是否调整墨夜色相，均待用户决定。

## 变更记录

| 版本 | 日期 | 变更 |
|---|---|---|
| v1.0 | 2026-12-28 | 首版：建立于会话内对 Koodo Reader 源码的只读核实，登记 20 套预设、4 套基础色对、强调色、高亮线色、背景图采样机制，并补入星阅现行 4 套主题对照与对比度实测 |

## 补充（2026-12-29）：窗口默认与阅读设置对照（仅参考）

> 本轮因用户提供 Koodo 1920×1080 截图核对窗口尺寸，只读检索 Koodo Reader 上游 `master` 源码（`src/main.js`、`src/pages/reader/component.tsx`、`src/containers/settings`、`src/components/readerSettings/modeControl`、`src/constants/dropdownList.tsx`、`src/constants/settingList.tsx`）所得；仍属参考资料，不作为星阅独立实现依据，落地口径以 `XY-PLAN-026` / `XY-DESIGN-005/006` 为准。

- **窗口默认值**：Koodo 主窗口与阅读窗口默认宽高均为 `1050 × 660` 逻辑像素（`main.js` 中 `mainWinWidth/mainWinHeight` 与 `windowWidth/windowHeight` 缺省回退 `1050/660` 并除以显示缩放比）；默认无系统边框（仅开启系统标题栏时用系统框）。125% 缩放截图实测外框约 `1330×840`，与 `1050×1.25≈1312` 加边缘/阴影一致。
- **窗口状态**：Koodo 以 electron-store 持久化窗口宽高、位置与相对主屏的显示缩放；启动时用 `screen.getAllDisplays().workArea` 检查窗口是否可见，不在任何屏幕内则丢弃旧坐标；主窗口/阅读窗口提供自动最大化/全屏选项，不默认最大化。
- **阅读设置**：排版页顶部 `View mode`（中文「视图模式」）含 `single / double / scroll` 三按钮；排版页提供 `Page gap`（中文「页间距」，双页时显示）滑杆与 `Show page border`（中文「显示版框」）开关，版框包含外框、内框、页眉/页脚分割线与双页中央分割线。
- **星阅取舍**：星阅采用默认 `1050×660` + 工作区/位置可见性校验；「视图模式」仅保留单页/双页（滚动归既有独立「翻页模式」）；页缝与纸张边界按用户要求做成「隐藏页缝」「隐藏纸张边界」两个独立按钮，不照搬 Koodo 的页间距滑杆与“显示版框”总开关。
