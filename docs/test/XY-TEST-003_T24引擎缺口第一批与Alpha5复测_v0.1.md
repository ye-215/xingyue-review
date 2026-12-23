# T24 引擎缺口第一批与 Alpha.5 复测报告 v0.1

> 日期：2026-12-23　分支：`main`　样本：`corpus/reports/t21/sample-50.json`（50 源）
> 命令：`python3 tools/t21_smoke.py --cli target/debug/xy-cli --sources corpus/reports/t21/sample-50.json --meta corpus/reports/t21/sample-meta.json --out corpus/reports/t21/final5 --workers 8 --timeout-ms 8000 --detail-attempts 2`

## 1. 本轮修复

1. **发现页 `@js:`/`<js>` 协议**：`resolve_explore_entries` 直接执行 JS 并用 `Json` 序列化返回数组/对象；兼容 `result.push` 收尾脚本；以 `[` 开头但不是合法 JSON 的 JS 字面量经 `JSON.stringify` 规范化。
2. **JS 全局与解析兼容**：补齐 `Parser`、`org.jsoup.parser.Parser.unescapeEntities`、`cache.getFile/putFile`、`log/toast`、`cookie.getCookie`；`JsoupEls` 改为可下标/`for-in` 安全的数组形态，支持 `.size/.get/.first/.text/.attr/.select`。
3. **规则运算符不与 JS 冲突**：纯 `@js:` / `<js>` 规则先整体求值，避免脚本内 `||`、`&&` 被规则引擎切开；字符串规则尾部 `selector@js:` 的 selector 支持 `{{...}}` 模板。
4. **纯数字规则语义**：纯整数（如 `"0"`）视为 `body > *` 的第 N 个节点单项选择，修复 `wordCount:"0"` 阻断详情。
5. **JS 空输入容错**：空内容/空 JSON 导致 `JSON.parse` 类异常时降级为空串/空列表，最终以阶段级「目录为空」错误报告并保留响应摘要；求值器缺失/超时/语法错误仍显式报错。
6. **`@@` 根规则**：支持直接以 `@@` 开头的规则在当前内容上取值（含 JS 内 `java.getString("@@...")`）。

新增/更新离线测试：`crates/xy-source/tests/chains.rs` 增加 4 个 `t24_*` 用例，覆盖 explore JS 协议、Parser 全局、数字 `0` 规则、空 JSON 降级与响应摘要；`cargo test --workspace` 全绿，`cargo test --manifest-path apps/android/Cargo.toml --lib` 全绿。

## 2. 50 源冒烟对比

| 指标 | `final2` 基线 | `final5`（本轮） | 变化 |
|---|---:|---:|---:|
| PASS | 18 | 19 | +1 |
| PARTIAL | 11 | 12 | +1 |
| FAIL | 21 | 19 | -2 |
| 引擎侧归因 | 23 | 21 | -2 |
| 站点侧归因 | 9 | 9 | 0 |
| 网络侧归因 | 0 | 1 | +1 |
| 发现 explore PASS / 配置数 | 20 / 34 | 22 / 34 | +2 |

定点变化：`#030 PO18文学2` 恢复 PASS（`wordCount:"0"`）；`#020 聚合书库` 发现页通过（`JsoupEls` 下标访问）；`#027 星星小说#书源.com` 详情 `lastChapter` 通过（根规则模板）；`#042 格格党网` 搜索阶段通过（`cookie.getCookie`）；`#028 阅读书库（优）` 的 `forEach` 报错消除，但目录 JS 仍触发执行超时。

## 3. 结论与差距

- T24 计划列出的 **5 类修复均已完成并有离线用例**，未新增回归（PASS 净增 1，引擎归因 -2）。
- 但 `/plan` 原 DoD「引擎侧缺口关闭 ≥50%（23 → ≤11）」**未达成**：剩余 21 条中，多数是站点改版/404/503、JS 能力缺口（解构箭头参数、`java.get(...).headers`）以及 17K 等 `@get` 路径规则；转入 T36 第二批逐类处理。
- 站点侧 9 条不混入引擎归因；网络侧 1 条为请求抖动。
