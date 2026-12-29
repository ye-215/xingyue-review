# XY-IMPL-077：替换净化支持 fancy 回溯与「拆分🔻段落」规则适配记录 v1.0

- 日期：2026-12-30
- 范围：`xy-reader-store` 替换净化校验与执行；规则 #20「拆分🔻段落」适配
- 提交：`cadcdc9 feat(store): 替换净化支持 fancy 回溯并适配拆分段落规则`（分支 `task/windows-build-plan026-20261230`）
- 状态：已实现并通过定向测试、两包全量测试、格式与文档闸门；未运行真实书库全量章节语料回归

## 背景

规则 #20「拆分🔻段落」原正则（1054 字符）大量使用 lookahead/lookbehind，其中 lookbehind 含 `{0,9}`、`{2,49}`、`{1,36}` 等有界变长量词。星阅替换净化原本只用 Rust `regex`，因不支持 lookaround 被保存校验拒绝；`fancy_regex` 也只支持定长 lookbehind，直接编译报 `Look-behind assertion without constant size`。

## 代码改动与位置

### 1. 替换净化执行层

文件：`crates/xy-reader-store/src/reader/replace_filter.rs`

| 位置（行号） | 内容 | 作用 |
| --- | --- | --- |
| L19 | `FANCY_BACKTRACK_LIMIT = 1_000_000` | 限制 `fancy_regex` 回溯步数，避免复杂规则拖垮章节加载 |
| L22–L63 | `CompiledPattern`（含 `compile`、`is_match`、`replace_all`） | 规则编译封装：先 `Regex::new`（线性引擎）；失败再 `fancy_regex::RegexBuilder::with_backtrack_limit(1_000_000).build()`；替换走 `try_replacen`，回溯预算超限/引擎错误返回 `Err` |
| L65–L69 | `CompiledRule` 字段改为 `Option<CompiledPattern>` | 主规则、作用范围 `scope`、排除范围 `exclude` 统一走双引擎编译 |
| L116–L128 | `compile_non_empty`、`compile_scope` | 由直接 `Regex::new` 改为 `CompiledPattern::compile` |
| L205–L225 | `apply_replace_rules` 中的标题/正文应用 | 先算 `next_title`、`next_text`，任一返回错误则整条规则跳过、保留应用前文本，并 `invalid_rules += 1`；不阻塞章节加载 |

依赖变更：
- `crates/xy-reader-store/Cargo.toml` L14：新增 `fancy-regex = "0.16"`。
- `Cargo.lock` L693 起：锁定 `fancy-regex` 及其依赖。

### 2. 规则保存校验层

文件：`crates/xy-reader-store/src/source/repository/rule_repository.rs`

| 位置（行号） | 内容 | 作用 |
| --- | --- | --- |
| L71–L85 | `validate_replace_patterns` | 主正则、包含范围、排除范围均调用统一校验 |
| L88–L108 | `validate_replace_regex` | 先尝试 `Regex::new`；失败后尝试 `fancy_regex`（1,000,000 步预算）；两者都失败返回 `ReadingError::InvalidInput`，提示「{label}无法编译」 |

口径：可被 `fancy_regex` 编译的固定 lookbehind/回溯类规则允许保存；仍含变长 lookbehind 的原规则继续拒绝保存。

### 3. 规则适配与回归测试

| 文件 | 内容 |
| --- | --- |
| `crates/xy-reader-app/tests/fixtures/rule20_split_paragraph.txt` | 规则 #20 适配版正则，12,342 字符；将原规则中每处有界变长 lookbehind 展开为等价定长 lookbehind 分支（正向后行取并集、负向后行取交集，内部不同宽分支展开） |
| `crates/xy-reader-app/tests/r_split_paragraph_rule.rs` L9–L27 | 读取夹具，构造规则 `replacement = "$0\n"`、仅作用正文 |
| `crates/xy-reader-app/tests/r_split_paragraph_rule.rs` L29–L44 | `fancy_split_paragraph_rule_saves_and_applies_same_as_original`：保存规则、打开章节，断言分段输出与参照完全一致 |
| `crates/xy-reader-app/tests/r_split_paragraph_rule.rs` L46–L55 | `variable_lookbehind_rule_still_rejected_without_expansion`：确认未展开的变长 lookbehind 片段仍被保存校验拒绝 |
| 项目交付副本 | `拆分段落_星阅适配版.txt`（12,342 字符，与测试夹具同内容） |

### 4. 文档

- 新增本记录 `docs/engineering/XY-IMPL-077_替换净化支持fancy回溯与拆分段落规则适配记录_v1.0.md`。
- `00-项目文档总索引.md` 顶部记录 v5.82 条目。

## 测试过程

### 1. 规则等价性差分

1. 用 Python `regex 2026.12.31` 编译并执行原 1054 字符规则（Unicode `\w`、支持变长 lookbehind），作为行为参照。
2. 用脚本将每个有界变长 lookbehind 展开为等价定长 lookbehind 分支，经过 7 轮展开得到 12,342 字符适配版。
3. 用 Rust `fancy_regex 0.16.2` 编译适配版，对照 Python 参照执行：
   - 15 条人工构造样本；
   - 300 条随机混合文本（含中文、标点、引号、括号、列表、换行等）。
4. 逐条比较匹配的字节区间，确认无预算超限或引擎错误。

### 2. 定向回归测试

```bash
cargo test -p xy-reader-app --test r_split_paragraph_rule --offline -- --nocapture
cargo test -p xy-reader-app --test i_rule_application --test h_rules --offline
```

### 3. 两包全量测试

```bash
CARGO_BUILD_JOBS=1 cargo test -p xy-reader-store -p xy-reader-app --offline
```

### 4. 格式与文档闸门

```bash
cargo fmt --all -- --check
python3 tools/engine_gate.py
python3 tools/ui_gate.py
```

## 测试结果

| 项目 | 结果 |
| --- | --- |
| 等价性差分（人工样本） | 15/15 匹配位置一致 |
| 等价性差分（随机文本） | 300/300 匹配位置一致，无预算错误 |
| `r_split_paragraph_rule` | 2 passed, 0 failed（4.91s） |
| `i_rule_application` | 4 passed, 0 failed（0.56s） |
| `h_rules` | 4 passed, 0 failed（0.54s） |
| `xy-reader-store` + `xy-reader-app` 全量测试 | 43 个测试结果块全部 ok，合计 211 passed, 0 failed，退出码 0 |
| `cargo fmt --all -- --check` | 通过 |
| `tools/engine_gate.py` | `errors=0 warnings=0` |
| `tools/ui_gate.py` | `app.slint=759 行；errors=0 warnings=0` |
| 编译告警 | 定向测试构建仅有测试 support 的 `dead_code` 警告（`fetches`），无错误 |

性能参考（非正式基准）：24,240 字符合成文本在 debug 构建执行适配版得到 959 个匹配，耗时约 1,176 ms；该数据仅用于评估回溯引擎风险，不代表 release 或真实章节表现。

## 边界

- 适配版必须使用 `$0` 加真实换行作为替换文本；仅有 `$0` 不会产生分段。
- `fancy_regex` 为回溯引擎，已设 1,000,000 步预算；超限时规则跳过并给出无效规则提示，不阻塞章节加载。
- 适配版 12,342 字符，首次编译耗时高于线性规则，但会按规则集合缓存编译结果；未在真实长章节全量语料上做性能基准。
- 原 1054 字符规则仍不能直接保存，必须使用适配版（或后续实现自动展开）。
- 未执行桌面 GUI 手工验证与真实书库全量章节回归。

## 桌面端 GUI 实测补记（2026-12-30）

- `linux-build #7`（commit `1af1843`）release 二进制在 Xvfb 下完成 GUI 实测：规则中心可保存 12,342 字符适配版（fancy 回溯引擎校验通过），阅读页应用后正文实际分段；但替换输入框原为单行 `LineEdit`，粘贴 `$0
` 会被存成 `$0 `（hex `243020`），导致不换行。
- 修复 `apps/reader-desktop/ui/pages/RulePage.slint` 替换输入为多行 `TextEdit`（`31cf5b2`），标签注明支持多行、换行按真实换行保存；`linux-build #8` 编译成功。
- `build-linux-008` 复测：从规则中心界面粘贴 12,342 字符正则与 `$0` + 真实换行，保存后数据库 `replace_rules.replacement` 为 `24300A`（`$0\n`）；打开示例书正文即拆成独立段落（“第 1 段：…恢复。”后另起段“进度只保存章节定位和字符偏移，不保存页码。”），截图见 `XY-IMPL-075 §6.3`。
- 规则修改后若章节已缓存，需点阅读菜单「替换净化」重载缓存章节；重新打开书籍时首次加载即生效。
