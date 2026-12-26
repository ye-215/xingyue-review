# XY-PLAN-015：排版“内置优先 + 单一真源”与字体改造实施方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | XY-PLAN-015 v1.0（补充 12，2026-12-27 Phase 8 清理完成） |
| 日期 | 2026-12-26 |
| 状态 | **执行中（方案 A：Phase 0–8 代码、文档、证据与旧兼容排版生产回退路径清理均已完成；仅无显示环境人工 UI 验收与计划关闭待用户确认）**：`XY-ADR-0016`、`XY-SPEC-002 v0.3`、`XY-SPEC-003 v1.5` 滚动契约、`XY-DESIGN-006` 补充 7、三款字体清单/SHA 归档、`XY-IMPL-053/054` 已提交 `dfb7c46`/`332ebb4`/`d8f9316`；2026-12-27 已随 **M5-4（`b8b163a`，`XY-IMPL-055`）** 将 `xy-text`/`xy-local`/`xy-render` 迁入 `xy-reader-text`/`xy-reader-local`/`xy-reader-render`，`xy-reader-store::compat` 适配层迁入新 crate，生产/测试/渲染统一 Parley 单一真源，系统默认字体缺失返回明确 `LayoutFailed` 错误；当前根 484 / 106 目标（`--exclude xy-reader-local`；`xy-reader-local` 15 passed）、切片全量测试已由 8 GiB 主机基于 `b8b163a`/`main a1c8a89` 补跑通过（24 passed / 2 ignored，`7fd2c3c`）、`app.slint=741`、`engine_gate` v1.4 22 members（9 个引擎 crate） |
| 性质 | 实施计划（排版/字体专项，不占 VS 编号）；`XY-SPEC-002`、`XY-ADR-0005` 的后续修订执行文件 |
| 上位依据 | `XY-SPEC-002 v0.2`（排版引擎规格）；`XY-ADR-0005`（Parley + vello_cpu/tiny-skia）；`XY-ARCH-007 v2.0`（crate 白名单/目录/长度棘轮）；`XY-ARCH-008 v1.0`（多平台 UI 架构）；`XY-DESIGN-006 v1.0`（纸墨阅读界面规范）；`XY-PLAN-014 v1.0（补充 2）`（M5-4 迁移） |
| 直接约束 | `XY-SPEC-002`、`XY-ADR-0005`、`XY-ARCH-005/007/008`、`XY-DESIGN-005/006`、`XY-ENG-001/002`、`XY-PLAN-006/013/014`、schema v11 冻结 |
| 事实基线（2026-12-26 05:07 +08 快照，Phase 0 冻结，HEAD `ea8ac8b`） | M5-3 已完成（代码 `618605f` + 文档/证据 `ea8ac8b`），`xy-reader-data` 已并入 `xy-reader-store`；M5-4 **尚未开始**；排版/本地 TXT 适配层当前在 `crates/xy-reader-store/src/compat/{text_layout,local_txt}.rs`（`compat-ports` 可选 feature，M5-4 才迁往 `xy-reader-text/local`）。干净基线 worktree `/tmp/xy-plan015-clean`（detached `ea8ac8b`，`git status --short` 0 行）：根 **436 passed / 102 目标**、排版三 crate **55 passed**（`xy-text` golden 25 + anchors 5、`xy-local` 15、`xy-render` 10）、切片 **18 passed** + build **0 warning**、`engine_gate` **v1.3**（21 members，0/0）、`ui_gate` **`app.slint=686` 0/0**、fixture 200 OK、`cargo fmt --all -- --check` 通过；证据 `docs/test/evidence/typography-plan015/p015_phase0_*`。代码事实（HEAD）：`crates/xy-text/src/lib.rs` **1527 行**（`LayoutOptions` 已有 `letter_spacing_em`/`paragraph_spacing_em`/`first_line_indent_em`/`heading_scale`/`keep_heading_with_next`）；`ReaderSettings` 与 `LayoutSpec` **无字距字段**；`TextChapterLayout` 只返回 `ChapterLayout{pages: Vec<PageSpan>, char_count}`，丢弃 `PageScene`；`apps/reader-slice/src/reader_text.rs` 为前端估算字宽重排。主工作区最新 WIP 快照（2026-12-26 05:07 +08）：`git status --short` **44 条（31 M + 13 ??）**，未跟踪文件 16 个 = 本计划 Phase 0 文件 7 个（`XY-PLAN-015` 本文、`crates/xy-text/examples/typography_probe.rs`、`tools/typography_compare.py`、`docs/test/evidence/typography-plan015/` 4 文件）+ 并行会话 UI/原型 9 个；并行 WIP 覆盖 `apps/reader-slice/ui/**`（HEAD `app.slint=686`；工作区 WIP 版当前 `667` 行）、`src/{bindings/reader.rs,bindings/settings.rs,layout.rs,shell/overlay.rs,shell/window.rs,ui_model.rs}`、`00-项目文档总索引.md`、`README.md`、`DESIGN-006`/`OVERVIEW-001`、`ui-prototype-paper-ink-v2-win.html` 与新 UI 组件/路由；上述并行 WIP 未被本计划读取/修改/暂存（基线以干净 worktree 为准）。 |
| 一句话 | **能把整形、断行、对齐、首行缩进、字体回退交给 Parley 的全交出去；`xy-text` 只保留中文薄规则、章首标题块、分页与锚点；`reader-slice` 只显示 `xy-render` 页图与选区覆盖层；字体按“系统默认 + 三款按需下载字体 + 本地导入”统一注册并以文件指纹隔离缓存；覆盖/滑动与滚动模式都在本计划范围内。** |
| 阅读顺序 | §1 目标与原则 → §2 能力归属 → §3 约束核对（含冲突与处置）→ §4 排版约定 → §5 字体方案 → §6 接口与缓存 → §7 阶段 Phase 0–8 → §8 验收/回退 → §9 文档同步 → §10 决策记录 |

---

## 1. 目标与原则

1. **内置优先**：Parley 0.14 已提供的整形、样式、通用断行、对齐、首行缩进（`Layout::set_text_indent`）、字体回退与命中几何直接使用；不重复造一套。
2. **薄自研**：只保留 Parley 不提供的中文避头尾、标点挤压、章首标题块约束、阅读器分页（P1–P8）、字符锚点、缓存与渲染桥。
3. **单一真源**：`xy-text` 的 `PageIndex`/`PageScene` 是唯一排版结果；`apps/reader-slice` 删除 `ReaderTextLayout` 估算重排，Slint 不再计算字宽和断行。
4. **设置端到端生效**：字体、字号、字距、行距、段距、首行缩进、对齐、主题实际影响排版和页图；现有 `LayoutOptions` 已有字段不重复新增，只补缺失的下行接线。
5. **字体三层来源**：默认跟随系统；三款按需下载字体（不随包内置）；支持导入本地字体；统一走字体注册表与回退链。
6. **进度不丢**：阅读进度按字符偏移/锚点恢复，不按页码；重排、换字体、缓存失效后仍定位到原字符附近。
7. **不改范围外能力**：不处理正文抓取乱码/缺分段/广告清洗，不换排版引擎，不做竖排/多栏/EPUB CSS，不新增数据库表或迁移。

## 2. 能力归属

| 能力 | 归属 | 说明 |
|---|---|---|
| 字形整形、字重、字号、行高、字距 | **Parley** | `StyleProperty`；`letter_spacing_em` 已存在于 `LayoutOptions` 并传给 `LetterSpacing` |
| 通用断行、英文单词不拆 | **Parley** | 改为 `break_all_lines(Some(width))`；不再 `break_all_lines(None)` 后完全自研断行 |
| 两端对齐 | **Parley + 薄修正** | 以 Parley 对齐为基础，标点挤压后修正行宽 |
| 字体回退 | **Parley/fontique + 字体注册表** | 系统字体/内置字体/导入字体统一注册；按回退链补缺字 |
| 首行缩进 | **Parley** | 每段独立 `Layout`，断行前调用 `set_text_indent(first_line_indent, IndentOptions)`；标题/不缩进块不设置 |
| 段间距 | **Parley 逐段布局 + 块叠放** | 段间加 `paragraph_spacing_em`，页首不加；不涉及字宽与断行 |
| 章节标题块 | **Parley 排标题 + 薄块布局** | 章首插入 `Heading` 块，只排第一页；标题下加 `heading_gap_em`（默认 1.5em） |
| 中文避头尾、标点挤压 | **薄自研** | 基于 Parley 行结果做断点/宽度修正；保留 `kinsoku`/`punctuation_compression` 开关 |
| 分页、标题不落页尾、孤行、图片整块挪页 | **自研** | `xy-text` 分页器 P1–P8；`PageIndex`/`PageScene` 契约不变 |
| 命中、选区几何 | **Parley 几何** | cluster/glyph 坐标映射回字符偏移；不在 Slint 侧估算 |
| 字体注册、系统字体查询、导入/删除 | **平台层 + `xy-text` 字体集合** | 平台负责文件选择/私有目录/权限；`xy-text` 接收字体字节与 family，不读路径 |
| 章节缓存、页图缓存、进度锚点 | **自研** | Host 与渲染桥；缓存键带字体与回退链指纹 |
| 页图渲染、选区层、查词、翻页 | **自研** | `xy-render` + `apps/reader-slice`；不改阅读页交互结构 |

## 3. 约束核对（2026-12-26）

### 3.1 可直接沿用

| 约束来源 | 条款 | 对本计划的结论 |
|---|---|---|
| `XY-SPEC-002 v0.2` §1/§3.2 | 已有 `Block::Paragraph/Heading/Image/Divider`、字号/行高/段距/缩进/对齐/字距/`heading_scale`/`keep_heading_with_next` | 复用现有数据模型与字段；**`letter_spacing_em` 已在 `LayoutOptions`**，本计划只补 `ReaderSettings`/`LayoutSpec`/平台/UI 下行接线 |
| `XY-SPEC-002` §6 | 分页 P1–P8：段距不跨页首、标题不落页尾、段末孤行、图片挪页 | 新主链路必须保持；作为 Phase 4 对照与回归基线 |
| `XY-SPEC-002` §7 | 锚点 `(block_idx, char_offset)` 与章节 `char_offset` 定位/恢复 | 保留；新标题块不得破坏已有进度（见 §3.2 冲突 3） |
| `XY-ADR-0005` 决策 2–4 | `vello_cpu` 主光栅、`tiny-skia+swash` 参考；上层只依赖 `PageScene`/`ReaderSurface` | 页图路线必须复用 `xy-render`，不绕过 `PageScene`；保留双后端对照能力 |
| `XY-ARCH-007 v2.0` §1/§2.8 | 目标 crate 白名单 11 个 `xy-reader-*`；旧 `xy-*` 最终退场；过渡适配只在 platform；每文件长度棘轮 | **不新增 crate**；字体注册表放 `xy-reader-platform`/壳层启动装配，`xy-text` 只增纯字体 API；新代码放新模块（≤400 行），不把 1527 行的 `xy-text/src/lib.rs` 继续撑大 |
| `XY-ARCH-008 v1.0` | `app.slint` 只做根壳与路由；颜色/字号 token 只放 `theme.slint`（门禁规则 6）；UI 不依赖平台/排版细节 | 页图 `Image` 与选区覆盖层接入 Slint；不新增 Route/页面；`app.slint` 维持 ≤760 |
| `XY-DESIGN-006 v1.0` §阅读设置/§4.8 | 阅读设置包含字体、字号、字距、行距、段距、缩进；选区不改正文字体/字号/行距、不重排正文；滚动模式原为暂不可用 | 本计划补字体、字距入口；选区只叠加覆盖层；**D5 已确认滚动模式要做，作为本计划后续独立 Phase 7（不再长期禁用）**；Phase 7/8 同步 `XY-DESIGN-006` 滚动交互口径；不改页面结构 |
| schema v11 | 数据库冻结、无 `0012+` 迁移 | 字距/字体选择走既有 `reader.settings` JSON（`serde(default)` 兼容）；导入字体元数据写应用数据目录 `fonts.json`，不建表 |
| `XY-PLAN-014` 补充 2 | M5-4：旧 `xy-text/local/render` → `xy-reader-text/local/render`（git mv 级、行为等价） | 本计划与 M5-4 **串行**，不得并行改同一批文件；顺序与落点见 §3.3 |

### 3.2 已识别冲突与处置（必须落文档，不得静默违背）

| # | 冲突 | 现状条文 | 本计划口径 | 处置 |
|---|---|---|---|---|
| 1 | Parley 只整形、断行自研 | `XY-ADR-0005` 决策 1；`XY-SPEC-002` §4.2 用 `break_all_lines(None)`，§5 自研断行 | 改为 Parley 断行 + 中文薄修正；仅当 Phase 2 证明某项不可用才保留对应薄自研 | Phase 2 输出能力结论；切换默认前更新 `XY-SPEC-002 v0.3`，新增 `XY-ADR-0016`（或对 ADR-0005 的修订记录） |
| 2 | 单字体、关闭系统字体保证跨端一致 | `XY-SPEC-002` §4.1/§9：单字体、无回退链，以保证跨平台一致；`ADR-0005` 后果称跨平台规则统一 | 用户已明确**默认使用系统字体**；另提供内置与导入字体。跨端分页一致不再是承诺，改为**同设备/同字体确定性 + 字体指纹隔离缓存**；字符偏移恢复进度 | 在 `XY-SPEC-002 v0.3` 修订“跨端一致”为“同一解析字体/回退链下确定性”；`ADR-0005` 同步注记；验收改用同字体同端对照 + 换端不丢进度 |
| 3 | 章首合成标题与锚点 `block_idx` | `XY-SPEC-002` §2/§7 锚点 `(block_idx, char_offset)` 以 `ChapterDoc.blocks` 下标计 | 合成章首标题不得改变已有正文块的 `block_idx`：标题块单独存放在布局输入中（不作为正文 blocks 参与锚点编号），或统一用章节 `char_offset` 重映射；已有进度/书签必须能落回原字符 | Phase 1 设计阶段确定方案（推荐“非锚点标题块”，正文 `block_idx` 不变）；补旧进度/书签恢复测试；写入 `XY-SPEC-002 v0.3` |
| 4 | 标题样式默认值 | `XY-SPEC-002` §3.3：一级标题 1.5×、字重 700、`heading_scale=1.0`；本方案早期口径写 1.35–1.5×/600 | **以现行规格为准**：一级标题 `1.5×`、字重 700、`heading_scale=1.0`；只新增标题下间距 `heading_gap_em` 默认 1.5 | 不修改既有标题公式；`heading_gap_em` 写入 `XY-SPEC-002 v0.3` 与 `LayoutOptions` |
| 5 | 旧文件长度棘轮 | `XY-ARCH-007 v2.0`：新文件 ≤400 行；迁移旧文件不得增长，300 宜拆/600 评审；当前 `xy-text/src/lib.rs` **1527 行** | 不在旧 `lib.rs` 继续堆代码；新断行/字体/分页/场景逻辑按职责拆到新模块，`lib.rs` 只保留声明与兼容 re-export | Phase 3 起新代码落新模块；对触及的旧函数逐块迁出；门禁不新增告警，评审拆分成新文件 |
| 6 | UI 工作区 WIP 与验收口径 | 主工作区有并行会话持续编辑的 UI/壳层 WIP（HEAD `ea8ac8b` 的干净基线 `app.slint=686`；2026-12-26 05:07 +08 工作区 WIP 版 `667` 行、`git status --short` 44 条，含 `ReaderPage` 悬浮顶栏/米白主题/字体与繁简组件等） | 本计划不修改与所需接线无关的既有 UI WIP；**基线与每阶段验收以不含他人 WIP 的干净 worktree（HEAD+本计划提交）为准**，同时记录主工作区 WIP 范围；不把 WIP 混入提交 | Phase 0 已明确工作区状态并落盘干净基线；提交按阶段拆分，UI 文件改动仅限本计划需要的页图/选区/设置接线，且须在最新 UI 基线上单独核对 |
| 7 | 旧字体族取值与展示文案 | `ReaderSettings::sanitized()` 目前只接受 `default`/`serif`，其他值回落 `default`；`TextChapterLayout` 用两个内置测试字体映射 | 新增逻辑字体标识后，旧值 `default`/`serif` 必须保持兼容并映射到 `system-default`/`builtin:source-han-serif-cn`；导入字体标识不能被 `sanitized()` 静默清成默认 | Phase 1 修正校验：逻辑 ID 合法性由注册表验证；旧 JSON 读入兼容测试；无法解析的 ID 回退系统默认且给出提示（不丢原设置文案） |
| 8 | 字体导入与包体/许可 | 项目不内置书源/内容，现有 `assets/fonts/` 仅测试子集字体（OFL）；应用安装包体积敏感 | **2026-12-26 用户确认：三款字体按需下载，不随包内置**（思源宋体 SC 地区子集、霞鹜文楷 GB、霞鹜文楷屏幕版 GB；合计约 61.3 MiB）；默认系统字体离线可用；仅点击下载时联网并校验 SHA-256；三款均为 OFL 1.1，随应用分发/下载分发均附许可；导入字体仅本地私有目录、不再分发 | 清单、地址、SHA 与 UI 口径见 §5.4–§5.6；记录字体来源与许可清单；验收统计下载缓存体积与许可展示 |
| 9 | 繁简设置先有 UI、无字段与转换 | 用户已确认阅读设置加入“当前文字（简体/繁体）+ 繁简转换开关（默认关闭）”；当前 `ReaderScriptSettings.slint` 只有页面本地状态，`ReaderSettings` 无繁简字段，排版前也无转换层 | 字体只决定显示字形，不负责换字；文本层按需转换：关闭保持原文；简体开启 `t2s`、繁体开启 `s2t`（OpenCC），不写回原文；转换参与缓存键与进度映射 | Phase 1 增补设置字段与旧 JSON 兼容；Phase 2 验证 OpenCC 与偏移映射；Phase 3 接入转换层与缓存；Phase 4 验证转换用例；见 §5.6 |

### 3.3 与 `XY-PLAN-014` M5 的关系

- `XY-PLAN-014` E6-M5-4 会把旧 `xy-text`/`xy-local`/`xy-render` 以 **git mv 级、行为等价**迁到 `xy-reader-text`/`xy-reader-local`/`xy-reader-render`，且 M5-6 壳改名 `apps/reader-slice` → `apps/reader-desktop`。
- **当前事实（2026-12-26 Phase 0）**：M5-3 已完成，`xy-reader-data` 已并入 `xy-reader-store`，排版/本地 TXT 适配层暂在 `xy-reader-store::compat`（`compat-ports` 可选 feature）；M5-4 尚未开始。**用户已确认选方案 A**：先按本计划完成 Phase 0–8（在旧 `xy-text`/`xy-render` 与 store `compat` 适配层上实施），之后 M5-4 再整体搬迁到新 crate 名并删除 `compat-ports`。
- 本计划改变排版/字体行为，**不得与 M5-4 并行修改同一文件**。执行前确认顺序：
  - **方案 A（推荐，M5-4 尚未开始）**：先按本计划完成 Phase 0–8（仍在 `xy-text`/`xy-render`），M5-4 再整体搬入 `xy-reader-text`/`xy-reader-render`，搬迁时必须保持已完成行为与测试；
  - **方案 B（M5-4 已先完成）**：直接在 `xy-reader-text`/`xy-reader-render` 实施本计划，旧名不再引用。
- 无论哪种，M5-2 合并 app 时保持 `XY-IMPL-031/032` 的异步边界（固定工作池、结果队列、16ms 轮询、`reader_load` 代次丢弃）；排版重排只作用于内存正文，不触网。
- 开工前先核对 `git status` 与当前 HEAD：主工作区已有 UI WIP，不得把未确认的 UI 改动带入本计划提交。

## 4. 排版约定

### 4.1 正文段落

- 章节正文按自然段拆分，每段一个 Parley `Layout`。
- 段落样式：字体族、字号、字重 400、字距、行高、对齐；首行缩进在 `break_all_lines` 之前调用 `set_text_indent(first_line_indent_em × 字号, IndentOptions::default())`。
- 断行：`break_all_lines(Some(可用宽度))`，消费 Parley 返回的 line/glyph run/cluster。
- 段落叠放：段间加入 `paragraph_spacing_em × 字号`；**页首的块前段距为 0**；末行不拉伸。
- 不自行估算字宽；不调用 `break_all_lines(None)` 后再由自研断行重排。
- 中文薄规则只处理 Parley 未覆盖的部分：避头尾、成对标点挤压、行末/对齐修正；规则失败或关闭开关时退回 Parley 默认结果。

### 4.2 章节标题块

- 来源：优先取目录标题原文（如“第12章 风起青萍”），不重新拼编号；标题为空时用索引兜底为“第N章”或“未命名章节”。
- 正文首行若与目录标题规范化后相同，则把该行视为标题块，不再合成第二份；否则由排版输入提供合成标题。
- 标题只出现在本章第一页；后续页只排正文；阅读页顶栏的章节名独立保留。
- 标题作为 `Heading` 块由 Parley 按标题样式排版：
  - 样式沿用 `XY-SPEC-002` §3.3：`level=1` 为 `1.5 × 正文字号`、字重 700、`heading_scale=1.0`；不首行缩进；字体族沿用当前正文字体。
  - 对齐（2026-12-26 确认）：**章首标题默认水平居中**；只对章首标题生效，正文内二级/三级小标题仍左对齐；标题需要换行时整块左对齐（不居中），避免居中断行产生孤字；不两端对齐（单行不受影响）。
  - 允许标题自身换行；整个标题块不可跨页拆分；标题+至少 2～3 行正文不能在同页放下时整体挪到下一页（沿用 `keep_heading_with_next`，最小下一块高度按现行 P2 规则）。
  - 标题过高超过整页时兜底为标题独占一页，正文从下一页开始。
- 标题与正文间距 `heading_gap_em`：
  - 默认 **1.5em**（按正文字号计），有效范围 `1.0～2.0em`；
  - 口径为标题最后一行**行盒底边**到正文首段首行**行盒顶边**；
  - 属于标题块下边距；首段顶部段距清零，不叠加；
  - 标题换行时从最后一行算，不按第一行算；
  - 该间距与标题、至少 2～3 行正文绑定同页，空间不足一起换页。
- 合成标题块不占正文字符偏移，不参与选区/复制/查词；正文进度仍按正文字符偏移记录（见 §3.2 冲突 3）。

### 4.3 示例（默认 17px 正文、1.6 行高、1.5× 标题、1.5em 间距）

```text
页面上边距
“第12章 风起青萍”（约 25.5px，字重 700，不缩进）
heading_gap_em = 25.5px（行盒底边 → 首段行盒顶边）
首段（首行缩进 2em）
段间距 0.8em
第二段
……
页边距
```

## 5. 字体方案

### 5.1 三层来源与默认

| 来源 | 作用 | 默认 | 存储/说明 |
|---|---|---|---|
| **系统默认** | 零额外体积、跟系统观感一致 | **默认选中** | 逻辑 ID `system-default`；运行时解析为平台默认中文字体；离线可用，作为唯一缺字回退字体 |
| **内置可下载字体** | 各端都有可用中文阅读字体 | 未选中、按需下载 | 逻辑 ID `builtin:<key>`；**首版三款**：思源宋体 SC 地区子集（`builtin:source-han-serif-cn`）、霞鹜文楷 GB（`builtin:lxgw-wenkai-gb`）、霞鹜文楷屏幕版 GB（`builtin:lxgw-wenkai-gb-screen`）；全部 OFL 1.1，不随安装包内置 |
| **导入字体** | 用户个性化字体 | 空，本地生效 | 逻辑 ID `imported:<sha256>`；不自动同步/上传，仅本地私有目录 |

- `ReaderSettings.font_family` 使用逻辑 ID，保存时不写裸字体名；旧值 `default` → `system-default`、`serif` → `builtin:source-han-serif-cn` 兼容。
- 只有“正文字体”一个设置入口；标题沿用正文字体族并按 §4.2 加粗放大，不单独增加标题字体。
- **默认字体是系统默认**，不是思源宋体；三款字体是可选下载项。思源宋体用于推荐宋体正文，霞鹜文楷用于楷体风格，霞鹜文楷屏幕版用于屏幕阅读优化；三款均 Regular。
- 三款字体均为 OFL 1.1、按需下载；不打包版权不明字体；**不后台自动下载**，仅在用户点击下载时联网，下载后校验文件大小与 SHA-256，并保存许可证；合计下载体积约 61.3 MiB。清单、地址与哈希见 §5.4，UI 见 §5.5。
- 跨端口径：默认系统字体随设备变化，**不承诺不同设备页数一致**；同一设备、同一解析字体/回退链下分页与字符区间确定；进度按字符偏移恢复。

### 5.2 导入字体规则（2026-12-26 确认：保留导入）

- 首版支持 `.ttf` / `.otf`；`.ttc` 待 Parley/fontique 验证后再开放；不支持 `.woff/.woff2`。
- 限制：单文件 ≤50 MB；总数 ≤10 个或总计 ≤200 MB；超限在 UI 提示清理。
- 桌面端文件选择器；Android 用 SAF 文档选择器，不申请全盘存储权限。
- 后台解析验证：能否注册字体、读取 family/style、抽样检查常用汉字覆盖（缺失多时给警告但允许使用，缺字由回退链补）；解析失败不落盘。
- 复制到应用私有目录 `fonts/imported/<sha256>/font.ttf`，SHA-256 去重；元数据写 `fonts.json`（id、显示名、family、路径、哈希、大小、导入时间），**不改数据库 schema v11**。
- 管理：系统默认 / 三款可下载字体 / 导入字体同列于阅读设置字体弹层（见 §5.5）；显示示例、来源、大小；支持导入、设为正文、删除（仅导入字体与非当前已下载字体）；当前删除后回退系统默认并提示，阅读位置不丢。
- 仅本地私有目录、单机使用，不上传、不再分发；**不做授权/合规提示弹窗**（按用户 2026-12-26 确认去掉）。

### 5.3 回退链与字体指纹

统一回退顺序（2026-12-26 用户确认修正）：

```text
选中字体 → 系统默认字体 → 替代字形
```

- **系统默认字体**指平台解析出的默认中文字体文件（face），不是“在全部系统字体里任意找一个能覆盖的字体”。
- 选中字体缺字时直接回退到系统默认字体；若当前选中的就是系统默认字体，则缺字直接显示替代字形，不再二次回退。
- **内置字体与导入字体不参与自动回退**，只作为用户可主动选择的字体；内置字体仍可被选中，选中后缺字同样回退系统默认字体。
- 缺字回退字形同样参与分页与选区几何；若平台未能解析出系统默认字体，记录诊断并显示替代字形。
- 字体集合在单次章节排版期间不可变；导入/删除字体后递增字体版本号。
- **实际字体指纹**：`family + face index + 字体文件 SHA-256 + 字重/样式`，记录章节实际解析到的字体，不只是设置里的名称。
- **回退链指纹**：有序回退链各字体的实际身份与顺序；链顺序或文件哈希变化即视为变化。
- 缓存键：
  - 排版缓存：排版引擎版本 + 文本摘要 + 视口/边距 + 字号/字距/行高/段距/缩进/标题间距 + 实际字体与回退链指纹 + 繁简模式/转换开关/OpenCC 版本；
  - 页图缓存：排版结果指纹 + 主题 + DPR + 画布尺寸 + 渲染器版本。
- **繁简转换缓存**：原文摘要 + `script_mode` + `script_convert` + OpenCC 版本；转换结果不写回原文/书源缓存。关闭转换或模式变化时使用对应缓存或原文。
- **进度锚点**：阅读进度/书签仍以原文偏移为准；转换层提供原文偏移 ↔ 排版文本偏移映射（无法逐字映射时至少保证段落级映射与最近字符回退），切换繁简/字体后仍定位到原字符附近。
- **失效时机**：切换字体、导入/删除当前或回退字体、系统字体更新、内置字体升级、排版参数/主题/DPR/繁简设置变化；只导入未参与当前字体链的字体不全局清缓存；旧键由 LRU 淘汰。
- 缓存失效只触发重排/重绘，不丢阅读进度。

### 5.4 字体清单、地址与下载规则（2026-12-26 确认）

| 逻辑 ID | UI 展示名 | 内部族名 | 版本 / 字重 | 文件名 | 大小 | SHA-256 |
|---|---|---|---|---|---|---|
| `builtin:source-han-serif-cn` | 思源宋体 | `Source Han Serif CN` / `思源宋体 CN` | 2.003R / Regular 400 | `SourceHanSerifCN-Regular.otf` | 11.1 MiB（11,626,108 B） | `3754ea669c530e2473354f8f6d9f79680a44d7e26ec7d00eeabee4a7e0753c5d` |
| `builtin:lxgw-wenkai-gb` | 霞鹜文楷 | `LXGW WenKai GB` / `霞鹜文楷 GB` | 1.530 / Regular 400 | `LXGWWenKaiGB-Regular.ttf` | 25.0 MiB（26,170,696 B） | `5561d48097d92e5ab99fe7b1459d381bbcdff533bfc479207b089c6860c3990e` |
| `builtin:lxgw-wenkai-gb-screen` | 霞鹜文楷屏幕版 | `LXGW WenKai GB Screen` / `霞鹜文楷 GB 屏幕阅读版` | 1.530 / 基于 Medium 调整 | `LXGWWenKaiGBScreen.ttf` | 25.2 MiB（26,456,786 B） | `0df4009ac9dce6eb3b8cb4c4e90de67bb9745e8992a255c03a58dd5fe3f1e503` |

- 思源宋体：发布页 `https://github.com/adobe-fonts/source-han-serif/releases/tag/2.003R`；直链 `https://raw.githubusercontent.com/adobe-fonts/source-han-serif/release/SubsetOTF/CN/SourceHanSerifCN-Regular.otf`；许可见 `https://raw.githubusercontent.com/adobe-fonts/source-han-serif/release/LICENSE.txt`。SC 地区子集 31,058 字形，覆盖 GB 18030-2022 实现级别 2，含常用繁体码位。
- 霞鹜文楷 GB：发布页 `https://github.com/lxgw/LxgwWenkaiGB/releases/tag/v1.530`；直链 `https://github.com/lxgw/LxgwWenkaiGB/releases/download/v1.530/LXGWWenKaiGB-Regular.ttf`；许可证 `https://raw.githubusercontent.com/lxgw/LxgwWenkaiGB/main/OFL.txt`。GB 18030-2022 实现级别 2，47,278 字形，含常用繁体码位。
- 霞鹜文楷屏幕版 GB：发布页 `https://github.com/lxgw/LxgwWenKai-Screen/releases/tag/v1.530`；直链 `https://github.com/lxgw/LxgwWenKai-Screen/releases/download/v1.530/LXGWWenKaiGBScreen.ttf`；许可证 `https://raw.githubusercontent.com/lxgw/LxgwWenKai-Screen/main/OFL.txt`。GB 18030-2022 实现级别 2，48,280 字形；屏幕阅读优化版，不是“增强版/简体版”。
- 三款均为 **SIL OFL 1.1**；可随应用分发/按需下载，分发时须附 OFL 全文与版权声明，禁止单独售卖字体文件。应用内“查看许可证”必须可读。
- **下载规则**：安装包不内置字体；系统默认始终离线可用；仅在用户点击“下载”时联网；下载到 `应用数据目录/fonts/builtin/<id>/<version>/<文件名>`（临时 `.part`，校验大小与 SHA-256 后原子重命名）；失败/中断/校验不通过不落为已安装，显示“重试”；允许配置镜像源但校验口径不变；不后台自动下载。
- **安装状态**：`not_downloaded / downloading / ready / active / failed`；当前使用中字体不可删除；删除其他字体不影响阅读；删除当前字体前先切回系统默认并保留进度。

### 5.5 字体选择 UI（口径）

- 入口：阅读设置抽屉内新增「字体」行，显示当前字体与右箭头；点击打开字体选择弹层，不新增 Route；`ReaderFontSettings.slint` 作为独立组件，避免继续膨胀 `ReaderPage.slint`。
- 顺序：系统默认 → 思源宋体 → 霞鹜文楷 → 霞鹜文楷屏幕版；系统默认固定第一且默认选中。
- 字体行：左侧选中态；中间用本字体显示预览 `山河入卷，岁月成章。`，下一行小字显示 `山河入卷，歲月成章。`；再显示名称、风格与大小、状态；未下载不伪造字体预览，显示系统字体占位并提示 `下载后可预览`。
- 状态与按钮：`使用中` / `使用` / `下载` / `下载中 42%`（进度条）/ `重试`；详情内可删除已下载的非当前字体。
- 字体详情：UI 名、完整名、版本、字重 `Regular`、大小、覆盖说明 `GB 18030-2022 实现级别 2 · 含常用繁体`、授权 `SIL OFL 1.1`、`查看许可证`、`查看来源`；URL/SHA 放详情或诊断，不在列表直接展示。
- 文案边界：字体只影响显示，不转换文字；屏幕版副标题写“屏幕阅读优化”；不展示字重选择；缺字只回退系统默认，不自动换到其他内置字体。
- 视觉：颜色与字号只用 `theme.slint` token；弹层沿用现有底部弹层响应式规则（`>760px` 底部居中宽 ≤720px，`≤760px` 贴底全宽，最大高度按可视高度减边距，内容滚动）；不写死 `#hex` / `font-size: Npx`。

### 5.6 繁简设置（2026-12-26 确认）

- 字段：`script_mode`: `simplified`（默认）/ `traditional`；`script_convert`: bool，**默认 `false`**。走既有 `reader.settings` JSON，不建表、不改 schema v11。
- 语义：关闭保持原文；简体模式开启自动繁体→简体（OpenCC `t2s`）；繁体模式开启自动简体→繁体（`s2t`）；不使用 `tw2sp` / `hk2sp` 等带地区词汇替换的模式；不写回原文/书源缓存。
- 转换层位置：章节原始正文 → 繁简转换（按需）→ 排版文本 → 布局/分页/渲染；`xy-text` 只排转换后的文本，不知道 OpenCC；转换与偏移映射由共享文本/Feature 层提供。
- 缓存与进度：转换缓存键为原文摘要 + `script_mode` + `script_convert` + OpenCC 版本；分页/页图缓存键同步加入；阅读进度按原文偏移记录，转换层提供原文↔显示文本偏移映射（至少段落级 + 最近字符回退）；切换繁简后不丢进度。
- 失败与回退：转换失败回退原文并记录诊断；字体缺字回退系统默认，不改变繁简模式。
- “恢复默认”：字体回 `system-default`，`script_mode` 回 `simplified`，`script_convert` 回 `false`；延续其他排版设置的现有重置语义。
- 现有 UI：`ReaderScriptSettings.slint` 已先行（简体/繁体分段按钮 + 转换开关，默认简体、关闭）；当前只有页面本地状态，尚未持久化/转换正文，待 Phase 1/4/6 接线。

## 6. 接口与数据流

目标链路：

```text
ChapterDoc(标题 + 正文 blocks) + LayoutSpec + 字体注册表
  → xy-text（Parley 整形/断行/缩进/对齐/字体回退 + 中文薄规则 + 分页）
  → PageIndex + PageScene
  → xy-render 渲染当前页位图（PageCache）
  → apps/reader-slice 显示 Image + 选区覆盖层
  → 交互回传字符偏移/翻页命令（不重新排版）
```

接口落点（按当前实际代码修订）：

- `crates/xy-text`：`LayoutOptions` **已有** `letter_spacing_em`；新增 `heading_gap_em`（默认 1.5，非负有限）与标题块/字体注册入口；默认字体值改为逻辑标识解析；只排传入的文本（繁简转换在进入排版前完成）；新代码按模块拆分。
- `crates/xy-reader-model/src/reader/reader_settings.rs`：新增 `letter_spacing_em`（`serde(default)`，默认 0，范围 0–0.5em）、`script_mode`（`simplified`/`traditional`，默认简体）、`script_convert`（默认 `false`）；`font_family` 逻辑 ID 与旧值兼容；`sanitized()` 不再把未知导入 ID 清成默认（合法性交注册表/平台解析）；旧 JSON 缺字段/未知值兼容测试。
- `crates/xy-reader-model/src/reader/layout.rs`：`LayoutSpec` 补 `letter_spacing_em`；不改 `PageSpan` 语义。
- `crates/xy-reader-store/src/compat/text_layout.rs`（M5-3 自 platform 暂迁，当前实际落点；M5-4 迁往 `xy-reader-text`）：`effective_options` 补字距并完整传参；`TextChapterLayout` 接字体注册表；`layout_chapter` 除 `ChapterLayout{pages}` 外保留可取的 `PageScene`/渲染帧接口；继续只返回页与字符偏移给上层进度。
- 字体注册表与下载管理（平台层/启动装配）：解析三款目录与下载 URL/SHA-256/许可；系统默认解析；下载、临时文件、原子安装、失败重试、删除与状态持久化（`fonts.json`）；内置/导入字体加载；回退链解析；字体指纹；`xy-text` 不读文件路径、不直接联网。
- 繁简转换层（共享文本/Feature 层）：OpenCC `t2s`/`s2t`；按章节/模式/OpenCC 版本缓存；提供原文 ↔ 显示文本偏移映射；转换失败回退原文并给诊断；不写回书源缓存。
- Core/Platform 端口：保留 `ChapterLayoutPort` 进度接口；新增窄的当前页场景/渲染帧查询（DTO/查询方法，不把 `PageScene` 塞进 `ReaderUiState`）；新增字体目录/下载状态/下载/取消/激活/删除命令与事件，不把 URL/SHA 直接暴露给 Slint 页面。
- `apps/reader-slice/src/bindings/reader.rs` 与 `reader_text.rs`：删除估算重排；改为消费页图与选区几何；`ReaderCharCell` 若保留只做几何载体，不计算字宽；新增字体目录/状态/下载与繁简设置投影。
- `apps/reader-slice/ui/pages/ReaderPage.slint`、`components/ReaderText.slint`、`components/ReaderScriptSettings.slint`、新增 `components/ReaderFontSettings.slint`：页图 `Image` + 选区覆盖层 + 字体弹层 + 繁简设置；颜色/字号只用 `theme.slint` token；不新增 Route；`app.slint` ≤760。
- `crates/xy-render`：复用 `PageRenderer`/`PageCache`/`RenderTheme`；缓存键按 §5.3 生成（含字体指纹与繁简模式/OpenCC 版本）；不改变主/参考光栅后端（`vello_cpu` 主、`tiny-skia+swash` 对照）。

## 7. 分阶段实施（Phase 0–8）

> 每阶段单独提交；前一阶段退出条件未满足不进入下一阶段；不修改未确认的 UI WIP。

### Phase 0：基线冻结与对比工具

- 核对 `git status`/HEAD；记录工作区 WIP 范围，明确本计划只在其上做必要接线。
- 跑并记录：`cargo test --workspace`、`crates/xy-reader-*/` 测试、`cd apps/reader-slice && cargo test`、`python3 tools/ui_gate.py`、`python3 tools/engine_gate.py`、构建与现有截图；索引记录 E5 基线根 419 / 切片 18 仅作对照，以现场为准。
- 记录 `xy-text` G01–G25、锚点 5 条、`LayoutSpec`/分页测试结果；固定样例（纯中文、中英混排、标点、长段、标题、图片/分隔线、空章节、缺字）的页数/首尾偏移/行数/hash/耗时。
- 增加旧/新模式对比脚手架（默认旧模式）。
- **退出**：基线记录与对比脚本齐全；默认行为无变化。

> **执行记录（2026-12-26，Phase 0 完成）**：基线在干净 worktree `/tmp/xy-plan015-clean`（detached `ea8ac8b`）完成并落盘 `docs/test/evidence/typography-plan015/p015_phase0_*`：根 436（102 目标）、类型排版三 crate 55（xy-text golden 25 + anchors 5、xy-local 15、xy-render 10）、切片 18 + build 0 warning、`engine_gate` v1.3 21/0/0、`ui_gate` 686/0/0、fixture 200 OK、fmt 通过；新增旧/新模式对比脚手架 `crates/xy-text/examples/typography_probe.rs`（默认 `--mode old`，`--mode new` 暂明确拒绝）与 `tools/typography_compare.py`，8 个固定样例探针 JSON + 自对比全一致（`changed=0 severe=0`）；默认排版行为与测试零变化。主工作区快照（2026-12-26 05:07 +08）：`git status --short` 44 条（31 M + 13 ??；未跟踪 16 文件 = 本计划 7 + 并行 UI 9），WIP `app.slint=667` 行；主工作区 UI/壳层/索引 WIP 仅记录、未触碰；Phase 0 提交只含本计划 4 类路径（探针、对比脚本、证据目录、本计划文档）。

### Phase 1：设置字段、字体 ID 与参数接线

- `xy-text`：新增 `heading_gap_em` 及校验；确认已有 `letter_spacing_em` 默认/校验与传递；`LayoutOptions` 字段完整性测试。
- `xy-reader-model`：`ReaderSettings.letter_spacing_em`、`script_mode`（默认 `simplified`）、`script_convert`（默认 `false`）与 `LayoutSpec.letter_spacing_em`；字体逻辑 ID 与旧值兼容；`sanitized()` 不覆盖导入字体 ID；旧 JSON 缺字段/未知 ID 兼容测试。
- `xy-reader-feature` / `apps/reader-slice` bindings：字距设置步进/重置入口（先数据层，未接 UI 可保留默认 0）；字体 ID 透传；繁简字段透传；节首标题输入口径（合成/去重）与锚点方案确定（§3.2 冲突 3）。
- `xy-reader-platform`：`effective_options` 传全字段，确认 `font_family` 解析由注册表承担，不让未知值静默回退。
- **退出**：设置 → `LayoutSpec` → `LayoutOptions` 全字段可追踪；旧配置/旧进度/旧字体值可加载；现有测试不增失败。

> **执行记录（2026-12-26，Phase 1 完成）**：干净 worktree `/tmp/xy-plan015-p1`（HEAD `84c54a2` + Phase 1 补丁）验收通过——`cargo fmt --all -- --check` rc=0；根 **442 passed / 102 目标**（较 Phase 0 基线 436 新增 6 项）、`xy-reader-store --features compat-ports` **27 passed / 2 目标**、排版三 crate **55 passed / 12 目标**、切片 **18 passed** + build **0 warning**、`engine_gate` **v1.3（21, 0/0；model max 335）**、`ui_gate` **686 / 0/0**、fixture **200 OK**、旧模式探针对照 Phase 0 `changed=0 severe=0 extra=0`。实现：`xy-text` 新增 `heading_gap_em`（默认 1.5em，校验 1.0–2.0em）与 `with_heading_gap`、`letter_spacing_em` 收紧为 0–0.5em；`ReaderSettings` 新增 `letter_spacing_em`/`script_mode`/`script_convert`，字体改逻辑 ID 并兼容旧 `default`/`serif`、保留 `imported:*`；`LayoutSpec` 新增 `letter_spacing_em`/`heading_gap_em` 且旧 JSON 缺字段可反序列化；`xy-reader-app` 新增字距/繁简数据层入口并验证重启持久化；store `compat::text_layout::effective_options` 全字段透传，未接入/未知字体显式 `LayoutFailed` 不静默回退（但 `ReaderSettings::sanitized()` 对未知裸值仍按兼容口径回退 `system-default`）。标题输入/去重与非锚点口径按 §4.2 确定，具体标题块实现留 Phase 4；并行 `apps/reader-slice` UI WIP 未触碰，数据层默认字距 0、繁简关闭，UI 接线留 Phase 6。证据 `docs/test/evidence/typography-plan015/p015_phase1_checks_20261226.txt`。

### Phase 2：Parley 与字体能力验证（Spike）

不改主流程，写最小验证/测试并输出结论表（可直接用 / 需薄修正 / 不可用）：

1. Parley `break_all_lines(Some(width))` 对中文、中英混排、数字、标点的断行与避头尾表现；
2. 每段独立 `Layout` + `set_text_indent` 首行缩进、段距叠放、`heading_gap_em` 行盒测量；
3. 系统默认字体解析（平台默认中文字体 face）、内置字体注册、导入字体解析、缺字回退到系统默认字体与缺失字形；
4. 中文字距 `LetterSpacing` 对 cluster advance/分页的影响；
5. Parley 命中测试/选区几何按字符偏移返回矩形；
6. `vello_cpu` 页图路线与 DPR/主题缓存的可用性；
7. OpenCC `t2s`/`s2t` 对简体↔繁体转换的覆盖/性能，以及原文偏移 ↔ 转换文本偏移映射（至少段落级 + 最近字符回退）的可行性；不写回原文。
- 结论写入 `docs/plan/spike-reports/`（或本计划附录）；D1=A 与 D2=Parley 断行+后处理薄规则已确认，本阶段验证并锁定薄规则覆盖细则；不确定项不得带病进入 Phase 3。
- **退出**：每项有结论与最小证据；锁定后续实现路线。

> **执行记录（2026-12-26，Phase 2 完成）**：新增独立 Spike crate `spikes/p015-typography`（workspace 新成员，加入 `ferrous-opencc 0.4.0` 仅作 Spike 依赖；生产 crate 依赖/代码/主流程零改动，并行 UI WIP 未触碰），2 个单测通过；release 运行结果落 `docs/test/evidence/typography-plan015/p015_phase2_spike_20261226.json` / `.txt`，报告见 `docs/plan/spike-reports/S6-P015-Parley与字体能力.md`。7 项结论：**1 断行=需薄修正**（`LineBreak::Strict` 4 组样例 + 100–420px/30 档宽度扫描 120 布局/856 行：行首闭标点/后引号等 0、行尾前括号/前引号 0、英文数字词内不拆 0；唯一违规是 `——` 被拆导致 `—` 成行首 12 行；`OverflowWrap::BreakWord` 可消除超长编号/数字窄宽溢出；行尾空格仅 4.48px 空白悬挂；`complex-scripts` 开启后 ICU4X 告警消失且结果一致）；**2 段独立 Layout/缩进/段距/标题间距=可直接用**（2em 首行缩进 40px、次行 0；段距 16px、`heading_gap_em=1.5` 实测 30px 不叠段距；单行 Center 精确、换行 Left offset 0；D6 因 Parley 按行对齐需 Phase 4 先按 Start 断行再对单行居中/多行左对齐）；**3 字体=需薄修生产接线**（生产 `xy-text` 现 `std` 无 `system`→系统字体 0；启用 `system` 后 1904 家族、`Hani/zh-CN` 解析 `Noto Sans CJK SC` face 2；逻辑 ID 注册/导入 ID 注册/非法字节不 panic 已验证，三款真实字体不在本地仅以仓库测试字体 stand-in 验证机制；受限集合 `[主字体, system-default]` + `system_fonts:false` 实测 `星阅Ωཀ`：Ω 回退系统默认、缺字 ཀ 落主字体 glyph id 0 可诊断）；**4 字距=可直接用**（20px 字号 0/0.1/0.25/0.5em：簇 advance 20/22/25/30，增量=spacing；首行字符 13/11/10/8，0.5em 行数 3→4、高 108→144；行末簇也计字距，行宽 `chars×(font_size+spacing)`）；**5 选区/命中=可直接用**（字符 [4,37) 跨 2 行返回 2 矩形，命中回环 2/2；需字符偏移→UTF-8 字节偏移与页原点平移）；**6 vello_cpu=可直接用、缓存键/多字体桥接需 Phase 5 薄修**（release 360×640 预热 0.156–0.203ms、首帧 0.518ms、深色 0.156ms、720×1280/88px 2×DPR 3.645ms；主题键/帧均区分；`PageCacheKey` 当前仅 scene+theme+page，无 DPR/字体/回退链/繁简键，`PageRenderer` 单 `FontData`、`PageScene::Line` 无字体 ID；`get_or_render` 首帧插入后返回 `Cached` 变体，命中统计看渲染闭包）；**7 OpenCC=可直接用**（`ferrous-opencc 0.4.0` Apache-2.0 纯 Rust；5 段样例 s2t/t2s 往返一致；20 万字 release s2t 19.5ms/24.6MB/s、t2s 13.9ms/34.6MB/s，3000 字约 0.29/0.21ms；ST/TS 词典 49192+3980、277+4113 条全部等长映射→段落内偏移恒等，段落级+比例最近字符回退 `OffsetMap` 已单测并预留非等长配置；不写回原文）。**锁定 Phase 3 路线**：`parley` 启用 `std/system/complex-scripts`；平台层解析系统默认中文字体 face；排版集合固定“当前字体+`system-default`”并只以 `[selected, system-default]` 回退，不把其它系统/内置/导入字体加入回退链；缺字 glyph id 0 诊断；`OverflowWrap::BreakWord` 兜底；Phase 4 薄规则只补 `——`/`……` 成对不拆与标点挤压/对齐，不接管整行断行；Phase 5 扩缓存键（DPR+字体/回退链/繁简/OpenCC）并为 `PageScene::Line`/`PageRenderer` 接多字体；三款真实下载字体/SHA/许可与真机字体仍留 Phase 3/6。`engine_gate` members 22 / 0 errors / 0 warnings；既有 engine crate 无改动。

### Phase 3：Parley 主链路与字体注册表

- 建立统一字体集合：系统默认解析 + 内置字体注册 + 导入字体加载 + 回退链；字体注册表放平台层，`xy-text` 提供纯注册 API；**内置字体为三款可下载项，不在安装包内**，由平台层负责下载/校验/安装/删除与状态持久化。Phase 2 锁定：`parley` 启用 `std/system/complex-scripts`；排版集合仅注册“当前字体 + `system-default`”（`system_fonts:false`），`FontFamily` 只用 `[selected, system-default]`；系统默认字体 face 由平台层解析；缺字以 glyph id 0 诊断；正文 `OverflowWrap::BreakWord` 兜底超宽 token。
- 实现字体下载管理：`fonts.json` 状态、应用数据目录缓存、`.part` + 原子重命名、大小/SHA-256 校验、许可证保存、失败重试、当前字体不可删除、删除后回退；不后台自动下载。
- `xy-text` 按职责拆新模块（字体/断行/分页/场景），不继续扩大 1527 行的 `lib.rs`；旧函数逐块迁移，`lib.rs` 只重导出兼容入口。
- 正文改为每段独立 Parley `Layout`：传全样式、`set_text_indent` 首行缩进、`break_all_lines(Some(width))`；消费 Parley 行结果生成行框/glyph 坐标。
- 默认“系统默认”字体；内置/导入字体逻辑 ID 解析；缺字统一回退系统默认字体（不再查任意系统字体，也不回退内置/导入字体）。
- 接入繁简转换层（OpenCC `t2s`/`s2t`）：排版前按设置生成显示文本；缓存转换结果与偏移映射；不写回原文。
- 对比模式并行跑旧实现，差异分类：词/数字被拆、避头尾违规、行数变化、缺字回退、标点宽度变化；逐条确认改进或回归。
- 计算并接入实际字体（族 + face index + SHA-256 + 字重/样式）+ 回退链指纹到缓存键（先布局缓存），并加入繁简模式/转换开关/OpenCC 版本。
- **退出**：对比样例无丢字、无英文拆词、无缺字空白；差异报告完整；切换默认前更新预期/审批；否则保持旧模式。

> **执行记录（2026-12-26，Phase 3 完成）**：**Parley 主链路与字体注册表落地，默认仍为旧引擎（切换需审批）**。① `xy-text`：`parley` 启用 `std/system/complex-scripts`；新增 `fonts.rs`（逻辑字体来源/`FontFace`/`FontFingerprint`/`FontStack` 受限字体栈、`inspect_font` 非法字节不 panic、`build_engine_fonts` 仅注册“当前字体 + 系统默认”）、`parley_line.rs`（每段独立 Layout、`LineBreak::Strict`、`OverflowWrap::BreakWord`、字号/行高/字重/首行缩进/对齐、逐 run 实际字体与 glyph id 0 缺字诊断）、`parley_layout.rs`（400 行；分页/场景/`resolved_fonts`/`fallback_chain`/`missing_glyphs`；标题间距与 `trailing_gap` 暂占位留 Phase 4）、`layout_cache.rs`（文本摘要 + 全部排版参数 + 字体栈/回退链指纹 + 繁简开关/OpenCC 版本 + `PARLEY_PIPELINE_VERSION`）、`parley_contract.rs`（版本/`ScriptIdentity`/一次性入口，从 `parley_layout` 拆出控制单文件 ≤400）；旧 `LayoutEngine` 行为不变，`LayoutResult` 新增 3 个 `#[serde(default)]` 字段；`tests/parley_pipeline.rs` 7 项、`typography_probe --mode new`。② 平台层 `xy-reader-platform/src/fonts/{spec,system,manager,state,import,download}.rs`：系统默认中文字体解析（`Hani/zh-CN` fallback + 样例覆盖，失败诊断而非 panic）；三款官方内置字体清单（精确大小/SHA-256/URL/OFL）；`fonts.json` 状态（schema 1）、`fonts/builtin/<id>/<version>/<font>+OFL.txt`、`fonts/imported/<sha256>/font.{ttf,otf}`；导入 `.ttf/.otf` ≤50MiB、最多 10 个且 ≤200MiB、SHA 去重、`inspect_font` 校验、删除当前字体拒绝/`remove_font` 先回退系统默认；下载走注入的 `FontDownloadTransport` 端口（不后台自动下载），主 URL+镜像重试、精确大小+SHA-256 校验、`.part`+原子改名、许可证保存、失败清理且可重试；`lib.rs` 挂载导出。③ store compat：新增 `compat/parley_adapter.rs`（`FontStackProvider` 端口 + `FixedFontStackProvider` + `ParleyChapterAdapter`；按字体指纹复用 Parley 引擎、计算布局缓存键、页偏移回映原文；旧构造函数不变），`TextChapterLayout` 新增 `with_font_provider/with_font_stack/is_parley`，旧测试拆到 `text_layout_tests.rs` 并新增 2 项 Parley 用例；store 不依赖 platform。④ 繁简层：`xy-reader-model::LayoutSpec` 新增 `script_mode`/`script_convert`（serde 默认 simplified/false；`ReaderSettings::layout_spec` 透传）；`xy-reader-app/src/shared/script.rs` 用 `ferrous-opencc 0.4.0` 实现 `t2s`/`s2t`、逐行保留换行、`OffsetMap`（恒等快路径 + 非等长比例最近字符回退）、有界 FIFO 缓存（32 条/40 万显示字符）与转换失败回退原文；`LoadChapter` 排版前转换，`LoadChapterResult` 新增 `display_text` 与 `offset_map`，`content.text` 保持原文，分页偏移回映原文。⑤ 验证：`xy-text` 37 passed（lib 25 + anchors 5 + parley_pipeline 7）；`xy-reader-model` 26；`xy-reader-platform` 12（lib 6 + fonts 6）；`xy-reader-store --features compat-ports` 29（compat 9）；`xy-reader-app` 全部集成测试通过（含 `script_conversion` 7、`parley_font_registry` 2）；`cargo fmt --all -- --check` 通过；`engine_gate` v1.3 members 22 / 0 errors / 0 warnings。⑥ 新旧探针（debug）`samples=8 changed=2 severe=0 extra=0`：6 项完全一致；`mixed_latin_numbers` 1 页 8 行不变仅断行/对齐指纹变化；`punctuation` 1 页 14 行→2 页 15 行（Phase 3 尚无标点挤压，留 Phase 4）。证据 `docs/test/evidence/typography-plan015/p015_phase3_{probe_old,probe_new,compare}_20261226.json`、`p015_phase3_diff_report_20261226.md`、`p015_phase3_checks_20261226.txt`。⑦ 边界与后续：生产装配默认仍 `TextChapterLayout::new/with_options` 旧引擎，新增 Parley 模式为显式注入；三款真实字体下载与真机留 Phase 6，release 性能基准（debug 新链路慢于旧，不作正式门禁）留 Phase 6；标点挤压/`——`/`……` 成对不拆/章首标题块与真实 `heading_gap_em` 留 Phase 4；并行 UI WIP 未触碰，schema v11 未改。

### Phase 4：中文薄规则、章首标题块与分页

- 在 Parley 行结果上做避头尾、标点挤压、对齐宽度修正；保留开关与用例。Phase 2 已证 `LineBreak::Strict` 覆盖行首闭标点/行尾开标号，薄规则最小集为：破折号 `——` 与省略号 `……` 成对不拆（不得在中间断行），以及既有标点挤压/对齐；不要恢复自研整行断行。标题先按 `Alignment::Start` 断行，单行时再居中、换行时整块左对齐。
- 落地段距块叠放（页首抑制）与标题块（`1.5×`/700、不缩进、不跨页拆、与至少 2～3 行正文同页；**单行章首标题居中，标题换行时整块左对齐**）；`heading_gap_em` 默认 1.5em（行盒底边到行盒顶边，不叠加首段段距）。
- 合成标题不占正文锚点编号；验证旧进度/书签恢复（§3.2 冲突 3）。
- 保持 P1–P8 分页：标题不落页尾、段末孤行、图片/分隔线整块挪页、空页兜底。
- 补用例：行首/行尾禁则、成对挤压、两端对齐、首行缩进、段距、标题单行居中/长标题换行左对齐/标题+首段同页、首段跨页、段距页首抑制、换字号/行距恢复位置、空章节。
- 繁简用例：关闭保持原文；简体开启 `t2s`、繁体开启 `s2t`；繁简切换/开关后阅读进度与书签仍指向原文同一处（偏移映射），缓存键区分模式/开关/OpenCC 版本；转换失败回退原文。
- **退出**：G01–G25、锚点 5 条、平台分页差异测试与标题/锚点/繁简转换新增测试全过；新旧差异均有解释与预期更新。

> **执行记录（2026-12-26，Phase 4 完成）**：**中文薄规则、章首标题块与 P1–P8 分页落地，默认仍为旧引擎**。① `xy-text`：`parley_line.rs` 保留 `LineBreak::Strict` + `OverflowWrap::BreakWord`，`kinsoku=true` 时以 `LineBreakOverrideFn` 禁止在 `—`/`…` 前断行并保持 `——`/`……` 成对内部不拆（`kinsoku=false` 用 `Normal` 且不挂 override）；标点挤压改用公开 `StyleProperty::LetterSpacing` 对 `STOP_PUNCT`/`CLOSE_PUNCT` 组合后字符减 `0.5em`（不接管整行断行）。发现 Parley `Alignment::Justify` 仅按空白统计 opportunities，纯中文行无效果，故正文先按 `Start` 断行后按 §5.4 对非末行逐簇分配 `free` 并平移 glyph、末簇补 advance，末行/Explicit 不拉伸，右侧贴齐内容右缘；标题角色分离 `Body/Heading/ChapterTitle`：正文/标题不缩进，`Heading` 左对齐不两端对齐，`ChapterTitle` 单行 `Center`、多行整块左对齐。新增 `parley_pages.rs`（`PageBuilder` 段距/页首段距抑制/`pending_gap` 标题后间距不叠段距/标题块不跨页且与下一段首行保持同页/页首放不下时独占页兜底/widow control/图片与分隔线整块挪页/P4 逐行/空页守卫）、`parley_scene.rs`、`parley_title.rs`（目录标题优先、空标题兜底“未命名章节”、正文首行与标题去重、标题字号与下一块最小高度）；`parley_layout.rs` 提供 `try_layout_with_title`，`PARLEY_PIPELINE_VERSION` 更新为 `parley-0.14/strict/breakword/phase4-v1`。② 锚点隔离：`TextLine` 新增 `#[serde(default)] synthetic`，合成标题行不进入页 first/last、定位/选区/复制与 `page_text`（`block_idx=0` 仅作占位）；`PageSpan` `[0,0)` 由 `page_for_offset(0)` 顺延命中原文字符。标题块行 `font_size` 改为实际标题字号。③ store `compat/parley_adapter.rs` 透传目录标题并改为标题感知缓存键（`chapter_title + \0 + doc_plain_text`）；旧模式 `TextChapterLayout` 行为不变。④ `xy-reader-app/shared/script.rs` 抽出 `convert_text_with` 供失败回退单测（模拟第二行转换失败：回退原文、`fallback_to_source=true`、恒等映射、conversion 保留）；新增真实 FontManager→Parley 链路下繁简开关与字号/行距变化进度恢复测试。⑤ 测试：`xy-text` 53（lib 25、anchors 5、golden 25、parley_pipeline 7、phase4_thin 4、phase4_block 9、phase4_paging 3）；`xy-reader-model` 26；`xy-reader-platform` 12；`xy-reader-store --features compat-ports` 30；`xy-reader-app` 全部通过（含 `parley_font_registry` 3）；workspace（排除 `xy-local`）105 目标 472 passed / 0 failed；`xy-local` 15 passed；`engine_gate` members 22 / 0 errors / 0 warnings；`rustfmt --check` 触碰文件与 `cargo fmt --all -- --check` 通过。⑥ 新旧探针（debug）`samples=8 changed=1 severe=0 extra=0`：7 项完全一致（`punctuation` 恢复 1 页 14 行，Phase 3 差异已消除）；仅 `mixed_latin_numbers` 页/行数 1/8 不变、无拆词丢字，仅行内对齐字形坐标指纹变化（断行/对齐变化，预期）。证据 `docs/test/evidence/typography-plan015/p015_phase4_{probe_old,probe_new,compare}_20261226.json`、`p015_phase4_diff_report_20261226.md`、`p015_phase4_checks_20261226.txt`。⑦ 边界与后续：新链路默认仍不切换（Phase 5 接渲染桥并删前端重复排版）；`XY-SPEC-002 v0.3` 正文与总索引统一按 §9 在 Phase 8 定稿（当前总索引为并行 WIP，未触碰）；并行 UI WIP 未触碰，schema v11 未改。

### Phase 5：渲染桥接通，删除前端重复排版

- 首选（D1=A）：`PageScene` → `xy-render::PageRenderer`/`PageCache`（主题、DPR、实际字体与回退链指纹、繁简模式/OpenCC 版本进键）→ Slint `Image`；选区覆盖层使用 Parley 真实几何（选中不重排，符合 `XY-DESIGN-006`）。Phase 2 锁定：`PageScene::Line`（或按 run）需携带字体/face 标识，`PageRenderer` 注册多份 `FontData` 按行选用；缓存键现仅 `scene_hash+theme_hash+page`，必须扩键；`get_or_render` 首帧也返回 `Cached` 变体，命中统计以渲染闭包是否调用为准。
- `apps/reader-slice`：删除 `ReaderTextLayout` 估算重排与无用字符绑定；保留复制/查词字符偏移传参；主题/字号/字体/字距/行距/段距/缩进/繁简模式与开关变化后缓存失效并重排当前页。
- 覆盖/滑动翻页由 UI 控制；**D5 已确认滚动模式要做，安排在 Phase 7 独立实现**，本阶段不启用但不再标注为长期“暂不可用”。
- D1 已锁定 A；若页图路线在清晰度/缩放/内存上遇到阻塞，回到 §10 重新确认后再调整，不在实施中静默切换为行级渲染。
- **退出**：字体/字号/字距/行距/段距/缩进/主题变化视觉与分页一致；选区/复制/查词/翻页/目录/恢复通过；`tools/ui_gate.py` 通过；无 `ReaderTextLayout` 残留。

> **执行记录（2026-12-26，Phase 5 完成）**：**渲染桥接通，前端重复排版已删除；系统默认字体可用时生产切片默认走 Parley→`xy-render`→Slint `Image`**。① `xy-text`：`PositionedGlyph` 新增 `font_slot`（0 主字体/1 系统默认回退/2 异常字体诊断，`serde(default)` 兼容旧数据）；`parley_line.rs` 按实际 run 字体输出槽位并修复“系统默认存在但 run 字体既非主也非 system 时未记 unexpected”的漏洞；`parley_pages.rs` 透传槽位。② `xy-render`：`PageRenderer` 支持主字体+唯一允许回退字体（`new_with_fallback`/`font_count`，槽位越界降级主字体）；新增 `render_scene_with_dpr` 与 `RenderError::InvalidDpr`（画布按 `scene.width*dpr` 取整、`Affine::scale(dpr)`，逻辑坐标绘制）；新增 `RenderContextKey { dpr_millis, font_hash, script_hash }` 与 `cache_key_with`，`PageCacheKey` 扩 `dpr_bits/font_hash/script_hash`，`scene_fingerprint` 纳入 `font_slot`；旧像素 golden 保持不变。③ `xy-reader-store`：`compat/text_layout.rs` 新增 `PageRenderSnapshot`（章节标题、`Arc<LayoutResult>`、主/回退字体字节、字体/繁简指纹）与 `last_render_snapshot()`，旧引擎与 Parley 分支都保存最后场景（Parley 新增 `layout_chapter_with_scene`）；`compat/mod.rs` 与 `lib.rs` 导出快照。④ `apps/reader-slice`：删除 `src/reader_text.rs`（`ReaderTextLayout` 零残留）；新增 `src/reader_page.rs`（从 `PageScene` 生成逐字命中矩形、跨行选区文本/矩形，跳过合成标题）+ `src/reader_render.rs`（取 `last_render_snapshot()` 当前页，按字体指纹重建 `PageRenderer::new_with_fallback`，`PageCacheKey + RenderContextKey` 缓存）；`src/composition/font_provider.rs` 把平台 `FontManager` 适配为 store `FontStackProvider`，`bootstrap.rs` 在系统默认字体可用时用 `TextChapterLayout::with_font_provider(..., OPENCC_VERSION)` 启用 Parley 生产链路，字体缺失或 `XY_LEGACY_LAYOUT=1` 时回退旧兼容引擎；`bindings/reader.rs` 输出 `slint::Image` 与页几何，选区/复制/查词改用真实页几何；`bindings/settings.rs` 跟随重建；`ReaderText.slint` 改为 `Image` + 选区 `Rectangle` + 手势层（`clip: true`），不再创建逐字 `Text`/估算字宽。⑤ 验证：`xy-text` 53、`xy-render` 12、`xy-reader-store --features compat-ports` 30、`apps/reader-slice` 18 passed（干净基线；主工作区并行 UI WIP 下 20 passed）；workspace（排除 `xy-local`）105 目标 474 passed、`xy-local` 15 passed；`engine_gate.py --json` members 22 / 0 errors / 0 warnings；`ui_gate.py` `app.slint=687` 0 errors / 0 warnings（干净基线；并行 WIP 工作区 669）；本阶段触碰 Rust 文件 `rustfmt --check` 通过；新文件 `reader_page` 229、`reader_render` 176、`font_provider` 39、`bootstrap` 395 行。⑥ 证据：`docs/test/evidence/typography-plan015/p015_phase5_checks_20261226.txt`、`p015_phase5_diff_report_20261226.md`。⑦ 边界与后续：无显示环境下未做桌面/真机人工视觉验收（主题/字体/字号/字距/行距/段距/缩进切换、选区拖动、复制、查词、翻页、目录、退出恢复）留待验收/Phase 8；并行 UI WIP 未混入提交；`XY-SPEC-002 v0.3` 与总索引/README 同步留 Phase 8；下一步 Phase 6（字体选择 UI/按需下载/性能收口），Phase 7 滚动模式，Phase 8 文档与旧路径清理。

### Phase 6：设置 UI、字体管理与性能收口

- 字体选择弹层（阅读设置内入口，不新增 Route）：系统默认 → 思源宋体 → 霞鹜文楷 → 霞鹜文楷屏幕版；预览、状态、下载进度/重试、详情与许可证；三款均为按需下载、不随包内置；沿用 §5.5 与 `theme.slint` token，新增 `ReaderFontSettings.slint` 控制体量。
- 繁简设置接线：把已先行完成的 `ReaderScriptSettings.slint` 本地状态接到设置模型/持久化与排版前转换；默认简体 + 转换关闭；恢复默认同时重置字体/繁简。
- 导入字体入口与流程：文件选择（桌面文件选择器 / Android SAF）、后台校验与复制、失败提示、`fonts.json` 管理、可设为正文与删除；**不做授权/合规提示弹窗**；支持 `.ttf/.otf`、单文件 ≤50 MB、总数 ≤10 或总计 ≤200 MB。
- 字距入口按 D4 落地（`letter_spacing_em`：0–0.5em，默认 0；具体 UI 形态可为连续滑杆或“无/微/中”三档，Phase 6 定）；颜色与字号只用 `theme.slint` token；必要时同步 `XY-DESIGN-006`。
- 下载/导入/校验在后台线程；失败不落盘、显示重试；删除当前字体先回退系统默认；导入与下载均不阻塞 UI 主线程。
- `heading_gap_em` 先内部默认 1.5em（不新增用户设置项，除非后续确认）。
- 性能：章节排版、当前页渲染、繁简转换、翻页、选区拖动对照 Phase 0 基线，劣化 ≤15%；缓存容量/内存峰值记录；`aarch64-linux-android` check；检查安装包体积变化（三款字体不入包，安装包应无字体增量）。
- **退出**：字体、繁简与排版设置功能齐全，下载/失败/删除路径可用，性能达标，Android check/门禁通过，无告警。

> **执行记录（2026-12-26，Phase 6 完成）**：**设置 UI 接线、三款字体按需下载/校验/导入/删除、繁简与字距/行距/段距/缩进接线与性能收口落地**。① 网络/平台：`xy-reader-net` 的 `NetResponse.raw_bytes` 保存原始字体字节，reqwest 改用 `rustls-tls-native-roots` 解决本机系统 CA 下真实下载 `UnknownIssuer`；`xy-reader-platform::FontManager` 新增 `install_builtin_bytes`/`record_failure`/`validate_builtin_bytes`/`write_builtin_files`（大小/SHA-256/空许可证校验、`.part` 原子写入、OFL、`fonts.json`、失败可重试且不落盘）；`xy-reader-model` 设置范围（行距 1.0–3.0、段距 0–3.0em 默认 0.5、缩进三档、字距 0–0.5em 默认 0，`LayoutSpec::default()` 保持旧默认）。② slice：`composition/font_provider.rs` 重写为字体管理端口，`bootstrap.rs` 返回 `(ReaderSliceHost, Arc<TextChapterLayout>, Arc<RegistryFontProvider>)`；新增 `composition/font_picker.rs`（Windows PowerShell/macOS osascript/Linux zenity/kdialog；Android SAF 返回明确未接入错误）；`bindings/fonts.rs` 后台下载（主 URL+镜像+OFL、≤64MiB）、后台导入（`.ttf/.otf` ≤50MiB）、同步删除（当前字体回退系统默认）、80ms 主线程事件轮询/进度/失败重试；`bindings/font_catalog.rs` 动态投影状态/进度/`can_delete`；`bindings/settings.rs` 接通字距/行距/段距/繁简/缩进回调并同步字体目录；`font_catalog.slint` 扩模型，字体设置/详情/繁简组件与 `page_ui/app/ReaderPage` 属性与真实回调接线（重置不再本地改字体/繁简/字距；整页设置子页重构仍留后续 UI 切片）。③ 性能：`typography_bench` 暴露 Parley 新链路 `NEW p50=153.996ms / OLD=1.619ms`（95.124× FAIL），根因为 `parley_line.rs::identify_run_font` 逐 run 对整份 11MB 字体字节比较并按内容重复 SHA-256；修复为 `build_engine_fonts` 记录注册 `Blob::id()` 并以 O(1) ID 判定主字体/系统默认槽位，异常字体按 Blob ID 缓存哈希，修复后 `NEW p50=1.169ms / OLD=1.490ms`（`RATIO=0.785≤1.150` PASS）；页图 `P50=4.87ms/P90=6.05ms≤30ms`；繁简 3080 字 `s2t/t2s p50≈0.28ms`、缓存命中 `0.140µs`；slice 真实桥 4 页 1080×2400 缓存命中翻页 `p50=1.06ms/p90=1.24ms`、选区拖动 `p50=18.7µs/p90=33.4µs`；缓存上限：页图 40MiB、繁简 32 条/40 万字符、无全局布局缓存表；峰值 RSS typography 57.0MiB / script 4.6MiB / slice 基准 142.7MiB。④ 验证：`xy-text` 全通过；根 workspace 排除 `xy-local` 105 目标 **477 passed**（较 Phase 5 +3）；`xy-reader-store --features compat-ports` 30 passed；slice 22 passed / 2 ignored（ignored 为真实联网字体测试（另行运行 1 passed，3.69s）与 Phase 6 翻页/选区基准（另行运行 PASS））；`xy-local` 15 passed；三款字体真实联网安装/重开证据 `p015_phase6_font_live_20261226.txt`；`ui_gate` `app.slint=715` 0/0；`engine_gate` v1.3 members 22 0/0；10 个核心 crate `aarch64-linux-android` check rc=0（复用本机 NDK r30 + sysroot/libclang）；schema v11 未变；slice release 二进制 `63,980,840 B`（三款字体约 64.1MB 未入包）；触碰 Rust 文件 rustfmt 通过。⑤ 证据：`docs/test/evidence/typography-plan015/p015_phase6_{checks,perf,android_check}_20261226.*`、`p015_phase6_diff_report_20261226.md`。⑥ 边界：无显示环境未做桌面/真机人工 UI 验收与截图；Android SAF 文件选择器未实现；字体下载进度仅 0%/100%（非流式）；桌面 Linux 文件选择依赖 zenity/kdialog 未验证；未构建桌面安装器/Android APK；并行 UI WIP 未混入提交且其 Slint 构建告警未处理；`XY-SPEC-002 v0.3`、总索引/README 收口与旧路径清理留 Phase 8；下一步 Phase 7 滚动模式。

### Phase 7：滚动模式（已确认要做；分页主线稳定后启动的独立阶段）

> 2026-12-26 用户确认：桌面端滚动模式要做；与分页共用排版核心，但作为独立视口阶段实现，不长期标注“暂不可用”。

- **共用核心**：复用 `xy-text` 的字体整形、断行、中文薄规则、章首标题块、段距/缩进/对齐、字体回退与繁简转换；不另写一套排版引擎。
- **连续布局**：新增连续布局模式：按正文栏宽排整章，不按视口高度切页；章首标题仍只在章首出现，标题/段距/首行缩进/标题居中与换行规则与分页模式一致；输出整章行盒/块坐标/总高度与字符偏移映射。
- **视口渲染**：沿用 `xy-render` 与 D1=A；整章不生成单张页图。按当前视口高度分块/瓦片按需渲染并缓存（键含布局指纹、栏宽、块范围、主题、DPR、实际字体与回退链指纹、繁简模式/OpenCC 版本），滑出回收、可预取少量相邻块。
- **交互**：支持滚轮、触控板、滚动条、`PageUp/PageDown`、`Space` 与方向键；点击正文中间仍切换顶栏/底栏显隐；底栏进度改为本章滚动百分比或字符进度，不显示“当前页/总页数”；章末滚动到下一章/目录的跳转口径在实现前写入 `XY-DESIGN-006`。
- **选区与查词**：滚动偏移换算为内容坐标；选区覆盖层随内容滚动；复制、查词、书签仍按正文字符偏移记录；目录跳转与恢复阅读按原文锚点定位到对应滚动视口。
- **模式切换与恢复**：阅读设置可选覆盖/滑动/滚动；切换模式后按原文偏移回到同一阅读位置，切回分页定位到所在页；重开阅读页恢复原文锚点而非页码。
- **设置与窗口变化**：字体、字号、字距、行距、段距、首行缩进、繁简、主题、窗口宽度变化后重新连续布局，保持原文锚点并重绘可见块；缓存按指纹失效。
- **性能与边界**：记录长章节（如 5k/10k 字）连续布局耗时、首屏时间、滚动帧率/掉帧与内存峰值，不能每次滚动重排整章；滚动模式不做横向翻页与分页翻页动画；覆盖/滑动模式保持原行为无回归。
- **验收**：滚动阅读连续无分页空白接缝；长章节滚动稳定；模式切换/重进恢复/选区查词/目录跳转/字体与主题切换位置正确；更新 `XY-DESIGN-006` 去掉“滚动暂不可用”口径；Android check 与门禁通过。
- **启动条件**：Phase 0–6 分页主线完成且已确认默认；不阻塞分页主线验收，但纳入本计划范围，不再无限期后置。

> **执行记录（2026-12-27，Phase 7 完成）**：**整章连续滚动模式落地并接入 UI，滚动坐标统一以整章布局顶边为 0**。① `xy-text` 新增 `parley_continuous.rs`（`ContinuousLayout`、`ContinuousBuilder`、`layout_continuous`），复用 `shape_rich`/`plan_chapter_title`/`heading_font_size`，不分页；提供 `max_scroll`/`viewport_scene`/`tile_scene`/`visible_lines`/`scroll_y_for_char_offset`/`char_offset_for_scroll_y`、0.01px 边界容差、偏移 0 回章首显示合成标题；修复坐标基准：锚点定位直接返回行顶 `line.y`，偏移回读以 `scroll_y` 为视口顶边，切片与回读同一坐标系。② `xy-render` 新增 `stream.rs`：`StreamCache` 48MiB LRU、`StreamCacheKey`（布局/场景/栏宽/块范围/瓦片/主题/DPR/字体/繁简）、`stream_cache_key` 与 3 个缓存单测；新增 `scroll_bench` 基准。③ `xy-reader-store` 同一 `ParleyLayoutEngine` 产出分页与连续布局，`PageRenderSnapshot` 增 `continuous`/`line_starts`/`chapter_text` 与滚动指标/切片/锚点方法。④ `apps/reader-slice`：`reader_page` 增章节级几何 `from_scene_with_block_bases`；`reader_render` 512px 瓦片缓存渲染与视口合成/预取；`bindings/reader.rs` 滚动重建/重锚、滚轮/拖动/滚动条/行/翻屏、章末章首切章、400ms 节流保存、跨视口选区/查词、底栏字符进度、失败回退分页提示；`settings.rs` 模式切换按偏移重锚；Slint 接通滚动属性/回调/滚动条/方向键与设置页滚动卡；原型启用滚动卡与连续滚动演示。⑤ 文档：`XY-DESIGN-006` 补充 7（滚动交互/坐标口径/验收）、`XY-IMPL-053` 实现记录、`p015_phase7_perf_20261227.txt`。⑥ 验证：`xy-text` Phase7 4 passed、`xy-render` stream 3 passed、slice 24 passed / 2 ignored、根 workspace 106 目标 484 passed、`xy-local` 通过、`ui_gate` 741/0/0、`engine_gate` 22/0/0、39 个 Rust 文件 fmt 通过、10 个核心 crate Android aarch64 check rc=0；证据 `p015_phase7_checks_20261227.txt`、`p015_phase7_diff_report_20261227.md`。⑦ 边界与后续：无显示环境人工视觉/手感验收、Android 真机帧率、回退分页时 Slint 模式索引表现留 Phase 8；自动翻页真实定时器、全书跨章搜索、超长章分段布局为后续；下一步 Phase 8（文档、测试与旧路径清理）。

### Phase 8：文档、测试与旧路径清理

- 更新 `XY-SPEC-002` 至 v0.3：Parley 断行边界、字体回退与系统默认口径、`heading_gap_em`、章首标题居中/长标题左对齐与标题块锚点规则、`letter_spacing_em` 0–0.5em 设置接线、验收变化。
- 新增 `XY-ADR-0016`（或 `XY-ADR-0005` 修订记录）：确认“Parley 内置优先 + 薄自研兜底 + 单一真源 + 系统字体默认/多来源字体”，并修订原 ADR 决策 1 与跨端一致表述。
- 同步 `XY-ARCH-007`（若新增模块/目录调整）、`XY-ARCH-008`/`XY-DESIGN-006`（字体、字体选择弹层、繁简设置、字距 UI、标题居中与滚动模式范围）、`XY-SPEC-003`（若 UI 契约/端口变化）；新增 `XY-IMPL-*` 实现记录；更新总索引与 README；三款字体清单/许可/SHA 归档。
- 删除对比开关和旧自研路径；全量测试（含 Phase 7 滚动模式）、UI/引擎门禁、构建与截图证据归档。
- **退出**：验收清单全勾选（含 Phase 7 滚动模式）；文档索引同步；用户确认关闭本计划。

> **执行记录（2026-12-27，Phase 8 旧兼容排版生产回退路径删除）**：用户确认删除。① `apps/reader-slice/src/composition/bootstrap.rs` 去掉 `XY_LEGACY_LAYOUT` 环境变量与系统字体缺失自动回退，始终 `TextChapterLayout::with_font_provider`（系统默认字体缺失时由字体注册表返回明确 `LayoutFailed` 错误）；`font_provider.rs::system_default_ready` 仅保留作诊断/测试。② `xy-reader-store/src/compat/text_layout.rs` 重写为纯 Parley 适配器：删除旧 `LayoutEngine`/`serif_engine`/内嵌旧排版字体、`new`/`with_options`/`is_parley`/`effective_options`/旧分页映射与 legacy 指纹；保留 `with_font_provider`/`with_font_stack`/`PageRenderSnapshot`/`options`，快照始终带连续布局。③ `xy-reader-store/src/compat/parley_adapter.rs` 与 `compat/mod.rs` 注释更新；`xy-reader-app/src/test_support/bootstrap.rs` 新增 `EmbeddedTestFontProvider`（测试字体模拟系统默认+思源宋体）并改走 `with_font_provider`；`text_layout_tests.rs` 全部切到字体栈，新增 `layout_spec_style_fields_affect_layout_geometry`、`parley_stack_accepts_legacy_font_aliases_and_rejects_unknown` 保持测试覆盖；`parley_font_registry.rs` 去掉 `is_parley` 断言。④ `xy-text::LayoutEngine` 未删除：仍被 25 条黄金用例/锚点测试/对比探针与 `spikes/s3-render` 使用，仅作为测试/对比参考，不接入生产（如需彻底归档另行确认）。⑤ 验证：store `compat-ports` **30 passed**（含 10 条适配层测试）、`xy-reader-app`（`test-support`）**147 passed**、根 workspace `--workspace --exclude xy-local` **106 目标 484 passed**、`ui_gate` 741 行 0/0、`engine_gate` 22 0/0、`cargo check --manifest-path apps/reader-slice/Cargo.toml --tests` 通过（4 GiB 环境 slice 全量 test 代码生成阶段 OOM，未重跑运行期；Phase 7 已验证 24 passed/2 ignored，本轮 slice 仅改组合根装配与 `cfg(test)` 导入，未改 UI/渲染逻辑）。⑥ 文档同步：ADR-0016 决策 6、SPEC-002 §11.5、XY-IMPL-054 更新为已删除口径。

> **执行记录（2026-12-27，Phase 8 文档与证据收口完成，旧路径清理待确认）**：① 规格：`XY-SPEC-002` 升 **v0.3**（新增 §11 新基线：内置优先/薄自研/单一真源、字体来源与唯一回退、章首标题/字距/繁简、连续滚动坐标口径与瓦片缓存、验证与边界；v0.2 文件归档改名）；`XY-SPEC-003` 补滚动模式平台投影（`ReaderUi` 4 属性 `reader-progress-ratio`/`reader-scroll-ratio`/`reader-scroll-thumb-ratio`/`reader-scrollable` 与 4 回调 `scroll-reader-by/to/line/end`、`ReaderText` 滚动输入、章节偏移保存与失败回退；无新 Route/共享接口/schema）。② 决策：新建 **`XY-ADR-0016`** 确认内置优先/薄自研/单一真源与系统默认/多来源字体，补充修订 `XY-ADR-0005` 决策 1 与跨端表述；`XY-ADR-0000` 升 v1.6 登记，ADR-0005 追加修订记录。③ 文档与清单：新增 `XY-IMPL-054` Phase 8 文档收口记录、`p015_phase8_fonts_manifest_20261227.md`（三款字体逻辑 ID/大小/SHA-256/OFL/URL 与校验口径）；`XY-DESIGN-006` 补充 7 与整合原型已在 Phase 7 同步；总索引升 v4.76、README 同步；`XY-ARCH-007/008` 本阶段无目录/UI 结构变化无需改写。④ 证据：`p015_phase7_checks_20261227.txt`（根 workspace 106 目标 484 passed、slice 24 passed/2 ignored、`xy-local` 通过、`ui_gate` 741 0/0、`engine_gate` 22 0/0、39 文件 fmt 通过、10 核心 crate Android check rc=0）与 `p015_phase7_diff_report_20261227.md`。⑤ 边界与待办：旧兼容排版回退路径（`bootstrap.rs` 的 `XY_LEGACY_LAYOUT=1`/系统字体缺失回退及 `xy-reader-store/src/compat` 旧引擎布局桥）**尚未删除**，删除会改变字体缺失降级与兼容测试，需用户确认；无显示环境人工 UI 视觉/手感与 Android 真机帧率验收待补；本计划退出需用户确认关闭。

## 8. 验收与回退

### 8.1 验收清单

**功能**
- [x] 默认系统字体离线可正常分页；三款字体均未随包内置，点击下载后校验 SHA-256 并可用；断网/校验失败显示重试且不落为已安装；下载后重启仍可用；当前字体不可删除，删除其他字体后回退系统默认且进度不丢；许可证可查看。
- [x] 字体选择弹层顺序/预览/状态/进度与 §5.5 一致；繁简设置默认简体+关闭，开启后 `t2s`/`s2t` 正确，切换繁简/开关不丢进度且不写回原文。
- [x] 字体、字号、字距、行距、段距、首行缩进、繁简、主题切换后视觉与分页一致。
- [x] 章首标题仅第一页出现、不缩进、整块不跨页拆；单行章首标题居中，长标题换行整块左对齐，二级/三级小标题保持左对齐；标题下间距 1.5em 稳定且不叠加首段段距；标题换行按最后一行计算。
- [x] 避头尾、标点挤压、两端对齐、标题不落页尾、段末孤行、图片挪页保持。
- [x] 长按选词、拖动扩选、复制、查词、翻页、目录、换章、退出重进恢复、主题切换正常；选区不重排正文。
- [x] 阅读页无前端估算重排；Slint 不计算字宽和断行；页图为 `xy-render` 输出（D1=A）。
- [x] **滚动模式（Phase 7）**：整章连续滚动无分页空白接缝；滚轮/触控板/滚动条/PageUp/PageDown/Space 可用；底栏显示本章滚动/字符进度而非页码；模式切换与重进按原文锚点恢复；选区查词/目录跳转/字体字号主题切换/长章节滚动性能与内存达标；覆盖/滑动无回归。

**工程**
- [x] `cargo test --workspace`、相关 crate 测试、`cd apps/reader-slice && cargo test` 通过且测试数不减少。
- [x] 构建零告警；`python3 tools/ui_gate.py` 通过（`app.slint` ≤760）；`python3 tools/engine_gate.py` 通过。
- [x] `aarch64-linux-android` check 通过（以环境可用为准并记录）。
- [x] 章节排版/翻页基准不劣于基线 1.15 倍；页图/布局/繁简缓存和内存峰值有记录；实际字体与回退链指纹、繁简模式/开关/OpenCC 版本进入缓存键的测试存在。
- [x] 未新增数据库表/迁移（schema v11 不变）；字体文件/状态/许可证位于应用数据目录（`fonts.json`）；安装包无三款字体体积增量。
- [x] `XY-SPEC-002`、ADR 修订、实现记录、总索引/README/相关设计文档同步。
- [x] **旧兼容排版回退路径清理（2026-12-27 已完成）**：删除 `apps/reader-slice/src/composition/bootstrap.rs` 中系统字体缺失/`XY_LEGACY_LAYOUT=1` 的旧兼容回退与 `xy-reader-store/src/compat/` 旧引擎布局桥，测试装配改用嵌入式测试字体栈；store `compat-ports` 30 passed、app 147 passed、根 workspace 106 目标 484 passed、slice `cargo check --tests` 通过（4 GiB 全量测试代码生成 OOM 未重跑）；证据见 `p015_phase8_checks_20261227.txt`、`XY-IMPL-054`。


> **收口说明（2026-12-27）**：上述 15 项按自动测试/联网字体证据/门禁/Android check/性能/清理证据勾选（证据见 `p015_phase7_checks_20261227.txt`、`p015_phase6_font_live_20261226.txt`、`p015_phase6_perf_20261226.txt`、`p015_phase8_checks_20261227.txt` 与 `XY-IMPL-054`）；勾选只代表自动证据已通过，不代表人工视觉验收或计划退出已完成。以下两项仍待用户确认，保持未勾选：

**待用户确认 / 人工验收（未关闭）**
- [ ] **人工 UI 验收**：在具备显示环境后复核覆盖/滑动/滚动真实手感、四主题、三尺寸窗口（1280×800 / 880×640 / 720×520）与 Android 真机帧率；无显示环境期间不得用自动测试替代人工视觉结论（见 `XY-IMPL-054 §2`）。
- [ ] **计划退出**：由用户确认关闭 `XY-PLAN-015`；在此之前保持“执行中（Phase 8 清理完成、仅人工 UI 验收与计划关闭待确认）”状态。
### 8.2 回退

| 阶段 | 回退方式 |
|---|---|
| Phase 0–1 | 纯字段/基线提交，可直接回退该提交；旧配置兼容测试保证 |
| Phase 2–4 | 对比开关保持旧排版路径；默认切换后出现回归可切回旧模式直至修复 |
| Phase 5 | 保留旧渲染路径开关直至验收；字体/模型改动不随渲染回退丢失 |
| Phase 6–8 | 按阶段提交回退；删除旧路径前打 tag；schema 未变，无数据回滚；滚动模式 Phase 7 独立提交，可单独回退到仅覆盖/滑动而不影响分页主线 |

### 8.3 风险登记

| 风险 | 影响 | 缓解 |
|---|---|---|
| Parley 断行不满足中文避头尾 | 行首标点、断行质量下降 | Phase 2 Spike；保留薄断点修正层；不硬切 |
| 每段 Layout 数量增加 | 章节排版耗时/内存上升 | 基准对照；只保留当前章布局与页缓存；劣化 >15% 时优化后合 |
| 导入/按需下载字体损坏或网络中断 | 启动失败、误用未校验文件 | 大小/SHA-256 校验、`.part` + 原子重命名、失败重试/可删除、OFL 许可随附并可查看、不后台自动下载、仅应用数据目录 |
| 繁简转换偏移错位或性能开销 | 阅读进度漂移、切章变慢 | 段落级+最近字符偏移映射、按章节缓存、转换失败回退原文、性能基准对照 |
| 系统字体默认导致跨端分页不同 | 旧“跨端一致”承诺失效 | 文档改口径；同设备/同字体确定性；字符偏移恢复；缓存字体指纹隔离 |
| 首行缩进/标题块/段距与 Parley 行布局冲突 | 行宽或标题间距异常 | 行盒测量与独立测试；标题不锚点化；保留旧模式对照 |
| 合成标题改变 `block_idx` | 旧进度/书签漂移 | Phase 1 确定非锚点标题块或 char_offset 映射；旧数据恢复测试 |
| 字体回退或系统字体更新导致旧缓存错位 | 旧分页/旧页图被复用 | 实际字体+回退链指纹进键；系统字体变化重算；缓存版本失效 |
| 页图 DPI/内存问题 | 高 DPI 模糊或内存上涨 | DPR 进键、页面缓存上限、截图对照；D1=A 已锁定，若受阻回 §10 重新确认 |
| 滚动模式长章节掉帧/内存上涨 | 连续滚动卡顿、锚点漂移 | 分块按需渲染与回收、缓存键含字符锚点、长章节基准；Phase 7 独立验收与回退 |
| 与 M5-4 并行冲突 | 两套实现/迁移返工 | 串行执行（§3.3）；保持 `xy-text` facade 便于搬迁 |
| `xy-text/src/lib.rs` 继续膨胀 | 违反长度棘轮 | 新代码按模块拆分；旧文件只保留导出与兼容入口 |

## 9. 文档同步清单（Phase 8 及切换默认前）

| 文档 | 动作 | 时点 |
|---|---|---|
| `XY-SPEC-002` | 升至 v0.3：Parley 断行边界、字体回退/系统默认口径、`heading_gap_em`、章首标题居中/换行左对齐与标题块锚点规则、字距 0–0.5em、验收变化 | Phase 2 结论后起草，Phase 8 定稿 |
| `XY-ADR-0016` 或 `XY-ADR-0005` 修订 | 记录内置优先/薄自研/单一真源/字体三层来源与跨端口径变化 | 切换默认排版前 |
| `XY-ARCH-007` | 若新增模块或目录落位变化则同步（不新增 crate） | Phase 3/8 |
| `XY-ARCH-008`、`XY-DESIGN-006` | 字体选择弹层、三款按需下载字体、繁简设置、字距设置 UI、章首标题居中（换行左对齐）、页图/选区边界、主题 token；`DESIGN-006` 已同步 v1.0（补充 2）/2026-12-26；滚动交互口径在 Phase 7 前补入 | Phase 6/7/8（当前设计规范已记录确认结论与规划）；2026-12-27 已补入滚动交互口径并通过 `XY-DESIGN-006` 补充 7 |
| `XY-OVERVIEW-001`、`00-项目文档总索引.md`、`README.md` | 登记 D1/D2/D4/D5/D6/F1 全部确认、`DESIGN-006` 补充 7 与滚动模式纳入计划；同步 Phase 0–8 完成与最新基线（根 484 / 切片 24+2 ignored / `app.slint=741` / `engine_gate` 22 members（6 个引擎 crate）） | Phase 8 已同步（2026-12-27；此前“未启动/WIP”表述已清除） |
| `XY-SPEC-003` | 若 `ChapterLayoutPort`/UI 契约新增查询或字段则同步（含滚动连续布局/视口） | Phase 1/5/7 |
| `XY-IMPL-*` | 新增实现记录（阶段、测试数、截图、基准、字体清单、滚动性能） | Phase 8 |
| `00-项目文档总索引.md`、`README.md`、`XY-OVERVIEW-001` | 登记本计划状态、结果与文档地图 | 落库时/Phase 8 |

## 10. 决策记录（D1–D6 / F1，2026-12-26 全部确认）

| 编号 | 决策 | 最终口径 |
|---|---|---|
| D1 | 阅读页渲染路线 | **A：`xy-text` → `xy-render` 页图 → Slint `Image` + 选区覆盖层**（符合 `XY-ADR-0005`）；不再保留行级 glyph run 备选 |
| D2 | 中文规则落点 | **Parley 断行为主体 + 后处理薄规则**（避头尾、标点挤压、对齐修正）；Phase 2 验证并锁定覆盖细则 |
| D3 | 字体策略 | **默认系统字体；三款字体按需下载、不随包内置（思源宋体 SC 地区子集 / 霞鹜文楷 GB / 霞鹜文楷屏幕版 GB）；支持导入；缺字回退链：选中字体 → 系统默认字体 → 替代字形；内置/导入字体不参与自动回退**；清单/UI 见 §5.4–§5.5 |
| D4 | 字距 UI | 本轮增加 `letter_spacing_em` 设置：**0–0.5em，默认 0**；UI 可连续滑杆或三档，Phase 6 定 |
| D5 | 滚动模式 | **要做**。本轮分页主线先完成覆盖/滑动；滚动作为本计划独立 **Phase 7** 实现，与分页共用排版核心，不再长期标注“暂不可用” |
| D6 | 标题样式/间距 | 沿用 `XY-SPEC-002` §3.3（一级 1.5×/700）；**章首标题默认居中，单行居中，标题换行时整块左对齐；二级/三级小标题仍左对齐；不缩进**；新增标题下间距 `heading_gap_em` 默认 1.5em，标题与至少 2–3 行正文同页 |
| F1 | 导入字体 | **保留导入**；仅 `.ttf/.otf`，单文件 ≤50 MB，总数 ≤10 个或总计 ≤200 MB；复制到应用私有目录、SHA-256 去重、`fonts.json` 管理；仅本地使用不上传/不再分发；**去掉授权/合规提示弹窗** |

### 10.1 已确认补充（2026-12-26）

| 项 | 已确认口径 | 落点 |
|---|---|---|
| 字体数量 | 三款：思源宋体 SC 地区子集、霞鹜文楷 GB、霞鹜文楷屏幕版 GB；不加入思源黑体/文渊/朱雀仿宋 | §5.1、§5.4 |
| 字体获取 | 全部按需下载、不随包内置、不后台自动下载；用户点击“下载”才联网；SHA-256 校验；OFL 1.1 附许可；合计约 61.3 MiB | §5.4、§5.5、Phase 3/6 |
| 默认与回退 | 默认系统字体；缺字只回退系统默认字体 | §5.1、Phase 3 |
| 繁简设置 | UI 先行；后端口径：`script_mode` 简体/繁体 + `script_convert` 默认关闭；OpenCC `t2s`/`s2t`；不写回原文；缓存与进度映射见 §5.3/§5.6 | §5.6、Phase 1/4/6 |

## 11. 版本记录

| 版本 | 日期 | 内容 |
|---|---|---|
| v1.0（补充 2） | 2026-12-26 | **D1/D2/D4/D5/D6/F1 全部确认**：D1=A 锁定页图路线；D2 薄规则；D4 字距 0–0.5em/默认 0；D5 滚动模式要做并新增独立 Phase 7（原 Phase 7 顺延 Phase 8）；D6 章首标题居中（单行居中/换行左对齐）+ `heading_gap_em` 1.5em；F1 保留导入字体并去掉合规提示；同步 §4.2、§5.2、§7、§8、§9；状态改为方案已确认（未启动） |
| v1.0（补充 1） | 2026-12-26 | **已确认**：三款字体清单/地址/SHA-256（按需下载、不随包内置、约 61.3 MiB、OFL 1.1）；字体选择弹层与详情 UI；繁简设置（OpenCC `t2s`/`s2t`、默认关闭、不写回原文、偏移映射）；冲突 8 改为按需下载并新增冲突 9；补 §5.3 缓存/进度、§5.4–§5.6、Phase 1/2/3/4/5/6/7、验收/风险/文档同步与 §10.1 |
| v1.0 | 2026-12-26 | 首次登记：整理“内置优先 + 单一真源”排版方案、段距/首行缩进/章首标题块约定、系统默认+内置+导入字体方案，完成约束核对与冲突登记（Parley 断行、跨端一致、标题锚点、标题样式、文件长度、WIP 与字体 ID） |
| v1.0（补充 3） | 2026-12-26 | **基线同步最新状态 + Phase 0 完成**：`事实基线` 刷新为 2026-12-26 05:07 +08 快照——HEAD `ea8ac8b`（M5-3 已完成、M5-4 未开始）、干净 worktree 根 436/102 目标 + 排版三 crate 55 + 切片 18 + `engine_gate` v1.3 21/0/0 + `ui_gate` 686/0/0 + fixture 200 OK + fmt 通过；主工作区 WIP 44 条（31 M + 13 ??，未跟踪 16 文件 = 本计划 7 + 并行 UI 9），HEAD `app.slint=686`、WIP 版 `667` 行；排版适配层落点更正为 `xy-reader-store/src/compat/text_layout.rs`；§9 标注总索引/README/OVERVIEW 当前为并行未提交 WIP 且仍写“未启动”，Phase 8 统一刷新。Phase 0 产出：对比探针 `crates/xy-text/examples/typography_probe.rs`（默认 `--mode old`，`--mode new` 明确拒绝）、对比脚本 `tools/typography_compare.py`、8 样例独立基线与证据 `docs/test/evidence/typography-plan015/`；用户确认方案 A（本计划 Phase 0–8 先于 M5-4） |
| v1.0（补充 4） | 2026-12-26 | **Phase 1 完成（设置字段、字体 ID 与参数接线）**：`heading_gap_em` 1.5 默认/1.0–2.0 校验、字距 0–0.5em；`ReaderSettings` 新增字距/繁简字段，字体逻辑 ID 化并兼容旧 `default`/`serif`、保留 `imported:*`、旧 JSON 缺字段/未知值可加载；`LayoutSpec` 补 `letter_spacing_em`/`heading_gap_em`；Feature 新增字距步进/繁简入口并验证持久化；store `effective_options` 全字段透传，未接入/未知字体显式报错不静默回退；干净 worktree 根 442/102 目标、排版 55、切片 18/0 warning、`engine_gate` 21/0/0、`ui_gate` 686、fixture 200、旧模式探针 0 差异；标题输入与锚点口径确认（Phase 4 实现）；证据 `p015_phase1_checks_20261226.txt` |
| v1.0（补充 5） | 2026-12-26 | **Phase 2 完成（Parley 与字体能力 Spike）**：新增 `spikes/p015-typography` 独立验证（2 单测，生产依赖/主流程零改动）；7 项结论落 `S6-P015-Parley与字体能力.md` 与 `p015_phase2_spike_20261226.{json,txt}`：断行需薄修（仅 `——` 拆行，Rest 避头尾覆盖，`BreakWord` 兜底）、段/缩进/标题间距/字距/选区/vello_cpu/OpenCC 可用，字体与缓存键/多字体桥接为 Phase 3/5 薄修；锁定 `std/system/complex-scripts`、受限回退集合、`——`/`……` 不拆、缓存键扩 DPR+字体+回退链+繁简、`PageScene::Line` 多字体标识；`engine_gate` members 22 / 0/0；三款真实字体与真机项留 Phase 3/6 |
| v1.0（补充 6） | 2026-12-26 | **Phase 3 完成（Parley 主链路与字体注册表）**：`xy-text` 新增字体栈/Parley 断行/分页/缓存键模块（新链路可选并行，旧默认不变，拆 `parley_contract.rs` 控 400 行）；平台 `fonts` 完成系统默认解析、三款内置清单与 `fonts.json`/导入/删除回退/`FontDownloadTransport` 校验下载与许可证；store `TextChapterLayout` 新增 `FontStackProvider` 注入的 Parley 模式；`LayoutSpec` 加 `script_mode/script_convert`，`xy-reader-app/shared/script.rs` 接 OpenCC `t2s`/`s2t`+偏移映射+有界缓存，`LoadChapter` 排版前转换且 `content.text` 保留原文；`xy-text` 37、model 26、platform 12、store 29、app 全过（新增 7+2 集成）、fmt 通过、`engine_gate` 22/0/0；探针 8 样例 `changed=2 severe=0`（`mixed_latin_numbers` 断行/对齐、`punctuation` 1→2 页待 Phase 4 标点挤压），差异报告与证据落 `docs/test/evidence/typography-plan015/p015_phase3_*`；默认旧引擎保持 |
| v1.0（补充 8） | 2026-12-26 | **Phase 5 完成（渲染桥接通、删除前端重复排版）**：`xy-text` glyph `font_slot`；`xy-render` 多字体+DPR+`RenderContextKey`/扩缓存键（旧像素 golden 不变）；store `PageRenderSnapshot` 暴露最后 `PageScene` 与字体/繁简指纹；`reader-slice` 删除 `reader_text.rs`，新增 `reader_page.rs`/`reader_render.rs`/`composition/font_provider.rs`，`ReaderText.slint` 改 `Image`+选区覆盖层，选区/复制/查词用真实几何；`bootstrap.rs` 系统默认字体可用时默认 Parley 生产链路，缺失或 `XY_LEGACY_LAYOUT=1` 回退旧兼容引擎；测试 `xy-text` 53、`xy-render` 12、store 30、切片 18（干净基线）、workspace 105 目标 474、`xy-local` 15；`engine_gate` 22/0/0、`ui_gate` 687/0/0、触碰路径 fmt 通过；证据 `p015_phase5_*`；无显示环境人工 UI 验收留 Phase 8，下一步 Phase 6 |
| v1.0（补充 7） | 2026-12-26 | **Phase 4 完成（中文薄规则、章首标题块与分页）**：`xy-text` 拆出 `parley_pages.rs`/`parley_scene.rs`/`parley_title.rs`，`parley_line.rs` 以 `LineBreakOverrideFn` 保 `——`/`……` 成对不拆、`StyleProperty::LetterSpacing` 做标点挤压、行结果后逐簇两端对齐；章首标题单行居中/换行左对齐、标题块不跨页且超高独占页、`heading_gap_em` 不叠段距；`TextLine.synthetic` 隔离合成标题锚点/选区/复制，`parley_layout.rs` 新增 `try_layout_with_title`，管道版本 `phase4-v1`；store 透传目录标题并纳入缓存键；繁简转换失败回退与字体/字号/繁简变化进度恢复补测；`xy-text` 53、store 30、app 全过、workspace 105 目标 472 passed、`xy-local` 15、`engine_gate` 22/0/0、fmt 通过；探针 `changed=1 severe=0`（`punctuation` 已一致，`mixed_latin_numbers` 仅对齐字形指纹变化）；报告/证据 `p015_phase4_*`；默认旧引擎保持，下一步 Phase 5 |
| v1.0（补充 9） | 2026-12-26 | **Phase 6 完成（设置 UI/字体管理/性能收口）**：`xy-reader-net` `raw_bytes` + `rustls-tls-native-roots`；`FontManager` `install_builtin_bytes`/`record_failure`；字体布局/目录/进度/失败重试与删除回退接线；字距/行距/段距/首行缩进三档/繁简设置全链路；修复 Parley 字形归属逐 run 比较整份字体字节的 95× 退化（改用 `Blob::id()`），`typography_bench RATIO=0.785` PASS；页图 P90 6.05ms、翻页缓存命中 1.06ms、选区拖动 18.7µs、繁简 0.29ms；根 workspace 477 passed、store 30、slice 22+2 ignored（另行均 passed）、`xy-local` 15、`ui_gate` 715/0/0、`engine_gate` 22/0/0、核心 crate Android check rc=0、schema v11 未变、release 二进制 63,980,840B 且三款字体未入包；证据 `p015_phase6_*`；人工 UI 验收/Android SAF/流式进度等边界留 Phase 8，下一步 Phase 7 滚动模式 |
| v1.0（补充 10） | 2026-12-27 | **Phase 7 完成（滚动模式）**：`xy-text` 连续布局（复用分页整形/标题/薄规则）与视口切片/瓦片/锚点闭环，修正 `scroll_y` 统一以整章布局顶边为 0；`xy-render` 512px 瓦片 48MiB `StreamCache`；store 同源产出分页+连续布局与整章选区文本；reader-slice 滚动渲染/缓存/输入/滚动条/底栏进度/章节切换/节流保存/模式切换重锚与失败回退；Slint 与整合原型启用上下滚动；`XY-DESIGN-006` 补充 7、`XY-IMPL-053`、`p015_phase7_{perf,checks}_20261227` 与 diff 报告落盘；验证 slice 24 passed/2 ignored、根 workspace 106 目标 484 passed、`xy-local` 通过、`ui_gate` 741/0/0、`engine_gate` 22/0/0、fmt 通过、核心 crate Android check rc=0；人工 UI 验收/旧路径清理留 Phase 8 |
| v1.0（补充 11） | 2026-12-27 | **Phase 8 文档与证据收口（旧路径清理待确认）**：`XY-SPEC-002 v0.3` §11、`XY-ADR-0016` + `XY-ADR-0000 v1.6` + ADR-0005 修订记录、`XY-SPEC-003` 滚动契约、`XY-IMPL-054`、三款字体清单/SHA 归档、总索引 v4.76 与 README 同步；Phase 7 证据（106 目标 484 passed 等）落盘；旧兼容排版回退路径删除与人工 UI 验收待用户确认，计划暂不收口 |
| v1.0（补充 11，基线同步） | 2026-12-27 | 同步 Phase 8 收口后状态：顶部升补充 11/基线 484/24+2/741/22；§8.1 将 14 项自动证据已通过项勾选，并把人工 UI 验收、旧兼容排版回退路径清理、用户确认关闭三项列为未勾选待确认；§9 移除“并行 WIP/未启动”旧表述 |
| v1.0（补充 12） | 2026-12-27 | **删除旧兼容排版生产回退（用户确认）**：`bootstrap.rs` 去掉 `XY_LEGACY_LAYOUT`/系统字体缺失回退；`TextChapterLayout` 仅保留 Parley 适配器并删除旧引擎字段/构造器/内嵌旧字体；app 测试装配改用嵌入式测试字体栈；`xy-text::LayoutEngine` 仅留测试/对比参考不接生产；更新 ADR-0016 决策 6、SPEC-002 §11.5、XY-IMPL-054；仅剩人工 UI 验收与关闭计划确认 |
