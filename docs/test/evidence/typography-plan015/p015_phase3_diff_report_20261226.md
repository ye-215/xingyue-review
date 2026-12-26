# XY-PLAN-015 Phase 3 新旧排版差异报告（2026-12-26）

- 对比命令：`typography_probe --mode old` vs `--mode new`，`tools/typography_compare.py`
- 原始数据：`p015_phase3_probe_old_20261226.json`、`p015_phase3_probe_new_20261226.json`、`p015_phase3_compare_20261226.json`
- 汇总：`samples=8 changed=2 severe=0 extra_samples=0 missing_samples=0`
- 模式：新链路为可选并行模式；生产默认仍是旧 `LayoutEngine`，切换默认需用户审批并更新预期。

| 样例 | 旧→新页数 | 旧→新行数 | 缺失字形 | 分类 | 结论 |
|---|---|---|---|---|---|
| empty_chapter | 1→1 | 0→0 | 0→0 | 完全一致 | 通过 |
| heading | 2→2 | 16→16 | 0→0 | 完全一致 | 通过 |
| image_divider | 2→2 | 8→8 | 0→0 | 完全一致 | 通过 |
| long_paragraph | 3→3 | 41→41 | 0→0 | 完全一致 | 通过 |
| missing_glyph | 1→1 | 2→2 | 2→2 | 完全一致 | 缺字 glyph id 0 诊断一致，通过 |
| pure_chinese | 1→1 | 12→12 | 0→0 | 完全一致 | 通过 |
| mixed_latin_numbers | 1→1 | 8→8 | 0→0 | 断行/对齐变化 | 页/行数不变，仅行断点或对齐坐标变化导致页指纹变化；无英文拆词、无丢字，属 Parley 真实字形宽度断行与两端对齐（末行左对齐）带来的预期改进 |
| punctuation | 1→2 | 14→15 | 0→0 | 分页变化 | 旧引擎含标点挤压，Parley Phase 3 尚未做标点宽度修正/挤压，标点行占宽略大导致末行溢出到第 2 页（14 行+1 行）；属已知差异，留 Phase 4 中文薄规则（标点挤压/对齐）补齐并回归 |

## 退出检查

- 无丢字：`severe=0`，全部样例 `char_count` 不变，`missing_glyph` 一致。
- 无英文拆词：`mixed_latin_numbers` 行数 8→8；Parley 用例验证拉丁词与超宽 token 行为（`OverflowWrap::BreakWord` 兜底）。
- 无缺字空白：缺字样例 `missing_glyph=2` 两侧一致，导入/内置测试字体缺字仅回退 `system-default`，`missing_glyphs` 字段可诊断。
- 差异均有解释且不阻塞：`punctuation` 归 Phase 4 标点挤压；`mixed_latin_numbers` 为行断点/对齐改进；默认旧引擎保持，用户现有阅读行为不变。
- 性能：debug 探针新链路耗时高于旧（如 `mixed_latin_numbers` 1310→11235us、`punctuation` 2273→14497us），仅作方向记录，不作 Phase 6 ≤15% 正式门禁依据（需 release 基准）。
