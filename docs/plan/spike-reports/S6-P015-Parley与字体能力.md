# S6 / P015-P2：Parley 与字体能力 Spike 报告

| 项目 | 内容 |
|---|---|
| 文档编号 | XY-SPIKE-P015-P2 |
| 版本 | v1.0 |
| 日期 | 2026-12-26 |
| 状态 | 已完成（Linux x86_64 云主机代理；Windows/Android 真机项未测，不宣称真机结论） |
| 关联 | `XY-PLAN-015` v1.0（补充 4）§7 Phase 2；`XY-SPEC-002` v0.2；`XY-ADR-0005`；后续 `XY-ADR-0016`（Parley 断行切换与薄规则） |
| 执行环境 | Linux x86_64，Rust 1.100.1；release 构建；系统字体 `Noto Sans CJK SC` face 2（`/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc`） |
| 复现 | `cargo run --release -p p015-typography -- --out docs/test/evidence/typography-plan015/p015_phase2_spike_20261226.json` |
| 证据 | `docs/test/evidence/typography-plan015/p015_phase2_spike_20261226.json` / `.txt`；Spike 源码 `spikes/p015-typography/`（2 个单测通过） |

---

## 1. 结论表（7 项）

| # | 验证项 | 结论 | 关键实测摘要 | 后续落点 |
|---|---|---|---|---|
| 1 | Parley `break_all_lines(Some(width))` 中文/中英/数字/标点断行与避头尾 | **需薄修正**：Parley 主体可直接用，仅需补破折号等薄规则 | `LineBreak::Strict` 下 4 组样例均无行首/行尾禁则违规、无英文/数字词内拆分；宽度扫描（100–420px/步长 11，30 档 × 4 文本，120 布局 / 856 行）：行尾开标号 0、行首闭标点/引号等 0，**仅 `—` 行首 12 次（破折号 `——` 被拆开）**；行宽不超版心（常规 260px 时 0 溢出）；窄宽下超长不可断 token 溢出 23 行，`OverflowWrap::BreakWord` 可将编号/数字溢出 2→0、上下文 1→0（100px 下 `mixed_zh_en` 仍有 2 行 100px 窄于英文词+空格，250–260px 阅读宽度不触发）；行尾 ASCII 空格有 4.48px 悬挂（148 行，属于空白悬挂，不是标点悬挂） | Phase 4 在 Parley 行结果上加“`——`/`……` 成对不拆”等薄规则（不接管整行断行）；Phase 3 统一启用 `OverflowWrap::BreakWord` 兜底超宽 token；Phase 4 只做标点挤压/对齐修正 |
| 2 | 每段独立 Layout + `set_text_indent`、段距叠放、`heading_gap_em` 行盒测量 | **可直接用**；D6 标题单行居中/换行左对齐需薄包装 | 20px 正文、2em 缩进：首行 offset/首字符 x = **40px**，次行 0px；段高 144px；叠放 `y_next = y_prev + layout.height() + 段距` 实测段距 16px 精确；标题 30px（1.5×）/700、不缩进：`heading_gap_em=1.5` 实测标题行盒底边→正文首行行盒顶边 = **30px**（=1.5×20，不叠加首段段距）；单行标题 `Alignment::Center` 实测 offset 21.64px = 期望 21.64px（偏差 0）；窄宽换行标题（5 行）`Alignment::Left` 各行 offset 全 0 | Phase 3 按段建 `Layout`，用 `layout.height()` 与“末行 `block_max_coord`→首行 `block_min_coord`”叠放；**注意 Parley 对齐按行生效**：D6 不能直接对换行标题设 Center，Phase 4 先以 Start 断行测行数，单行时居中（重排或按 `(width-advance)/2` 调 offset），多行保持整块左对齐 |
| 3 | 系统默认字体解析、内置注册、导入字体、缺字回退与缺失字形 | **需薄修正（生产接线）**；注册/回退机制可直接用 | 生产 `xy-text` 现状 `parley` 仅 `std` + `CollectionOptions{system_fonts:false}` → 系统字体 **0 个**；Spike 启用 `system` 后 `FontContext::new()` 发现 **1904** 家族，按 `Hani/zh-CN` 回退族解析出 `Noto Sans CJK SC` face **2**（19484784 字节 TTC）；`register_fonts` 用逻辑 ID `builtin:source-han-serif-cn` 等注册仓库测试字体（三款真实按需字体本地不存在，仅验证机制）可正常排版；导入 `imported:f886b6813c136c43` 注册 1 家族可排版，非法字节返回 0 家族且不 panic；受限集合（仅主字体 `builtin:primary-test` + 系统默认 `system-default`，`system_fonts:false`）：`星阅Ωཀ` → 3 个 run（primary/星阅、system-default/Ω、primary/ཀ），Ω 正确回退系统默认，缺字的 ཀ 留在 primary 且 **glyph id 0 计数 1**（可诊断，不是静默空白） | Phase 3 打开 `parley` 的 `system` + `complex-scripts` feature（平台层解析系统默认中文字体 face；若某平台 `system` 后端不可用则以平台字体目录扫描兜底）；排版集合固定为“当前选中字体 + `system-default`”两族，**不把其它系统/内置/导入字体加入回退链**；`FontFamily` 设为 `[selected, system-default]`；逐 run 记录实际字体身份并统计 glyph id 0 作为缺字诊断；三款真实字体下载/SHA-256/许可仍由 Phase 3 下载管理完成 |
| 4 | 中文字距 `LetterSpacing` 对 cluster advance/分页影响 | **可直接用** | 20px 字号：0 / 0.1 / 0.25 / 0.5em 时首簇 advance = 20/22/25/30px，增量精确等于 `em × font_size`；首行字符数 13→11→10→8，行数 3→3→3→**4**，总高 108→108→108→**144px**；各行 advance 均 ≤ 宽度（0/0.1/0.25/0.5em 下最大行宽 260/242/250/240px）；**每行末簇之后也计入字距**（首行 advance 精确等于 `chars × (font_size + spacing)`），因此字距参与断行且影响分页 | Phase 3 把 `letter_spacing_em` 以 `em × font_size` 传给 `StyleProperty::LetterSpacing`；Phase 4/5 测试与缓存键纳入字距；无需自研字距或修正 |
| 5 | 命中测试/选区几何按字符偏移返回矩形 | **可直接用（需偏移/坐标转换）** | 300px 宽、3 行文本，选区字符 [4,37)（UTF-8 字节 [12,73)）跨 2 行 → `Selection::geometry` 返回 **2 个矩形**（行 0：x 80–300、y 0–36；行 1：x 0–248.08、y 36–72）；2/2 矩形中点 `Cluster::from_point` 命中回环成功（命中文本“文”“u”位于对应行）；`primary_caret` 4 个字节偏移均落在对应行 x 范围内 | Phase 5 UI 选区覆盖层直接使用 Parley `Selection`/`Cluster` 几何（添加页原点偏移）；阅读器锚点按字符偏移存储，进入 Parley 前转 UTF-8 字节偏移；`Cluster::from_point` 返回 `(Cluster, ClusterSide)`，不需要重排正文 |
| 6 | `vello_cpu` 页图路线与 DPR/主题缓存 | **可直接用；缓存键与多字体桥接需薄修正（Phase 5）** | release 下 360×640 页（标题+2 段）预热后 **0.156–0.203ms**（首帧 0.518ms），深色主题首帧 0.156ms，RGBA 921600 字节、采样 80 种颜色；纸张/深色帧与缓存键均不同；`PageCache` 第二次 `get_or_render` 渲染闭包调用 **0 次**（命中）；2× DPR 视口 720×1280 + 88px 字号渲染 **3.645ms**。当前 `PageCacheKey = scene_hash + theme_hash + page`，**不含 DPR / 字体指纹**；`PageRenderer` 每渲染器只持 1 份 `FontData`，`PageScene::Line` 无字体/face 标识 | Phase 5 扩展 `PageCacheKey`：DPR + 实际字体（族/face index/SHA-256）+ 回退链指纹 + 繁简模式/开关/OpenCC 版本；`PageScene::Line`（或按 run）增加字体标识，`PageRenderer` 注册多份 `FontData` 并按行选用（vello_cpu `glyph_run(resources, &FontData)` 本身支持多字体）；注意 `get_or_render` 首帧插入后也返回 `Cached` 变体，统计命中应看渲染闭包是否被调用 |
| 7 | OpenCC `t2s`/`s2t` 覆盖、性能与偏移映射 | **可直接用** | `ferrous-opencc 0.4.0`（Apache-2.0，纯 Rust，无系统库）；`S2t`/`T2s` 均可从内置配置构建（构建 25.0ms / 0.1ms）；5 段含科技词、成语、标点、中英数字的样例 s2t 全部转换、t2s 回译与原文完全一致；20 万字（200028 字符 / 503868 字节）release 转换：s2t 平均 **19.5ms（24.6 MB/s）**、t2s 平均 **13.9ms（34.6 MB/s）**，折算 3000 字章节约 **0.29ms / 0.21ms**；词典静态审计：`STPhrases` 49192 + `STCharacters` 3980、`TSPhrases` 277 + `TSCharacters` 4113 条**全部等长映射（0 条非等长）**；实测所有段落与 200028 字语料转换前后字符数一致 → 段落内偏移可按 **1:1 恒等**，段落起点精确对应；已实现“段落级 + 比例最近字符回退”的 `OffsetMap` 并单测（`round(src*dst_chars/src_chars)`，用于未来非等长配置如 `s2twp` 的 156 条非等长 TWPhrases） | Phase 3 接入 `s2t`/`t2s`：按段落转换并缓存显示文本 + 段落边界偏移表（等长段落恒等，非等长走最近字符回退）；不写回原文；缓存键含繁简模式/开关/OpenCC 版本；转换失败回退原文；阅读进度/书签继续按原文偏移 |

---

## 2. 关键发现与决策依据

### 2.1 Parley feature 与 ICU4X 中文分词告警

- 当前生产 `crates/xy-text/Cargo.toml` 为 `parley = { version = "0.14.0", default-features = false, features = ["std"] }`，没有 `system`，也没有 `complex-scripts`。
- Spike 首次以 `["std", "system"]` 运行时，每次中文布局都打印 `ICU4X data error: No segmentation model for complex script: Chinese/Japanese`（与旧实现已知噪声一致）；加上 `complex-scripts` 后告警完全消失，且断行/选区结果与未启用时一致（逐字段比对一致）。
- **锁定**：Phase 3 为 `parley` 启用 `["std", "system", "complex-scripts"]`（若 Android/Windows 某平台 `system` 后端不可用，平台层用目录扫描 + 显式 `register_fonts` 补足）；分词词典内置进二进制的体积增量在 Phase 6 安装包检查中记录，三款字体仍不入包。

### 2.2 避头尾薄规则范围（Phase 4 输入）

- `LineBreak::Strict` 已覆盖：行首闭标点/后引号/后括号（。，、；：？！）》」』】〕”’ 等）0 违规；行尾前引号/前括号（（《「『【〔“‘）0 违规；英文/数字词内不拆 0 次；行尾空格仅悬挂 4.48px（空白悬挂，视觉不可见）。
- 唯一系统性命中：**破折号 `——` 在宽度扫描中被从中间拆开**（后一 `—` 落到行首，12/856 行，涉及 100/111/166/221/232/243px 等宽度）。`……` 在本次样例/扫描中未出现行首拆分，但按中文出版规则应与 `——` 一并纳入“成对不拆”薄规则。
- 超宽不可断 token（`XY-20261226-0001，`、`1080×2400 ` 等）在窄于 token 的宽度下会超出版心（23/856 行，全部为宽度 100–122px 量级）；`OverflowWrap::BreakWord` 可消除编号/数字溢出（编号样例 2→0、187px 上下文 1→0）；100px 极窄下 `Markdown ` 因词本身+空白悬挂仍记为 2 行溢出，正常阅读宽度 250–420px 不触发。Phase 3 默认设置 `OverflowWrap::BreakWord`，Phase 4 用例覆盖长 URL/编号/英文词。
- 结论：**不恢复自研整行断行**；在 Parley 行结果上只做“成对标点不拆”薄修正 + 标点挤压/两端对齐/孤行等既有阅读器规则。

### 2.3 标题/段距/字距的实现注意

- 每段独立 `Layout` 时 `layout.height()` 只含本段行盒；叠放：正文段间 `y += layout.height() + paragraph_spacing_em * font_size`；标题与正文：`y_body = y_heading + heading_layout.height() + heading_gap_em * body_font_size`，其中标题 `layout.height()` 末行底边与 `block_max_coord` 一致（Spike 实测 42px），不叠加首段段距（页首段距抑制由分页层做）。
- `set_text_indent` 的 `each_line=false, hanging=false` 实现首行缩进（后续行不缩进）；`Cluster::visual_offset()` 已含 `line.metrics().offset + inline_min_coord`，接入时不要重复相加。
- **D6 标题对齐**：Parley `Alignment::Center` 对布局内每一行生效；标题换行时必须整块左对齐。Phase 4 先按 `Start` 断行，若 `layout.len() == 1` 再按 `(content_width - line.advance)/2` 设置该行偏移或重排一次 Center；多行保持 Start（或 `Alignment::Left`）。Spike 已验证单行 Center 精确、换行 Left 各行 offset=0。
- **字距**：`LetterSpacing` 在每簇（含行末簇）之后增加 spacing；行宽公式 `chars × (font_size + letter_spacing_px)`；0.5em 时行数由 3 增至 4。Phase 3 直接映射字段，不改写宽度公式。

### 2.4 字体与多字体渲染桥

- 系统默认：`parley` 启用 `system` 后 Fontique 在 Linux 发现 1904 家族；用 `Query` 的空主族 + `FallbackKey(Hani, zh-CN)` 可解析平台中文默认族 `Noto Sans CJK SC`，`FontInfo::index() = 2` 指向 TTC 的 SC face。生产 `xy-text` 现在 `system_fonts:false` 所以 0 系统字体——Phase 3 必须由平台层提供默认字体解析，不能在无法解析时静默失败。
- 逻辑 ID 注册：`FontInfoOverride { family_name: Some("builtin:source-han-serif-cn") }` 对 `FontCollection::register_fonts` 生效；Spike 用仓库 `XingYueSerif.otf`/`XingYueTestSans.otf` 作为 stand-in 验证，**三款真实按需字体文件不在本地，未实测其字形/SHA-256/许可**（Phase 3 下载管理负责）。
- 导入：以 `imported:<sha256 前 16 hex>` 逻辑 ID 注册 `.otf` 成功；非法 64 字节返回 0 家族不 panic → 平台层仍需在注册前校验扩展名/大小/解析结果并对用户报错。
- 回退链：受限集合 `system_fonts:false` 只注册主字体 + `system-default`，`FontFamily = [主字体, "system-default"]` 实现逐字形回退；Parley 的脚本回退族来自集合内 fallback map，此集合无系统扫描所以不会偷偷使用其它系统字体。缺字（两字体均无）落到主字体 glyph id 0（可检测），不会静默变空白或回退到第三字体。
- 渲染：`PageRenderer` 目前单 `FontData`、`PageScene::Line` 无字体 ID。Parley 多字体 run（如 `星阅Ω`）会产生不同 `run.font().data`；Phase 5 需要 `PageScene` 携带字体/face 标识，`PageRenderer` 持有多个 `FontData` 并按行选择。`vello_cpu 0.5.0` 的 `glyph_run(resources, &font_data)` 支持传入不同字体数据，属于桥接改造而非引擎阻塞。

### 2.5 缓存键现状与 `get_or_render` 语义

- 实测 `PageCacheKey` 仅 `{scene_hash, theme_hash, page}`；纸张/深色主题键与像素均不同；缓存第二次调用未再执行渲染闭包（命中）。
- 缺口：**无 DPR、无字体族/face/SHA-256、无回退链指纹、无繁简模式/OpenCC 版本**——Phase 5 必须扩展键，否则换字体/换回退链/开繁简转换后可能复用旧页图；DPR 变化也需使页图与缓存失效。
- 注意 `PageCache::get_or_render` 在首帧渲染并插入后也返回 `CachedFrame::Cached`（Spike 实测首调 `is_cached()==true`）；若 UI 用它判断命中会误报，应以渲染闭包是否被调用或另记命中计数为准。

### 2.6 OpenCC 与偏移映射

- `ferrous-opencc` 默认启用 `s2t-conversion`/`t2s-conversion`，使用内置 `s2t.json`（`STPhrases` + `STCharacters`）与 `t2s.json`（`TSPhrases` + `TSCharacters`）；静态审计这些词典全部条目键/值字符数相等，因此**段落内字符偏移可按 1:1 恒等映射**；跨段落用段落起始偏移表拼接（段落起点精确）。
- `ferrous_opencc::OpenCC::convert(&str) -> String` 只返回整段字符串，不提供逐字符偏移；Spike 的 `OffsetMap` 在等长段落走恒等，在非等长段落（为 `s2twp` 等未来配置预留）走 `round(src * dst_chars / src_chars)` 最近字符回退并 clamp；单测覆盖恒等与 4→5 比例映射边界。
- 性能：release 20 万字符 s2t 约 19.5ms / t2s 约 13.9ms；3000 字章节估算 s2t 0.29ms / t2s 0.21ms（不含缓存查找/分段容器开销）；远低于排版与渲染耗时，可纳入章节加载同步阶段或按段惰性转换。
- 不写回原文：显示文本只进入排版输入；进度/书签/目录保持原文偏移；缓存键区分 `script_mode`/`script_convert`/OpenCC 版本。

---

## 3. 产物与验证记录

| 产物 | 说明 |
|---|---|
| `spikes/p015-typography/Cargo.toml`、`src/main.rs` | Phase 2 独立 Spike（workspace 新成员 `p015-typography`）；含 2 个单测（`OffsetMap` 恒等/比例回退、禁则字符集） |
| `Cargo.toml` / `Cargo.lock` | 根 workspace 加入 `spikes/p015-typography`；新增 `ferrous-opencc 0.4.0`（仅 Spike 依赖），生产 crate 依赖与代码未改 |
| `docs/test/evidence/typography-plan015/p015_phase2_spike_20261226.json` | 完整结构化结果（7 项实验原始数据、宽度扫描、overflow-wrap 对比、字体覆盖矩阵、选区几何、缓存键、性能） |
| `docs/test/evidence/typography-plan015/p015_phase2_spike_20261226.txt` | release 运行 stdout 摘要 |

验证命令与结果（2026-12-26，Linux）：

- `cargo test -p p015-typography` → **2 passed / 0 failed**（debug）。
- `cargo build --release -p p015-typography` → 成功；`cargo run --release -- --out ...` → 正常退出并写出证据；启用 `complex-scripts` 后无 ICU4X 告警。
- `python3 tools/engine_gate.py --json` → **members 22（新增 p015-typography）、errors 0、warnings 0**；既有 engine crate 文件数/行数无变化。
- `cargo fmt -p p015-typography` 已格式化；未触碰主工作区并行 UI WIP。

> 说明：Spike 只验证能力与机制，不改生产主流程、不改 `xy-text`/`xy-render` 默认行为；三款按需字体真实文件、Windows/Android 系统字体解析与真机渲染性能留待 Phase 3/6 及真机验收。
