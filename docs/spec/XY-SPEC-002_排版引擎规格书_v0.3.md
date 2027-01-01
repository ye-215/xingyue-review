# 星阅排版引擎规格书（草案）
> **现行约束说明（2027-01-01）**：本文后续历史补充中的 `≤400` 行、`≤760` 行硬阈值、“不新增 Route/Overlay/global”等表述属于当时阶段记录，不再作为当前约束；现行规则以 `XY-ARCH-007 v2.1`、`XY-ARCH-008 v1.1`、`XY-ENG-002 v2.0` 与 `XY-DOC-000` 为准。


| 项目 | 内容 |
|---|---|
| 文档编号 | XY-SPEC-002 |
| 版本 | v0.3（XY-PLAN-015 新基线：Parley 内置优先 + 薄自研兜底 + 单一真源 + 多来源字体/滚动模式；2026-12-29 补充缓存窗口/16 MiB 目标，待实施） |
| 日期 | 2026-12-27（2026-12-29 缓存窗口补充） |
| 状态 | 生效（v0.2 规则保留为历史基线；v0.3 由 XY-PLAN-015 Phase 0–7 实现并同步） |
| 关联文档 | XY-DESIGN-001 v2.1 §4.3 / §4.4 / §4.6；XY-PLAN-015 v1.0（补充 10）；XY-SPEC-001 v0.5 §3；XY-ADR-0005；XY-ADR-0016；XY-DESIGN-006 v1.0（补充 7）；XY-SPIKE-S3 |
| 参考实现 | `crates/xy-reader-text`（排版） + `spikes/s3-render`（CPU 光栅对比） |
| 黄金用例 | `crates/xy-reader-text/tests/golden.rs`（G01–G25，25 条）+ `crates/xy-reader-text/tests/anchors.rs`（T16 锚点/公共 API 5 条） |

---

## 1. 目的与范围

本文档把 S3 验证中跑通的排版规则固化为可执行规格：输入是章节 `ChapterDoc`，输出是与设备无关的 `PageIndex`（锚点）和 `PageScene`（绝对坐标绘制指令）。

**本版范围（Phase 0 最小闭环）**

- Block：`Paragraph`、`Heading{level}`、`Image{id,width_ratio,height_over_width}`、`Divider`。
- 样式：字号、行高（倍数）、段距（em）、首行缩进（em）、对齐（Left / Justify）、字距（em）。
- 中文断行：UAX #14 基础上叠加避头尾、英文单词/数字不拆、标点挤压、两端对齐。
- 分页：标题不落页尾、段末行不孤行、段距不跨页首、图片/分隔线整块挪页。
- 锚点：排版层 `Anchor { block_idx, char_offset }`，每页记录首/尾锚点；支持“锚点 → 页码”；T16 增加章节级 `char_offset` ↔ 块锚点映射与 `locate_char_offset` / `locate_anchor` 定位（页码 + 行框）。
- 公共 API（T16）：`LayoutEngine::try_layout`/`layout`、一次性 `layout_chapter`、`LayoutOptions` 字号/行距/字体设置与参数校验、`LayoutResult` 锚点定位；保持 `spikes/s3-render` 既有调用方式兼容。
- 双后端光栅化对比：`tiny-skia + swash` 与 `vello_cpu`（见 XY-ADR-0005）。

**明确不做（后续版本）**

- EPUB HTML/CSS 解析与选择器样式、内联图片环绕、表格、脚注、竖排、多栏（`columns` 暂固定为 1）。
- ~~字体回退链（当前仅单字体）~~（v0.3 已落地：系统默认字体唯一回退，见 §11）、字形级主题缓存、选区/高亮命中、翻页动画。
- 完整的 JIS X 4051 / CLREQ 标点挤压（当前仅常见成对挤压）、西文断词（hyphenation）。

---

## 2. 度量、坐标与锚点约定

| 项 | 规则 |
|---|---|
| 单位 | 逻辑像素（CSS px，等价 `f32`），不随 DPI 变化；设备像素由光栅后端按比例处理 |
| 坐标系 | 原点在页面左上角，x 向右，y 向下；`baseline` 为基线 y 坐标 |
| 字号 | `LayoutOptions.font_size_px`；标题按 §3 计算 |
| 章节文本长度 | 按块内 Unicode 标量字符（`char`）计数，不是 UTF-8 字节 |
| `TextLine.start_char` / `end_char` | 半开区间 `[start_char, end_char)`，以块内字符偏移计 |
| 锚点 `Anchor` | `{block_idx, char_offset}`；`block_idx` 为 `ChapterDoc.blocks` 下标 |
| `PageIndex.first` | 本页第一个文本行/图片/分隔线的起始锚点（闭） |
| `PageIndex.last` | 本页最后文本行的**最后一个字符**偏移（闭）；图片/分隔线为 `(block_idx, 0)`；空页为 `(0,0)` |
| 锚点查页 `page_for_anchor` | 返回第一个满足 `anchor <= page.last` 的页；超出末页返回最后一页；空文档返回唯一空页 |
| 页边界语义 | 因 `last` 为闭区间末字符，下一页首行 `start_char` 必大于上一页 `last`，页边界不会串页 |

> 进度记录推荐使用 `(block_idx, char_offset)` 的起始位置；恢复阅读时取“最后一个 `<=` 锚点的字符所在页”。

---

## 3. 数据模型与样式规则

### 3.1 输入模型

| 类型 | 字段 | 说明 |
|---|---|---|
| `ChapterDoc` | `blocks: Vec<Block>` | 一章/一个排版单元 |
| `Block::Paragraph` | `RichText` | 正文段落 |
| `Block::Heading` | `level: u8`, `text: RichText` | 标题；`level` 从 1 起 |
| `Block::Image` | `id: String`, `width_ratio: f32`, `height_over_width: f32` | 宽度 = 内容宽 × `width_ratio`（钳制到 0.05–1.0），高度 = 宽 × 高宽比（下限 0.05） |
| `Block::Divider` | — | 全内容宽、1px 细线，占位高度 24px |
| `RichText` | `spans: Vec<Span>` | `Span{text, style{bold}}`；`bold` 目前映射为字重 700（单字重测试字体时由合成/回退处理） |

### 3.2 版面参数（`LayoutOptions` 默认值）

| 参数 | 默认 | 规则 |
|---|---|---|
| `viewport` | `1080 × 2400` | 页面逻辑尺寸 |
| `margins` | 上 120 / 右 90 / 下 150 / 左 90 | 内容区 = `(left, top, w−l−r, h−t−b)` |
| `font_family` | `Noto Sans CJK SC` | 单字体；暂不做回退链 |
| `font_size_px` | 44 | 正文字号 |
| `line_height` | 1.75 | 行高 = `font_size × line_height`（倍数） |
| `paragraph_spacing_em` | 0.8 | 段距 = `em × LayoutOptions.font_size_px`；**页首块前不加段距** |
| `first_line_indent_em` | 2.0 | 段落首行缩进 = `em × 本块字号`；**标题不缩进** |
| `alignment` | `Justify` | `Left` 或 `Justify` |
| `letter_spacing_em` | 0.0 | 字距 = `em × 本块字号`，通过 Parley `LetterSpacing` 应用 |
| `columns` | 1 | Phase 0 固定单栏（暂不实现多栏） |
| `kinsoku` | true | 是否启用避头尾 |
| `punctuation_compression` | true | 是否启用成对标点挤压 |
| `widow_control` | true | 段末行不孤行 |
| `keep_heading_with_next` | true | 标题不落页尾 |
| `heading_scale` | 1.0 | 标题整体缩放系数 |

### 3.3 标题字号公式

\[
\text{heading\_size} = \text{font\_size\_px} \times \text{heading\_scale} \times \max\left(1.0,\; 1.5 - 0.12 \times (level - 1)\right)
\]

- `level=1` → 1.5×；`level=2` → 1.38×；随级别递减，不低于正文字号。
- 标题字重 700；首行缩进为 0；默认参与两端对齐（单行标题不受影响）。

### 3.4 `PageScene` / `PageIndex` 输出

| 类型 | 字段 | 说明 |
|---|---|---|
| `LayoutResult` | `pages: Vec<PageIndex>`, `scenes: Vec<PageScene>` | 页数一致；`page` 从 0 计 |
| `PageIndex` | `page, first, last, line_count, y_start, y_end` | 轻量页索引，可单独 JSON 导出 |
| `PageScene` | `page, width, height, items` | 绘制指令列表 |
| `PageItem::Line` | `block_idx, line_idx, x, y, width, height, baseline, start_char, end_char, text, font_size, glyphs` | `glyphs: Vec<PositionedGlyph{glyph_id, x, y, advance}>`，坐标已含缩进与两端对齐字间增量 |
| `PageItem::Image` | `block_idx, id, x, y, width, height` | 居中放置 |
| `PageItem::Divider` | `block_idx, x, y, width, thickness` | `y` 为线中心 |

> `glyph_id` 为字体内部字形索引（非 Unicode）；光栅后端必须使用同一字体与字号，不能跨字体复用字形 id。

---

## 4. 整形规则

1. 使用 Parley 0.14（HarfRust 整形 + fontique 字体集合）；`Collection` 关闭系统字体、仅注册内嵌测试字体，保证跨平台一致。T16 起 `LayoutEngine::with_family(font_data, family)` 通过 `FontInfoOverride{family_name: Some(family)}` 将单字体注册到指定族名；`layout_chapter(font_data, doc, opts)` 以 `opts.font_family` 注册并排版。当前仍为单字体（无回退链）：`LayoutOptions.font_family` 为空或默认值且引擎已注册其他族时使用引擎字体族；其他非空值按选项族名查找，未注册会缺字，属于后续字体回退项。
2. 用 `ranged_builder` 构造单个段落的 `Layout`，设置字体族、字号、行高、字重（标题/加粗 span 700）、字距；`break_all_lines(None)` 只做“不换行整形”，**不使用 Parley 自带断行**，断行由本规格 §5 实现。
3. 以 Parley `Cluster` 为最小度量单位（通常 1 个汉字/标点 = 1 cluster；英文按整形簇），记录：
   - `text`、块内字符起止 `[char_start, char_end)`；
   - `advance`（含字距）；
   - 字形列表（字形 id、相对簇内偏移、基线偏移、advance）。
4. 行内单字形水平定位：`x = 行起点 + 簇前累计 advance（含两端对齐分摊） + 簇内字形偏移`；基线：`baseline = line_y + (line_height − (ascent + descent)) / 2 + ascent`。
5. 字体指标取该段所有 glyph run 的 `ascent` / `descent` 最大值；无字形时退化为 `0.88em / 0.12em`。

---

## 5. 断行规则（Deterministic）

给定一段已整形 clusters `C[0..n]`，内容宽 `W`，首行缩进 `I`（仅段落首行；标题 `I=0`）。采用贪心装箱 + 向前回退到合法断点；所有判断按以下顺序执行。

### 5.1 标点挤压（先于测宽）

若 `punctuation_compression = true`，对**同一行内** `i ≥ 1`，令 `p = C[i−1].last_char`、`c = C[i].first_char`：

| `p` 类别 | `c` 类别 | 处理 |
|---|---|---|
| 停顿标点 `。，、；：？！` | 停顿标点 或 闭合标点 `」』）》】”’` | `advance[i] −= 0.5 × font_size`（不小于 0） |
| 闭合标点 `」』）》】”’` | 停顿标点 | 同上 |

其他组合（包括 `“。` 这类开启标点 + 停顿）不挤压。调整后 `advance[i]` 必须钳制为不小于 0；被换行分隔的成对标点不视为同一行，不压缩行首标点（实现见 `parley_punct` 行内纠偏）。

### 5.2 断点合法性 `can_break_between(prev, next)`

按顺序判断，命中即返回：

| 序号 | 条件 | 结果 |
|---|---|---|
| B1 | `prev` 或 `next` 为空白（空格/不换行空格/其它 `char::is_whitespace`） | 可断 |
| B2 | `prev` 与 `next` 都是拉丁词字符（ASCII 字母数字、`_`、`'`） | **不可断**（英文单词不拆） |
| B3 | `prev` 是词字符且 `next ∈ . , : ; ! ? % ) ] }` | **不可断**（数字/缩写如 `3.14159` 不拆） |
| B4 | `next` 是词字符且 `prev ∈ ( [ { $` | **不可断** |
| B5 | `kinsoku=true` 且 `next ∈ 行首禁则` | **不可断** |
| B6 | `kinsoku=true` 且 `prev ∈ 行尾禁则` | **不可断** |
| B7 | 其他 | 可断（CJK 字间默认可断） |

**字符表（v0.1）**

- 行首禁则 `NO_LINE_START`：`，。、；：？！）】》」』〉…—～·,.;:?!)]}%％”’`
- 行尾禁则 `NO_LINE_END`：`（【《「『〈([{“‘`
- 停顿标点 `STOP_PUNCT`：`。，、；：？！`
- 闭合标点 `CLOSE_PUNCT`：`」』）》】”’`

### 5.3 行装箱算法

对每段从 `i = 0` 开始，`first_line = true`：

1. `avail = W − (first_line ? I : 0)`。
2. 从 `j = i` 起累加 `advance[j]`，直到加入下一个簇会超过 `avail + 0.01` 或到达段尾；得到贪心上界 `end = j`。
3. 若 `end < n`（不是段尾）：
   - 从 `k = end` 向前找第一个满足 `can_break_between(C[k−1], C[k])` 的 `k`；
   - 若一直退到 `k = i`，强制断行：`k = (end > i + 1) ? end − 1 : end`（至少保留一个簇，尽量不把最后一个簇甩到下一行）。
   - 行结束位置取 `end = k`。
4. 去掉本行尾部空白：`line_end` 从 `end` 向前跳过 `is_space`（若整行都是空白则保留原 `end`）；被跳过的空白不进入下一行字符区间（下一行起点再跳过前导空白）。
5. 记录行范围 `[i, line_end)`；`i = end`；若 `i < n` 则跳过前导空白；`first_line = false`；重复直到 `i = n`。

**结果保证**：除“单行可用宽度小于一个字符 + 必要标点”这种极端窄宽外，行首不出现 `NO_LINE_START`，行尾不出现 `NO_LINE_END`；英文单词、数字串不被拆开。

### 5.4 两端对齐

仅当 `alignment = Justify` 且**不是段落最后一行**且行内簇数 `m = line_end − start ≥ 2`：

\[
gaps = m - 1,\quad extra = \frac{avail - \sum_{i=start}^{line\_end-1} advance\_eff[i]}{gaps}
\]

- 每个簇后（除最后一个）在绘制/后续定位时加 `extra`；行宽记为 `avail`（满足右缘贴齐）。
- 段落最后一行不拉伸，行 `x = content_x (+ 首行缩进)`，行宽为自然宽。
- `alignment = Left` 时不加 `extra`，行宽为自然宽。

---

## 6. 分页规则

页面内容区：`x0 = margins.left`，`y0 = margins.top`，`content_w`，`content_h`，`content_bottom = y0 + content_h`。游标 `y` 初始为 `y0`。

| 编号 | 规则 | 行为 |
|---|---|---|
| P1 | 段前距 | 仅当当前页已有内容时，块前加 `paragraph_spacing_em × font_size_px`；**页首第一块前不加**；页尾不额外留段后距 |
| P2 | 标题不落页尾（`keep_heading_with_next`） | 在放标题前，若当前页已有内容，且 `y + spacing + 标题总高 + 下一块最小高度 > content_bottom`，则先换页。下一块最小高度：段落/标题为首行行高；图片为其高度；分隔线 24px；无下一块为 0 |
| P3 | 段末不孤行（`widow_control`） | 段落行数 `n ≥ 2` 且当前页已有内容时，若“整段放不下（`y + spacing + n×line_h > content_bottom`）”但“除末行外都放得下（`y + spacing + (n−1)×line_h ≤ content_bottom`）”，则整段先换页（段首距归零） |
| P4 | 行级换页 | 逐行放置；若 `y + line_h > content_bottom + 0.01`，先结束当前页（`y = y0`）再放该行 |
| P5 | 块间距 | 段落/标题/图片/分隔线之间由 P1 统一加段距；标题与下一段同样按 P1 |
| P6 | 图片 | 宽 = `content_w × clamp(width_ratio, 0.05, 1.0)`，高 = 宽 × `max(height_over_width, 0.05)`；若 `h > content_h`（超高图），按 `s = content_h / h` 等比缩放为 `w × s`、高 = `content_h`；水平居中；若当前页已有内容且 `y + spacing + h > content_bottom`，整块换页，**绝不在中间截断** |
| P7 | 分隔线 | 占位高 24px；线宽 = `content_w`，粗细 1px，`y = 块顶 + 12`；放不下则整块换页 |
| P8 | 收尾 | 循环结束或文档为空时，若当前页有内容或尚无任何页，则封存当前页；空文档产出 1 个空页 |

> **已知边界**：S3 的最小“孤行控制”只处理“末行将单独落到下一页”的典型情况（P3）；若段落跨越多页，不追踪“段首仅剩一行在上一页”的寡行（orphan）。见 §9。

---

## 7. 锚点与进度换算

1. 每行记录 `start_char` / `end_char`（块内字符偏移，半开区间）；`PageIndex.first/last` 由页内首个/最后一个 item 推导，文本行 `last = max(start_char, end_char − 1)`。
2. `page_for_anchor(A)`：在 `pages` 中顺序查找首个 `A <= last` 的页；全部不满足时返回末页；无页返回 `None`。
3. 锚点 JSON 导出：`LayoutResult::page_index_json()` 输出 `Vec<PageIndex>`，用于跨端一致性比对和后续进度存储（Phase 1 的 `XY-SPEC-001` 数据模型将引用此结构）。
4. 跨端一致性的判定字段：页数、每页 `first/last`、`line_count`、以及每行 `start_char/end_char` 与 `text`；浮点几何字段作为调试参考，允许 ±0.01 误差。

### 7.1 章节级字符偏移映射（T16）

`ChapterDoc::char_len()` 统计全部文本块（`Paragraph`/`Heading`）的 Unicode 标量字符数，非文本块（`Image`/`Divider`）贡献 0；`ChapterDoc::plain_text()` 按块顺序拼接文本（不插入分隔符），与 `char_len()` 同口径。

- `ChapterDoc::anchor_for_char_offset(offset) -> Anchor`：偏移夹到 `[0, char_len()]`；普通偏移映射到所在文本块的 `(block_idx, 块内偏移)`；恰好落在文本块边界时归属下一个文本块起点（跳过其间的图片/分隔线/空块）；等于章节长度时返回最后一个文本块的块末偏移 `(last_block, block_len)`；没有文本块时返回 `(0,0)`。
- `ChapterDoc::char_offset_for_anchor(anchor) -> Option<usize>`：块内偏移夹到该块文本长度；`block_idx` 越界返回 `None`；空文档仅 `(0,0)` 返回 `Some(0)`；与 `anchor_for_char_offset` 对所有 `offset ∈ [0, char_len()]` 可往返。
- `Anchor::new(block_idx, char_offset)` 为常量构造；`Anchor` 的 `Ord` 仍按 `(block_idx, char_offset)` 字典序，与页索引单调性配合。

### 7.2 锚点恢复/定位 API（T16）

```rust
pub struct LineLocation {
    pub page: usize, pub block_idx: usize, pub line_idx: usize,
    pub start_char: usize, pub end_char: usize,       // 块内字符 [start, end)
    pub x: f32, pub y: f32, pub width: f32, pub height: f32, pub baseline: f32,
}
impl LineLocation { pub fn line_anchor(&self) -> Anchor; }

pub struct AnchorLocation {
    pub chapter_char_offset: usize,   // 章节级偏移（可回写进度）
    pub anchor: Anchor,               // 块锚点（保持调用方语义，块内偏移已夹取）
    pub page: usize,
    pub line: Option<LineLocation>,   // 非文本块/空页/无文本时为 None
}

impl LayoutResult {
    pub fn locate_char_offset(&self, doc: &ChapterDoc, char_offset: usize) -> Option<AnchorLocation>;
    pub fn locate_anchor(&self, doc: &ChapterDoc, anchor: Anchor) -> Option<AnchorLocation>;
}
```

- `locate_char_offset(doc, off)`：`off < char_len` 时映射到包含该字符的页与行（`line.page == page`，且 `line.start_char <= local < line.end_char`）；`off >= char_len` 表示章末，落到最后一页（若末页有文本则附最后一行，`chapter_char_offset == char_len`）；无文本文档/空文档返回第 0 页、`line=None`；文档至少有一页，空文档也有一页（与 P8 一致）。
- `locate_anchor(doc, anchor)`：`block_idx` 越界返回 `None`；块内偏移夹到块文本长度；非末文本块的块末偏移按该块最后一个字符定位页面（不会串到下一页）；最后一个文本块的块末偏移与章末一致落到最后一页；非文本块可返回页码但 `line=None`。
- 换字号/换行距/换页尺寸重排后，保存的 `(chapter_idx, chapter_char_offset)` 直接经 `locate_char_offset` 落到新页/新行；无需像素或行号，保证不漂移。
- 既有 `page_for_anchor` 保留“首个 `anchor <= page.last`”低层规则，仅建议用于在范围内的字符锚点或页索引本身；边界归一化使用 `locate_char_offset` / `locate_anchor`。

### 7.3 版面设置与公共入口（T16）

> **v0.3 现状注记（2026-12-30）**：本节 `LayoutEngine`/`layout_chapter` 为 T16 历史接口；旧自研引擎已删除，当前公共入口为 `ParleyLayoutEngine` + `FontStack`（`try_layout`/`try_layout_with_title`/`try_layout_continuous*`）与一次性 `layout_chapter_parley`，见 §11.6。

- `LayoutOptions` 基本设置构造器（链式）：`with_viewport(w,h)`、`with_margins(EdgeInsets)`、`with_font_size(px)`、`with_line_height(multiplier)`、`with_font_family(name)`、`with_alignment(TextAlign)`；字段保持公开以兼容既有调用。
- `LayoutOptions::validate() -> Result<(), LayoutError>`：校验 viewport 正有限、边距非负有限且内容区 >0、`font_size_px > 0`、`line_height > 0`、`paragraph_spacing_em`/`first_line_indent_em` 非负有限、`letter_spacing_em`/`heading_scale` 合法、`columns == 1`；非法返回 `LayoutError::InvalidOptions(reason)`。
- `LayoutEngine`：`new(font_data)`（默认族 `DEFAULT_FONT_FAMILY`）、`with_family(font_data, family)`（空族名返回 `InvalidOptions`，空字体返回 `EmptyFont`）、`font_family()`；`try_layout(doc, opts) -> Result<LayoutResult, LayoutError>` 为可失败公共入口；`layout(doc, opts) -> LayoutResult` 保留 S3/黄金用例便捷签名（内部调用 `try_layout`，失败 panic，服务层/FFI 不得直接使用 panic 路径）。
- `layout_chapter(font_data, doc, opts) -> Result<LayoutResult, LayoutError>`：一次性入口；按 `opts.font_family`（为空则默认族）注册字体并完成校验与布局；结果与复用引擎在相同选项下确定性一致。
- `LayoutError`：`EmptyFont`、`InvalidOptions(String)`、`Internal(String)`。
- T16 实测：`crates/xy-reader-text/tests/golden.rs` 25/25 通过；`crates/xy-reader-text/tests/anchors.rs` 5/5 通过（全偏移锚点往返、逐行/行内 offset 定位、块末/章末/空文档边界、换字号与行距恢复、`LayoutOptions` 校验与字体族/一次性入口）；`aarch64-linux-android` check 通过。

---

## 8. 黄金用例（S3-A，25 条全部通过；T16 追加 5 条锚点/API 测试）

实现：`crates/xy-reader-text/tests/golden.rs`；命令：`cargo test -p xy-reader-text --test golden`。

| 编号 | 规则 | 输入/条件 | 期望 | 测试 |
|---|---|---|---|---|
| G01 | 首行缩进 | 正文段落，600px 宽，2em 缩进 | 首行 x=内容左+2×字号；次行顶格 | `g01_first_line_indent` |
| G02 | 行高 | 默认 1.5 倍字号 | 行高=字号×倍数；相邻行 y 差=行高 | `g02_line_height` |
| G03 | 两端对齐 | Justify 长段 | 所有非末行 `x+width ≈` 内容右缘（±0.05） | `g03_justify_non_last_line` |
| G04 | 末行不拉伸 | Justify 段落 | 最后一行右缘明显小于内容右缘 | `g04_justify_last_line_not_stretched` |
| G05 | 行首禁则 | 含 `，。、；：？！）】”’…—` 的多行文本 | 任何行首非 `NO_LINE_START` | `g05_no_line_start_punctuation` |
| G06 | 行尾禁则 | 含 `（《「“` 等多行文本 | 任何行尾非 `NO_LINE_END` | `g06_no_line_end_opening_punctuation` |
| G07 | 标点挤压 | `“你好。”` 开启 vs 关闭压缩 | 开启后行宽减少 ≈ 0.5×字号（±0.6） | `g07_punctuation_compression` |
| G08 | 英文不拆 | 250px 宽含 `XingYue Reader Legado` | 三词完整，不被换行拆开 | `g08_latin_words_not_split` |
| G09 | 数字不拆 | 220px 宽含 `3.14159` | 数字串完整 | `g09_numbers_not_split` |
| G10 | 段距 | 两段 1.2em 段距 | 两段间空隙 = 1.2×字号（±0.01） | `g10_paragraph_spacing` |
| G11 | 标题不落页尾 | 标题位于页尾且下一段首行放不下 | 标题与下一段首行同页（整体推到下一页） | `g11_heading_not_orphaned_at_page_bottom` |
| G12 | 段末不孤行 | 次段 n 行，页面恰好只差末行放不下 | 次段所有行同页（整段挪到下一页） | `g12_widow_control` |
| G13 | 图片整块挪页 | 页尾剩余不足放 400×200 图 | 图片只出现一次、整块在第 2 页、尺寸不变 | `g13_image_moves_as_whole_block` |
| G14 | 分隔线 | 段-线-段 | 线宽=内容宽，x≥内容左 | `g14_divider_geometry` |
| G15 | 锚点→页码 | 多页多段 | 每个行首锚点映射回本页；每页 `first` 映射回本页 | `g15_anchor_to_page_roundtrip` |
| G16 | 页索引单调 | 10 段长文 | `first ≤ last`；后页 `first ≥` 前页 `last` | `g16_page_index_monotonic` |
| G17 | PageIndex JSON | 示例章节 | 可解析，字段 `page/first/last/line_count/y_start/y_end` 齐全 | `g17_page_index_json_export` |
| G18 | 确定性 | 两次独立引擎排版同一文档 | `PageIndex` 与 `PageScene` JSON 完全一致 | `g18_layout_deterministic` |
| G19 | 字距 | `letter_spacing_em=0.25` vs 0 | 每行字数减少、总行数增加 | `g19_letter_spacing` |
| G20 | 内容区约束 | 示例章节 | 页面尺寸匹配；所有行在内容区内（容差 0.6px） | `g20_content_within_margins` |
| G21 | 文本完整性 | 示例章节（含标题/段落/图/线） | 拼接各页文本去空白后 = 原文去空白 | `g21_page_text_integrity` |
| G22 | 长文字符区间 | 3000+ 字多段 | 多页；每段各行字符区间首尾相接、长度=行文本字符数 | `g22_long_document_char_ranges` |
| G23 | 空/非文本文档 | 空文档；仅线与图 | 不崩溃，至少 1 页 | `g23_empty_and_non_text_document` |
| G24 | 压缩开关反向 | 关闭压缩 + 左对齐 | 行宽 = 字形 advance 之和 | `g24_compression_switch` |
| G25 | 场景/索引一致 | 示例章节 | `PageIndex.line_count` = 场景文本行数 | `g25_scene_index_consistent` |

### 8.1 T16 锚点与公共 API 测试（`crates/xy-reader-text/tests/anchors.rs`，5 条）

| 用例 | 覆盖 |
|---|---|
| `chapter_anchor_roundtrip_covers_all_offsets` | 章节全偏移 `0..=char_len` 与块锚点往返；块边界归属下一文本块；非文本块 0 字符；越界夹取 |
| `locate_char_offset_hits_expected_line_and_page_for_line_starts_and_interior` | 每行首/中/末字符偏移定位到原页、原行，且落在该行字符区间 |
| `locate_anchor_normalizes_block_end_chapter_end_and_empty_docs` | 非末块块末、章末最后页、空文档第 0 页、越界块、非文本块 |
| `anchor_survives_font_size_and_line_height_change_and_roundtrips_same_layout` | 32px/1.5× → 44px/1.9× 重排后按同一章节 offset 恢复页/行；恢复原设置后定位完全一致 |
| `layout_options_builders_validation_and_single_shot_layout_api` | `with_font_size/with_line_height/with_font_family` 与 viewport/margins/alignment；非法参数 `InvalidOptions`；`with_family` 字体族注册；`layout_chapter` 与 `try_layout` |

---

## 9. 待定项与后续版本

| 项 | 现状 | 计划 |
|---|---|---|
| 字体回退链 | v0.3 已落地：默认系统字体、三款按需下载字体、导入字体；缺字只回退系统默认字体（见 §11） | 后续仅评估缺字诊断展示与字体子集性能；不再遍历其他系统字体 |
| 标点挤压全集 | 仅 STOP/CLOSE 成对压缩 | 评估 CLREQ / 简化挤压算法（行末标点悬挂或半角化） |
| 寡行（orphan）控制 | 仅防末行孤行 | 增加“段首不单行留在页尾”规则，并列入黄金用例 |
| 标题落在空页边界 | 空页时即便标题+下一行放不下也不换页（无处可换） | 允许标题缩小/强制与下一块同页策略，写入 Phase 1 |
| 空白与西文断词 | 空格断行；无 hyphenation | 接 `unicode-linebreak` 完整 UAX #14 的其余规则并补西文用例 |
| 多栏、主题烘焙、选区命中 | 未实现 | 分别归入 Phase 1 排版增强与 S4/S5 |
| 跨端（Windows/Android）一致性 | Linux 同进程/跨进程结果一致；跨 OS 实测待补 | 在 Windows 与 Android 各跑一次 `s3-render`，对比 `page-index-sample.json` 的 SHA-256（见 S3 报告） |

---

## 10. 版本记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v0.1 | 2026-12-22 | 初稿：基于 S3 最小实现与 25 条黄金用例固化规则；待 G1 评审后升 v1.0 |
| v0.2 | 2026-12-23 | T16 `xy-text` 迁移同步：新增 §7.1 章节级 `char_offset` ↔ 块锚点映射、§7.2 `locate_char_offset`/`locate_anchor` 与 `AnchorLocation`/`LineLocation`、§7.3 `LayoutOptions` 构造器/校验与 `LayoutEngine::try_layout`/`layout_chapter`、单字体族注册（`FontInfoOverride`）与 `LayoutError::InvalidOptions`；记录 `anchors.rs` 5 条 T16 用例；黄金用例 G01–G25 保持通过 |

---

## 11. v0.3 新基线（XY-PLAN-015 落地口径，2026-12-27）

> 本节覆盖与前文 v0.2 冲突之处；未提及的锚点/坐标/黄金用例规则继续有效。实现落点见 `XY-IMPL-053`、`XY-IMPL-054`，设计口径见 `XY-DESIGN-006` 补充 7，决策见 `XY-ADR-0016`。

### 11.1 排版分工与单一真源

- 整行整形与断行优先交给 Parley/HarfRust：`LineBreak::Strict` + `OverflowWrap::BreakWord`；`xy-text` 只保留中文薄规则与阅读器能力（避头尾 `——`/`……`/常见禁则前禁断、标点挤压、两端对齐、章首标题块、段距/首行缩进、分页、连续布局、选区几何）。
- 分页与滚动共用同一整形/断行/薄规则/标题/字体回退实现；`xy-text → PageScene → xy-render → Slint Image`，Slint 不计算字宽与断行。
- 输入 `ChapterDoc`、`PageScene`、`PageIndex` 与锚点约定（§2、§3、§7）保持兼容；新增 `ContinuousLayout` 输出整章行盒/图片/分隔线/总高度/整章指纹及 `max_scroll`/`viewport_scene`/`tile_scene`/`visible_lines`/`scroll_y_for_char_offset`/`char_offset_for_scroll_y`。

### 11.2 字体来源与回退

| 来源 | 逻辑 ID | 规则 |
|---|---|---|
| 系统默认 | `system-default` | 默认字体，离线可用；唯一缺字回退目标，不遍历其他系统字体 |
| 思源宋体 CN 地区子集 | `builtin:source-han-serif-cn` | 按需下载，SHA-256 校验，不随包内置，OFL 1.1 |
| 霞鹜文楷 GB | `builtin:lxgw-wenkai-gb` | 同上 |
| 霞鹜文楷屏幕版 GB | `builtin:lxgw-wenkai-gb-screen` | 同上 |
| 导入字体 | 用户导入本地文件 | `.ttf/.otf`、≤50MiB，仅本地使用，不上传不分发，无授权提示 |

- 下载：主 URL + 镜像 + OFL 许可证，≤64MiB，写入 `.part` 后原子落盘并校验大小/SHA-256/许可证非空；失败可重试且不记为已安装；下载后重启仍可用；当前字体不可删除，删除其他字体后回退系统默认且不丢进度。
- 回退：缺字只回退到系统默认字体（`font_slot=1`）；内置/导入字体不参与自动回退；主字体与回退字体实际字节指纹写入渲染缓存键与分页/流缓存键，字体更新/切换自动失效。
- 字体清单、URL、大小、SHA-256 与许可归档见 `docs/test/evidence/typography-plan015/p015_phase8_fonts_manifest_20261227.md`。

### 11.3 样式与标题

- 章首标题（目录标题优先；空标题兜底「未命名章节」；正文首行与标题去重）：字号 1.5×、字重 700、不缩进、单行居中、长标题整块左对齐、标题下间距 `heading_gap_em` 默认 1.5em（不叠加首段段距）、标题块不跨页拆分且不落页尾；二级/三级小标题保持左对齐。
- 字距 `letter_spacing_em` 0–0.5em 默认 0，步进 0.01em；行距 1.0–3.0；段距 0–3.0em；首行缩进 0/2em。
- 繁简转换默认关闭，`t2s`/`s2t` 在文本层转换、不回写原书源，回退原文时保留恒等映射；缓存键含 OpenCC 版本/模式。

### 11.4 分页与连续滚动

- 分页规则保持 §6；新增连续布局不分页：整章按正文栏宽排布，`scroll_y` 以整章布局顶边为 0，范围 `[0, max_scroll]`，`max_scroll = height - viewport_height`；偏移 0 回到章首顶部并显示合成标题，其余偏移将目标行顶对齐视口顶边；视口切片与偏移回读共用同一坐标系与 0.01px 边界容差。
- 视口按 512 逻辑像素瓦片按需渲染，`StreamCache` 默认 **16 MiB** LRU（Phase 5 已调整，旧 48 MiB 性能证据尚未重跑），仅滚动模式启用、当前视口 + 预取 1 块，与分页位图缓存互斥且切换时清空对方；缓存键覆盖布局指纹、场景指纹、栏宽、块范围、瓦片索引/高度、主题、DPR、字体/回退链指纹、繁简指纹；滑出回收、预取下一瓦片。几何缓存窗口按当前章±1 章保留且每章仅保留当前阅读模式布局（分页不长期保留 `ContinuousLayout`），16 MiB 软上限、不落盘；`GeometryCache` 保存当前章窗口快照与相邻章进度映射；`TextChapterLayout` 已接入当前章几何同步、相邻章后台预排（仅已缓存网络章/本地 TXT，current±1）与切章同输入签名命中复用，窗口外或作用域过期结果丢弃（`XY-IMPL-071` 第七批）。
- 滚动输入：滚轮/触控板/拖动滚动条/滚动条轨道点击/方向键行滚动/PageUp/PageDown/Space/底栏按钮（±0.85 视口高）；章末继续向下滚触发下一章、章首继续向上滚触发上一章；底栏显示「本章 x% · 字符 a / b」与滚动进度，不显示页码；进度/书签始终按章节字符偏移保存（400ms 节流，滚动条释放/翻屏/切章/退出立即保存）。
- 章节/标题/同步偏移/布局指纹变化触发原文锚点重定位；主题与 DPR 仅通过缓存键隔离重渲染；连续布局缺失或错误回退分页并提示「当前章节不支持滚动排版，已回退分页显示」。

### 11.5 验证与边界

- 自动化：`xy-text` 黄金 25 + 锚点 5 + Phase 4/7 单测；`xy-render` stream 3 单测；`apps/reader-slice` 24 passed / 2 ignored；根 workspace 106 目标 **484 passed**；`xy-local` 通过；`ui_gate` 741 行 0 error/0 warning；`engine_gate` members=22 0/0；10 个核心 crate Android aarch64 check rc=0；39 个触碰 Rust 文件 rustfmt 通过。
- 性能（release，`scroll_bench`）：5k 字连续布局 p50 2.096ms、10k 字 4.143ms；512px 瓦片冷渲染 p50 6.397ms；10k 字滚动模拟 >16.7ms 帧 0、缓存 21 瓦片/46.1MiB、RSS 102.3MiB。
- 边界：无显示环境未做人工视觉/手感验收与 Android 真机帧率；自动翻页真实定时器、全书跨章搜索、超长章分段布局、对齐方式与页边距真实排版未纳入本版；**2026-12-27 Phase 8 已删除旧兼容排版生产回退路径与 `XY_LEGACY_LAYOUT` 开关**：系统默认字体不可用时返回明确布局错误，生产/测试装配均只走 Parley 单一链路；**2026-12-30 已按用户确认删除 `xy-reader-text::LayoutEngine` 旧自研引擎及配套 `layout_chapter`**（见 §11.6），旧引擎仅保留在删除前的旧分支 `task/windows-build-plan026-20261230`（HEAD `149552b`）中。

### 11.6 旧自研排版引擎删除（2026-12-30，用户确认）

- 删除对象：`crates/xy-reader-text/src/lib.rs` 中的 `LayoutEngine`（构造/`font_family`/`try_layout`/`layout`/旧字体集合/`next_block_min_height`/`Page`/`finish_page`/`ShapedCluster`/`break_paragraph`/`place_paragraph`）与一次性 `layout_chapter(font_data, doc, opts)`，以及不再需要的 `parley::fontique/style` 导入。
- 保留共享模型与夹具：`LayoutError`、`LayoutOptions`、`Block`、`ChapterDoc`、`Anchor`、`PageItem`、`PageScene`、`LayoutResult`、`PageIndex`、锚点/指纹函数（`phase0_sample_doc`、`long_doc`、`layout_fingerprint_sha256`）与 `TextChapterLayout`/`PageRenderSnapshot` 导出。
- 当前唯一排版权威入口：`ParleyLayoutEngine::new(FontStack)`，`try_layout`/`try_layout_with_title`/`try_layout_continuous`/`try_layout_continuous_with_title`；一次性入口 `layout_chapter_parley(stack, doc, opts)`。生产链路 `TextChapterLayout → ParleyChapterAdapter → parley_pages/parley_line/parley_continuous/parley_title` 不变。
- 测试与示例迁移：`golden.rs` 25 条与 `anchors.rs` 5 条改由 `ParleyLayoutEngine`/`layout_chapter_parley` 驱动；`anchors.rs` 字体/选项错误入口改为 `FontError::EmptyFont`/`MissingSystemDefault`/`LayoutError::InvalidOptions`；`xy-reader-render` 的样式基准指纹与样张像素参考更新为 Parley 输出；`typography_bench`/`typography_probe`/`s3-render`/`p015-typography`/渲染 bench 全部移除旧引擎分支。
- 门禁：`crates/xy-reader-text/src/lib.rs` 行数从 1588 降至 872（`engine_gate.py` G5 棘轮只降不升）；`xy-reader-text` 测试 75 passed（18 unit + 5 anchors + 25 golden + 9 block + 3 paging + 4 thin + 4 continuous + 7 pipeline）。

### 11.7 排版生产缺口修复（2026-12-30，用户确认）

- **超高图截断（P6）**：`parley_pages::fit_image_size` 统一计算图片尺寸；`h > content_h` 时按 `content_h / h` 等比缩放 `w/h`，保证单图不溢出内容区；`next_block_min_height` 对图片使用缩放后的高度，P2 标题保留判断与实际排版一致；连续滚动模式仍按自然高度排布，不做分页截断。
- **标点挤压行内纠偏（§5.1）**：新增 `parley_punct`。预排版 `LetterSpacing` 仍让 Parley 在测宽/断行前计入 `-0.5em`；行提取时按真实行范围重算，跨行对恢复 `+0.5em`，行内对保证簇 `advance ≥ 0`（通过校正字形位置与行自然宽度，保持两端对齐计算一致）。
- **静默降级清理**：`parley_line::extract_layout` 对 `text.get(byte_range)` 改为返回 `LayoutError::Internal`，不再 `unwrap_or("")` 吞掉非法 UTF-8 边界；同步移除 `parley_line` 的未使用 `_unused` 包装。
- **测试**：新增 `parley_phase4_thin::punctuation_compression_does_not_leak_across_line_break`、`parley_phase4_paging::oversized_image_scales_into_content_area` 与 `parley_punct` 2 条单元测试；`xy-reader-text` 79 passed（原 75 + 2 集成 + 2 单元）。

| 版本 | 日期 | 说明 |
|---|---|---|
| v0.1 | 2026-12-22 | 初稿：基于 S3 最小实现与 25 条黄金用例固化规则 |
| v0.2 | 2026-12-23 | T16：章节字符偏移 ↔ 块锚点、定位 API、`LayoutOptions` 校验与公共入口、锚点用例 5 条 |
| v0.3 | 2026-12-27 | XY-PLAN-015 新基线：内置优先/薄自研/单一真源；系统默认+按需字体+导入字体与唯一回退；章首标题/字距/繁简/连续滚动/瓦片缓存/坐标口径；测试与性能证据同步；`XY-ADR-0016` 补充修订 ADR-0005 决策 1 |
| v0.3（补充） | 2026-12-29 | `XY-PLAN-025 v1.1` / `XY-ADR-0019`：§11.4 目标将 `StreamCache` 48→16 MiB、仅滚动模式与当前视口+预取 1 块、与分页位图互斥；补充几何当前章±1/当前模式布局/16 MiB 软上限/不落盘；`XY-IMPL-071` 起 `StreamCache` 默认 16 MiB 已落地、几何缓存组件已提供但多章预排未接线，旧性能/测试证据对应 48 MiB 实现，未重测前不宣称达标 |
| v0.3（补充） | 2026-12-29 | `XY-IMPL-071` 第七批：§11.4 更新为当前章几何、相邻章后台预排（仅已缓存网络章/本地 TXT）与切章输入签名命中复用已接入，窗口外/过期结果丢弃；Linux headless 16 MiB `StreamCache` 基准已重测（主 P90 4.63ms、scroll p90 0.020ms、>16.7ms=0），Windows/Android 真机未验收 |
| v0.3（补充） | 2026-12-30 | 删除 `xy-reader-text::LayoutEngine` 旧自研引擎与 `layout_chapter`，新增 §11.6；黄金/锚点/渲染参考/示例/spike 全部迁移到 Parley 单一链路；历史 §7.3 标注为 T16 历史接口 |
| v0.3（补充） | 2026-12-30 | 修复 P6 超高图溢出（`fit_image_size` 等比缩放至 `content_h`，P2 同步）与 §5.1 标点挤压跨行/负 advance（`parley_punct` 行内纠偏），新增 §11.7；清除 `extract_layout` 的 `unwrap_or("")` 静默降级 |

---

## 12. CHAIN-05 实现口径（2026-12-29，已实现；差异见 `XY-IMPL-066`）

> 依据 `XY-PLAN-024`/`XY-IMPL-066`；已实现 `build_doc_with_images` 按锚点注入 `Block::Image`、分页沿用既有整块挪页，图片块不占正文字符；过滤净化改变文本长度时锚点仅 clamp 近似映射。

- 已实现：`Block::Image` 由章节内容资源引用在排版前按正文 `anchor_char` 注入（行首前/行末后/章末追加）；图片块不占正文字符偏移，书签/进度锚点仍按文本偏移计算。
- 分页：沿用图片整块挪页；**超高图按 P6 等比缩放至 `content_h` 不溢出内容区**（2026-12-30 修复）；首版不做浮动环绕/多栏。
- 缓存键：渲染层 `ImageSceneLayer::decorate_scene` 将资源 `content_hash` 追加到 `PageItem::Image.id`，页图/页帧/滚动瓦片缓存键随资源指纹变化；不触发全章重排。
- 已补 `parley_images` 锚点注入 2 项、`image_decode`/`image_layer` 各 1 项测试；分页 golden 全量回归通过。

---

## 13. 双页视图排版口径（2026-12-29，`XY-PLAN-026 v1.0`，方案目标态·未实施）

> 术语统一为「**视图模式**」（`单页/双页`），不是“页面模式”。本节只定义双页视图与排版引擎的边界，不改现有单栏分页算法与 `columns=1` 约定。

- **不引入多栏排版**：`xy-text` 继续按单栏分页，`LayoutOptions.viewport` 仍为单个页面视口（含边距）；`ChapterLayout.pages`、`PageSpan`、页图 `PageScene` 均为单页语义。双页是桌面壳把相邻两个 canonical 页（`2k`、`2k+1`）成对显示的呈现方式，不改变 `xy-reader-text` 排版输出结构。
- **双页每页视口**：桌面 Shell 在 `view_mode=double` 且窗口宽 `≥840` 逻辑像素、`page_turn_mode≠scroll` 时，以 `page_w = clamp(floor((min(window_w - 48, 1268) - 28) / 2), 320, 620)`、`page_h = (window_h - 84).max(220)` 调用 `update_reader_viewport`；`READER_SPREAD_GAP=28`、`READER_SPREAD_SIDE_MARGIN=24`、单页视口上限 `620`。单页模式仍用 `clamp(window_w,320,768)`。
- **页配对与空页**：跨页索引 `k=floor(page_index/2)`，左页 `2k`，右页 `2k+1`；右页越界时仅左侧显示，不复制正文、不新增空白 `PageSpan`。翻屏/上一屏/下一屏以跨页为单位步进 2 页；章首/章末切章沿用既有规则。
- **重排与重锚**：切换单/双页导致 `viewport` 改变，必须按既有原文锚点/章节字符偏移重排后定位到包含该偏移的跨页；不得按旧页码恢复。几何/布局缓存键必须包含视口宽高，切换视图模式时清空当前章几何窗口与分页位图窗口（旧页宽结果不得复用）；相邻章预排在视口/视图变化后按新参数重算。
- **装饰不参与排版**：`hide_page_seam` / `hide_page_border` 只影响桌面壳 Slint 对开容器间距（28→0）、中央 1px 线、1px 边框与阴影；不影响 `page_w/page_h`、`ChapterLayout`、页图缓存键或阅读位置；不得把页缝/纸张边界烘焙进页图。
- **窄宽与滚动**：窗口宽 `<840` 时双页有效显示临时回退单页视口（保存偏好不变），`≥840` 恢复；`PageTurnMode::Scroll` 始终使用连续布局（§11），不进入双页分支。
- **内存**：双页当前跨页两张原图作为当前窗口原图，仍受既有 `PagedBitmapCache` 预算/缩略占位升级约束；不新增第二套页图缓存。