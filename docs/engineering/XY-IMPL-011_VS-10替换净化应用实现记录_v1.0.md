# XY-IMPL-011：VS-10「替换净化应用」实现记录 v1.0

> 依据：`XY-SPEC-007` v2.0 §4.2 / §6、`XY-SPEC-006` v1.0 §`replace_rules`、`XY-ARCH-005` v1.1 §4.1 / §8.1、`XY-ARCH-007` v1.1、`XY-ENG-001` v1.0、`XY-IMPL-010`。
> 范围：新基线 `crates/xy-reader-*` 与 `apps/reader-slice`；不触碰旧 `apps/android`、旧 `xy-storage`。

## 1. 本切片范围

VS-10 收窄为「替换净化应用」，把 VS-09 已管理的替换规则接入阅读加载链路：

- 加载章节时读取已启用的替换净化规则，按 `sort_order` 顺序作用到章节标题与正文的展示副本；
- 支持字面量替换、正则替换（含 `$1` 捕获替换）、空替换删除；支持标题/正文作用范围、包含范围/排除范围（按章节标题正则匹配）、启停；
- 保存规则时校验正则、包含范围、排除范围可编译；运行期遇到历史/外部坏正则跳过该规则，不影响章节可读性；
- 原始正文缓存不改写：规则增删改停后重新打开章节即按当前规则重算；清缓存后同样从原文重算；
- TXT 目录规则应用挪到 VS-13 本地导入；词典规则待选词查询入口确定后再做。

## 2. 分层落位

| 层 | 新增/修改 |
|---|---|
| Core | `reader/ports/chapter_text_filter_port.rs`（`ChapterTextFilterPort` / `FilteredChapterText`）；`reader/usecases/load_chapter.rs` 增加可选文字过滤端口与 `with_text_filter`，在内容读取后、偏移 clamp 与排版前应用；`Chapter` 展示标题取过滤结果。 |
| Data | 新增 `reader/replace_filter.rs`（`ReplaceRuleTextFilter` 实现 `ChapterTextFilterPort`），读取 `RuleStore` 已启用替换规则并顺序执行；`DefaultRuleRepository` 保存替换规则前校验正则/包含范围/排除范围。 |
| Platform | 无新增表与迁移；沿用 `replace_rules` 表与现有 `RuleStore` 查询。 |
| Feature | 无新增 Feature；`ReaderFeature` 仍通过 `LoadChapter` 加载章节，自动获得过滤后的标题与正文。 |
| Host | `bootstrap.rs` 组装 `ReplaceRuleTextFilter` 并注入 `LoadChapter`。 |
| UI | 无新增页面；阅读页在规则修改后重新打开章节即可看到替换结果。 |

## 3. 行为与不变量

- 规则按 `sort_order ASC, updated_at DESC, name ASC` 生效，停用规则不参与；
- 正则模式使用 Rust `regex` 线性时间引擎，避免回溯型灾难性正则；`timeout_ms` 字段保留为规则元数据，当前不另设计时器；
- 包含范围/排除范围按章节标题判断：包含范围非空且不匹配，或排除范围匹配时，整条规则跳过；范围正则无法编译时按不匹配处理；
- 规则结果只存在于本次阅读展示与排版，不写入章节缓存；缓存始终是规范化原文；
- 过滤后字符长度变化时，阅读偏移按过滤后正文长度 clamp，进度仍以 `chapter_id` 为锚点保存；
- 历史数据中的坏正则运行期跳过；新建/编辑时坏正则直接拒绝保存。

## 4. 校验结果

- `cargo test -p xy-reader-core -p xy-reader-platform -p xy-reader-host`：Core 10 + Platform 6 + Host 31（A 1 / B 1 / C 11 / D 1 / E2 4 / P1 3 / VS-08 3 / VS-09 3 / VS-10 4）= **47 passed**；
- 新增 `crates/xy-reader-host/tests/i_rule_application.rs` 覆盖：字面量/正则/删除/标题替换、顺序与缓存即时生效、坏正则跳过、包含/排除范围与停用规则；
- `h_rules.rs` 补充坏正则/坏范围保存拒绝断言；
- `cargo build --manifest-path apps/reader-slice/Cargo.toml`：构建通过。

## 5. 边界与后续

- 替换净化当前作用于阅读章节标题与正文，不含书源搜索/发现字段与订阅文章；
- TXT 目录规则应用随 VS-13 本地导入落地；词典规则应用待查词入口设计；
- 下一步 VS-11 换源 → VS-12 书架管理 → VS-13 本地导入与添加 URL → VS-14 首页补全。

## 后续口径同步（2026-12-28，P5-B1，`XY-PLAN-021 §12`）

- GAP-030/031/032：刷新/重试/手动重净统一从目录原始章节判断作用域；替换规则执行顺序改为 `sort_order ASC, created_at ASC, id ASC`；空 pattern 历史规则运行期跳过并计入无效告警（不膨胀正文）。
- GAP-034：新增 `enabled_rule_count` 端口与 `ReaderFeature::begin_reapply_replace_filter`/`reapply_replace_filter`，阅读菜单“替换净化”由 `bindings/reader_purify.rs` 后台执行并反馈真实规则数。

## 补充注记（2026-12-28）

- P5-C 规则页（GAP-028/029）：编辑器字段全部增加持久可见中文标签/单位与动态启用计数，分类术语统一为“替换净化 / TXT 目录规则 / 字典规则”；原型下拉/重置按钮差异已注记为当前口径/后续完善（`XY-PLAN-021 §13`）。

## 第十批补充（2026-12-28，OBS-022/023）

- **OBS-023**：`DefaultRuleRepository::save_txt_toc_rule` 保存前静态校验章节/卷名正则；编译失败时原始正则错误只写 stderr，UI 返回短中文安全提示「TXT 章节规则/卷名规则正则无法编译，请检查括号与转义」，不入库坏规则；补集成测试。
- **OBS-022**：`timeout_ms` 当前不强制截断正则执行；界面标签与占位明确标注「仅 Legado 兼容保留；当前引擎线性时间不强制截断」，不新增依赖或破坏既定规则模型。
