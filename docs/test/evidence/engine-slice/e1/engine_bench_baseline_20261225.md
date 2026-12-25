# E1 引擎基准基线（旧引擎 `xy-rule`，`e1-legacy`）

> 日期：2026-12-25｜归属：`XY-PLAN-014` E1（`XY-SPEC-005 v0.2 §6`）；机器可读：`docs/test/evidence/engine-slice/e1/engine_bench_baseline_e1-legacy.json`

## 环境与命令

- 环境：Linux 6.6.95（x86_64），rustc 1.100.1，criterion 0.5（`default-features=false`，`cargo_bench_support`）
- 命令：`cargo bench --manifest-path tools/engine-bench/Cargo.toml -- --save-baseline e1-legacy`
- 基准代码：`tools/engine-bench/benches/engine_baseline.rs`；输入为合成列表页（200 项）、正文页（120 段）、JSON（200 项），**不含真实书源/正文/用户数据**
- 旧引擎钩子未安装（不测 JS；JS 归 E3 / S-1/S-2）

## 旧引擎基线（中位数，bootstrap 95% CI）

| 基准（`rule_eval/legacy/*`） | 中位数 | 95% CI | 说明 |
|---|---:|---|---|
| `rule_eval_legacy/json_list_200_items` | 181.19 µs | 180.77–181.52 µs | `@json:$.items[*]` 列表 + `$.title` 字段（200 项） |
| `rule_eval_legacy/static_content_extract_120_paras` | 219.15 µs | 217.65–220.86 µs | `eval_string(id.chapter@tag.p@text)` 120 段正文抽取 |
| `rule_eval_legacy/static_content_replace_chain` | 223.19 µs | 221.55–224.48 µs | 正文抽取 + `##` 替换链（`###` 字面量） |
| `rule_eval_legacy/static_css_field_list_200` | 12755.57 µs | 12714.49–12834.14 µs | `eval_string(class.book-item@tag.a@text)` 全列表字段（重复解析基线） |
| `rule_eval_legacy/static_css_field_on_list_item` | 66.00 µs | 65.35–66.60 µs | 单列表项上 `eval_field(tag.a@href)` |
| `rule_eval_legacy/static_css_list_200_items` | 989.16 µs | 986.48–996.23 µs | `eval_list(tag.li)` 200 项列表定位 |
| `rule_eval_legacy/template_basic` | 2.76 µs | 2.75–2.79 µs | `{{id.chapter@tag.h1@text}} / {{tag.p.0@text}}` 模板 |

## 口径与用途

- 本表是 **E1 旧引擎基线**，用于 E2 起在同一 benchmark 名与同一输入下对照 `xy-reader-rule`（G0 性能维度：不劣于旧引擎基线，`XY-PLAN-014 §7`）；
- E1 不设通过/失败阈值，只固化「当前值」；任何“已达标”表述须等 E2/E5 对照结果；
- 重跑会覆盖 `tools/engine-bench/target/criterion/**`（已 gitignore），基线数值变化需更新本文件并在 `XY-IMPL-033` 记录；
- 观察：`static_css_field_list_200`（12.76 ms）显著高于 `static_css_list_200_items`（0.99 ms），为旧引擎对列表字段重复全量解析的现状基线，E2 应显著下降。
