# XY-IMPL-082：排版生产缺口（超高图与标点挤压）修复实施记录 v1.0

- 日期：2026-12-30
- 分支：`task/remove-legacy-text-engine-20261230`（在 `XY-IMPL-081` 之后继续提交）
- 范围：`xy-reader-text` 生产 Parley 链路的两项真实缺口与一处静默降级
- 状态：已实现并完成本机验证，已提交并推送至本分支

## 1. 问题来源

`XY-IMPL-081` 删除旧自研 `LayoutEngine` 时确认，旧引擎源码审查报告中的多数问题随删除消失，但生产 Parley 链路仍独立存在：

1. `parley_pages::place_image` 不做超高图截断/缩放，单图可超出内容区，违反 `XY-SPEC-002 §12` 与 `G20` 内容区约束。
2. `parley_line` 的标点挤压通过全局字符对 `LetterSpacing((letter_spacing_em - 0.5) * font_size)` 预排版，未保证 `advance ≥ 0`，且断行把成对标点分到两行时会在行首误挤压。
3. `parley_line::extract_layout` 读取行文本使用 `text.get(byte_range).unwrap_or("")`，非法 UTF-8 边界时静默降级。

## 2. 修复内容

### 2.1 超高图（P6）

- `crates/xy-reader-text/src/parley_pages.rs` 新增 `pub(crate) fn fit_image_size(content_w, content_h, width_ratio, height_over_width) -> (f32, f32)`：
  - 常规图片保持 P6 公式：`w = content_w × clamp(width_ratio, 0.05, 1.0)`（≤ content_w），`h = w × max(height_over_width, 0.05)`；
  - `h > content_h` 时按 `s = content_h / h` 等比缩放 `w × s`、高置为 `content_h`，随后仍水平居中并走整块挪页，绝不从中间截断。
- `crates/xy-reader-text/src/parley_title.rs` 的 `next_block_min_height` 对 `Block::Image` 改用 `fit_image_size(...).1`，使 P2 标题不落页尾判断与实际图片高度一致。
- 连续滚动模式 `parley_continuous` 保持自然高度排布（可滚动查看），不做分页截断。

### 2.2 标点挤压（§5.1）

- 新增 `crates/xy-reader-text/src/parley_punct.rs`（127 行）：
  - `compresses_punctuation` 规则收敛到此模块，仅 STOP/CLOSE 规格表组合生效；
  - `compressed_starts(text)` 计算预排版阶段全局施加挤压的字符起点；
  - `correct_line_compression` 在行提取时按真实行范围重算：
    - 全局挤压但不在本行内（跨行对）：给行首标点簇补回 `+0.5 × font_size`，并平移后续字形，恢复行自然宽度；
    - 行内挤压且簇总 `advance < 0`：补足到 0（钳制），同步修正后续字形位置与两端对齐自然宽度 `width_delta`；
    - 关闭 `punctuation_compression` 时直接返回 0。
- `parley_line.rs` 保留预排版 `LetterSpacing`（维持“先于测宽/断行”），在 `extract_layout` 收集 cluster 的字符起始字节并调用 `correct_line_compression`；`natural` 计算叠加 `width_delta`。`parley_line.rs` 行数 417（基线 419，未增长）。

### 2.3 静默降级

- `extract_layout` 返回 `Result<ShapedParagraph, LayoutError>`；`text.get(byte_range)` 非 UTF-8 边界返回 `LayoutError::Internal`，不再 `unwrap_or("")`；`start_char/end_char` 直接用合法切片计数。
- 顺带删除 `parley_line.rs` 中未使用的 `_unused(FiqueStyle, FiqueWeight)` 包装与对应导入。

## 3. 测试

| 测试 | 覆盖 |
|---|---|
| `parley_punct::tests::cross_line_pair_restores_leading_punctuation` | 跨行行首标点恢复 `+0.5em`，后续字形平移 |
| `parley_punct::tests::inline_pair_clamps_negative_advance_to_zero` | 行内挤压负 advance 钳制到 0 |
| `parley_phase4_thin::punctuation_compression_does_not_leak_across_line_break` | `kinsoku=false` 下 `甲。。` / `。乙` 强制分行，第二行行首 `。` 不被误压缩，行宽 ≈48px |
| `parley_phase4_paging::oversized_image_scales_into_content_area` | 内容区 260×160、原图 260×520 → 80×160，居中 x=110，整块挪到第 2 页，底边不超内容区 |
| 既有 `golden` 25 条、`parley_phase4_paging::image_and_divider_blocks_move_without_splitting`、`parley_phase4_thin::punctuation_compression_applies_only_to_spec_pairs` 等 | 无回归 |

验证结果：

- `cargo test -p xy-reader-text --offline`：**79 passed / 0 failed**（20 unit + 5 anchors + 25 golden + 9 block + 4 paging + 5 thin + 4 continuous + 7 pipeline）
- `cargo test -p xy-reader-text -p xy-reader-render --offline`：**101 passed / 0 failed**（text 79 + render 22）
- `cargo fmt --all -- --check`：通过
- `python3 tools/engine_gate.py`：v1.6 **errors=0 warnings=0**（`parley_line.rs` 417 ≤ 基线 419；新增 `parley_punct.rs` 127；测试文件均 ≤400）
- `python3 tools/ui_gate.py`：`app.slint=759`，**errors=0 warnings=0**

## 4. 文档同步

- `docs/spec/XY-SPEC-002_排版引擎规格书_v0.3.md`：§5.1 明确“同一行内”与 `advance` 钳制；P6 补充超高图等比缩放规则；§12 更新超高图口径；新增 §11.7；版本表补 2026-12-30 修复记录。
- `00-项目文档总索引.md`：顶部新增 v5.94 记录。
- 新增本记录 `XY-IMPL-082`。

## 5. 边界与后续

- 未改连续滚动模式的图片高度策略（自然高度、可滚动），也不改 `Block::Image` 数据模型。
- 未做真实图片解码后像素级端到端页面截图验收；本次为排版层几何与文本行宽回归。
- 本分支在 `XY-IMPL-081` 提交 `f76fcbc` 后继续提交并推送。
