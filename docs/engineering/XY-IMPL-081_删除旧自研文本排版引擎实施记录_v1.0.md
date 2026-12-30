# XY-IMPL-081：删除旧自研文本排版引擎实施记录 v1.0

- 日期：2026-12-30
- 分支：`task/remove-legacy-text-engine-20261230`（从 `task/windows-build-plan026-20261230` @ `149552b` 创建；旧分支保留）
- 范围：`crates/xy-reader-text` 旧 `LayoutEngine` 与配套代码清理、测试/示例/spike 迁移、规范与索引同步
- 状态：已实现并完成本机验证；尚未提交/推送

## 1. 背景

`XY-SPEC-002 v0.3 §11.1` 与 `XY-IMPL-054/055` 已确立 Parley 为生产单一真源，旧自研 `LayoutEngine` 仅保留给黄金/锚点/对比测试与 `spikes/s3-render`。用户确认新建分支删除旧引擎源码并保留旧分支。

## 2. 代码删除与保留

### 2.1 删除对象

`crates/xy-reader-text/src/lib.rs`（1588 → 872 行）：

- 删除 `LayoutEngine` 及其旧排版实现：构造/`font_family`/`try_layout`/`layout`、旧字体集合、`next_block_min_height`、`Page`/`finish_page`、`ShapedCluster`、`break_paragraph`、`place_paragraph`。
- 删除一次性 `layout_chapter(font_data, doc, opts)`。
- 清理仅旧引擎使用的 `Cow`、`Arc`、`parley::fontique`/`parley::style`/`parley::{FontContext, LayoutContext, PositionedLayoutItem, StyleProperty}` 导入。

### 2.2 保留共享模型与夹具

`LayoutError`、`LayoutOptions`、`Block`、`ChapterDoc`、`Anchor`、`PageItem`、`PageScene`、`LayoutResult`、`PageIndex`、锚点/定位方法、`phase0_sample_doc`、`long_doc`、`layout_fingerprint_sha256`、`sample_chapter`、禁则常量与 `TextChapterLayout`/`PageRenderSnapshot` 导出均保留；生产链路 `TextChapterLayout → ParleyChapterAdapter → parley_pages/parley_line/parley_continuous/parley_title` 未改动。

### 2.3 当前公共入口

- `ParleyLayoutEngine::new(FontStack)`：`try_layout`、`try_layout_with_title`、`try_layout_continuous`、`try_layout_continuous_with_title`、`cache_key_sha256`。
- 一次性入口 `layout_chapter_parley(stack, doc, opts)`（`src/parley_contract.rs` 未变）。
- `README.md` 示例、`parley_layout.rs` 顶部注释与 `LayoutResult` 字段注释同步改为 Parley 口径。

## 3. 测试、示例与 spike 迁移

| 文件 | 迁移内容 |
|---|---|
| `crates/xy-reader-text/tests/golden.rs` | 25 条黄金用例改用共享 `parley_support::{engine, layout}` 驱动 `ParleyLayoutEngine` |
| `crates/xy-reader-text/tests/anchors.rs` | 5 条锚点/API 用例改由 Parley 引擎驱动；空字库/非系统默认字体栈/非法选项分别断言 `FontError::EmptyFont`、`FontError::MissingSystemDefault`、`LayoutError::InvalidOptions`；一次性入口改 `layout_chapter_parley` |
| `crates/xy-reader-text/tests/parley_support/mod.rs` | 扩展共用测试夹具（`face`/`engine_with_family`/`layout`/`long_cn`/`anchors_opts`/`located_lines`），文件 123 行 ≤400 |
| `crates/xy-reader-render/tests/render.rs` + `tests/support/mod.rs` | 样张与指纹测试改用 `ParleyLayoutEngine`；原 phase0/S3 指纹与像素参考常量更新为 Parley 输出（`e9deedd8…` / `266db459…` / `f626d904…`），测试名改为 `*_parley_sample_reference` |
| `crates/xy-reader-render/examples/bench.rs` | 改用 `FontStack` + `ParleyLayoutEngine::try_layout` |
| `crates/xy-reader-text/examples/typography_bench.rs` | 移除旧/新对比，改为 Parley 单链路基准 |
| `crates/xy-reader-text/examples/typography_probe.rs` | 移除旧模式分支，仅输出 Parley；`--mode old` 明确报已退场 |
| `spikes/s3-render/src/main.rs` | 改用 `ParleyLayoutEngine`；顺带清理未使用导入 |
| `spikes/p015-typography/src/main.rs` | `render_probe` 改用 `ParleyLayoutEngine` |
| `tools/typography_compare.py` | 注释说明基线为历史 `--mode old` 归档 JSON，当前探针仅支持 `--mode new` |

保留说明：`spikes/s1-slint-android` 为根 workspace 排除的历史 spike，且仍引用 M5-5 已删除的旧 `xy_text` 路径，不参与构建，本次保持不动。

## 4. 验证结果

| 检查 | 命令 | 结果 |
|---|---|---|
| 排版核心测试 | `cargo test -p xy-reader-text --offline` | **75 passed**（18 unit + 5 anchors + 25 golden + 9 block + 3 paging + 4 thin + 4 continuous + 7 pipeline） |
| 排版+渲染定向复测 | `cargo test -p xy-reader-text -p xy-reader-render --offline` | **97 passed / 0 failed**（text 75 + render 22） |
| 根 workspace 全量 | `cargo test --workspace --offline` | **534 passed / 104 目标 / 0 failed / 0 ignored**（日志 `/tmp/xy-remove-legacy-workspace-test.log`） |
| 示例/spike 编译 | `cargo check -p s3-render -p xy-reader-render --tests --examples --offline`、`cargo check -p xy-reader-text --examples --offline`、`cargo check -p p015-typography --offline` | 全部 rc=0 |
| 格式 | `cargo fmt --all -- --check` | 通过 |
| 架构门禁 | `python3 tools/engine_gate.py` | v1.6 members=15 target_crates=11/11，**errors=0 warnings=0** |
| UI 门禁 | `python3 tools/ui_gate.py` | `app.slint=759`，**errors=0 warnings=0** |

测试适配说明：Parley 行盒对非整数像素行高（44px × 1.9 = 83.6）取整为 84；`anchors.rs` 对字号 44/行距 1.9 的行高断言由 ±0.01 放宽为 ±0.5px 舍入容差，其余几何/锚点断言不变。未删除黄金/锚点测试，25 + 5 条全部继续在 Parley 链路运行并通过。

门禁行数：`golden.rs` 675（基线 677）、`render.rs` 477（基线 478）、`anchors.rs` 368（新文件 ≤400）、`parley_support/mod.rs` 123、`support/mod.rs` 23。

## 5. 文档同步

- `docs/spec/XY-SPEC-002_排版引擎规格书_v0.3.md`：新增 §11.6「旧自研排版引擎删除」、§7.3 标注 T16 历史接口、§11.5 边界更新、路径/命令改为 `crates/xy-reader-text`、版本记录补充 2026-12-30。
- `docs/adr/XY-ADR-0016_排版内置优先与单一真源及多来源字体_v1.0.md`：决策 6、成本/后续与修订记录更新为旧引擎已删除。
- `00-项目文档总索引.md`：顶部记录 v5.93 条目。
- 新增本记录 `XY-IMPL-081`。

## 6. 回退与后续

- 旧分支 `task/windows-build-plan026-20261230`（@ `149552b`，本地与 `origin`/`github` 同步）完整保留旧引擎代码，作为回退基线。
- 本分支尚未提交/推送；待用户确认后提交并推送至 `origin`/`github`。
- 与旧引擎删除独立的生产缺口（超高图片截断、标点挤压钳制/跨行）不在本次范围，另行跟进。
