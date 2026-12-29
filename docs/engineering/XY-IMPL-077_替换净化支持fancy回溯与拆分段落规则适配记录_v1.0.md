# XY-IMPL-077：替换净化支持 fancy 回溯与「拆分🔻段落」规则适配记录 v1.0

- 日期：2026-12-30
- 范围：`xy-reader-store` 替换净化校验与执行；规则 #20「拆分🔻段落」适配
- 状态：已实现并通过定向测试；未运行真实书库全量章节语料回归

## 背景

规则 #20「拆分🔻段落」原正则（1054 字符）大量使用 lookahead/lookbehind，其中 lookbehind 含 `{0,9}`、`{2,49}`、`{1,36}` 等有界变长量词。星阅替换净化原本只用 Rust `regex`，因不支持 lookaround 被保存校验拒绝；`fancy_regex` 也只支持定长 lookbehind，直接编译报 `Look-behind assertion without constant size`。

## 改动

1. `crates/xy-reader-store/src/reader/replace_filter.rs`：替换规则编译改为先 `regex`、失败后回退 `fancy_regex`（回溯预算 1,000,000）；运行期 fancy 预算超限/引擎错误整条跳过并计入无效规则告警；scope/exclude 同步走同一编译封装。
2. `crates/xy-reader-store/src/source/repository/rule_repository.rs`：保存校验与执行口径一致，`regex` 失败后允许可编译的 `fancy_regex`；仍拒绝无法编译的变长 lookbehind 原规则。
3. `crates/xy-reader-app/tests/r_split_paragraph_rule.rs` + `tests/fixtures/rule20_split_paragraph.txt`：将规则 #20 中每处有界变长 lookbehind 展开为等价定长 lookbehind 分支（正向后行取并集、负向后行取交集，内部不同宽分支展开），替换仍为 `$0` + 换行；验证保存/执行/分段结果。
4. 适配规则文件另存项目交付：`拆分段落_星阅适配版.txt`（12342 字符）。

## 等价性验证

- 以 Python `regex`（Unicode `\w`、支持变长 lookbehind）执行原 1054 字符规则作为参照；
- 适配版在 `fancy_regex` 下对 15 条人工样本与 300 条随机混合文本的匹配位置（字节区间）逐条一致（300/300，无预算错误）；
- 应用层测试验证示例正文分段结果与参照一致（2 项通过）。

## 边界

- 适配版必须使用 `$0` 加真实换行作为替换文本；仅有 `$0` 不会产生分段。
- `fancy_regex` 为回溯引擎，已设 1,000,000 步预算；超限时规则跳过并给出无效规则提示，不阻塞章节加载。
- 适配版 12,342 字符，首次编译耗时高于线性规则，但会按规则集合缓存编译结果；未在真实长章节全量语料上做性能基准。
- 原 1054 字符规则仍不能直接保存，必须使用适配版（或后续实现自动展开）。
