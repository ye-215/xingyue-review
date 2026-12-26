# XY-PLAN-015 Phase 4 新旧排版差异报告（2026-12-26）

- 对比命令：`typography_probe --mode old` vs `--mode new`，`tools/typography_compare.py`
- 原始数据：`p015_phase4_probe_old_20261226.json`、`p015_phase4_probe_new_20261226.json`、`p015_phase4_compare_20261226.json`
- 汇总：`samples=8 changed=1 severe=0 extra_samples=0 missing_samples=0`
- 模式：新链路仍为可选并行模式；生产默认仍是旧 `LayoutEngine`，切换默认需用户审批并更新预期。

| 样例 | 旧→新页数 | 旧→新行数 | 缺失字形 | 分类 | 结论 |
|---|---|---|---|---|---|
| empty_chapter | 1→1 | 0→0 | 0→0 | 完全一致 | 通过（空文档 P8 兜底 1 空页） |
| heading | 2→2 | 16→16 | 0→0 | 完全一致 | 指标一致；新路由首块 Heading 按章首标题处理（单行居中/换行左对齐由新增用例断言，compare 指纹不含 x 几何） |
| image_divider | 2→2 | 8→8 | 0→0 | 完全一致 | 通过（图片/分隔线整块换页、24px 分隔线） |
| long_paragraph | 3→3 | 41→41 | 0→0 | 完全一致 | 通过 |
| missing_glyph | 1→1 | 2→2 | 2→2 | 完全一致 | 缺字 glyph id 0 诊断一致，通过 |
| pure_chinese | 1→1 | 12→12 | 0→0 | 完全一致 | 通过（薄规则与逐簇两端对齐后页/行/指纹一致） |
| punctuation | 1→1 | 14→14 | 0→0 | 完全一致 | Phase 3 的 1→2 页/14→15 行回归已修复：标点挤压 + 成对不拆后与旧引擎一致 |
| mixed_latin_numbers | 1→1 | 8→8 | 0→0 | 断行/对齐变化 | 页数/行数/文本一致、无拆词与丢字；仅行内字形坐标指纹变化——新链路为 Parley 断行 + 行结果后逐簇分配两端对齐增量，旧引擎为自研断行为自研分簇，行内 x 分布不同，属预期实现差异 |

## Phase 4 覆盖说明

- 中文薄规则：`kinsoku=true` 时 Parley `LineBreak::Strict` + `OverflowWrap::BreakWord` + `LineBreakOverrideFn` 禁止在 `—`/`…` 前断行并保持成对内部不拆；`kinsoku=false` 退回 `Normal` 且不挂 override。标点挤压通过公开 `StyleProperty::LetterSpacing` 对 `STOP_PUNCT`/`CLOSE_PUNCT` 组合后字符减 `0.5em`，不接管整行断行。
- 两端对齐：Parley `Alignment::Justify` 仅按空白统计 opportunities，纯中文行无效果；Phase 4 先按 `Start` 断行，再对非末行按规格 §5.4 按簇分配剩余宽度（末行/`Explicit` 不拉伸），右侧贴齐内容右缘。
- 标题块：目录标题优先、空标题兜底“未命名章节”、正文首行与标题相同去重；章首标题单行居中、多行整块左对齐、字号 `1.5×`/700/不缩进；标题不跨页拆，放不下且页首也无法容纳时独占页；`heading_gap_em` 替代首段段距不叠加。
- 分页：页首段距抑制、widow control、图片/分隔线整块换页、逐行 P4 换页、空页守卫。
- 锚点：合成标题 `TextLine.synthetic=true`，不进入页 first/last、定位、选区/复制与 `page_text`；正文与书签仍按原文字符偏移恢复；store 缓存键纳入标题文本，标题变化失效。
- 繁简：关闭保持原文；简体 `t2s`、繁体 `s2t`；转换失败回退原文并保留恒等偏移映射（单测模拟第二行失败）；缓存键区分模式/开关/OpenCC 版本；字号/行距/繁简变化后同一原文字符偏移仍命中包含它的 PageSpan。

## 退出检查

- 无丢字：`severe=0`，全部样例 `char_count` 不变，`missing_glyph` 一致（2→2）。
- 无英文拆词：`mixed_latin_numbers` 行数 8→8，Parley 用例覆盖拉丁词与超宽 token 行为。
- 无缺字空白：缺字样例两侧一致，仅回退 `system-default`，`missing_glyphs` 可诊断。
- 差异均有解释：`punctuation` 已与旧引擎一致；`mixed_latin_numbers` 仅行内对齐几何指纹变化；默认旧引擎保持，用户现有阅读行为不变。
- 测试：`xy-text` 53 passed（lib 25、anchors 5、golden 25、parley_pipeline 7、phase4_block 9、phase4_paging 3、phase4_thin 4）；`xy-reader-store --features compat-ports` 30；`xy-reader-app` 41 lib + 集成全过（含 `parley_font_registry` 3）；`xy-reader-model` 26；`xy-reader-platform` 12；workspace（排除 `xy-local`）105 目标 472 passed / 0 failed；`xy-local` 15 passed。
- 门禁与格式：`engine_gate.py --json` members=22 / errors=0 / warnings=0；触碰路径 `rustfmt --check` 通过；`cargo fmt --all -- --check` 通过；新文件 ≤400 行（`parley_line` 376、`parley_pages` 365、`parley_layout` 113、`parley_title` 69、`parley_scene` 54、测试 303/143/135、`parley_adapter` 257、`text_layout_tests` 274、`script.rs` 387）。
- 证据：`p015_phase4_probe_old_20261226.json`、`p015_phase4_probe_new_20261226.json`、`p015_phase4_compare_20261226.json`、`p015_phase4_diff_report_20261226.md`、`p015_phase4_checks_20261226.txt`。