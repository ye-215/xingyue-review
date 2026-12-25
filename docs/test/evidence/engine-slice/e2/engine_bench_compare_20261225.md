# E2 引擎基准对照（新引擎 `xy-reader-rule` vs E1 旧引擎基线）

> 日期：2026-12-25｜归属：`XY-PLAN-014` E2（`XY-SPEC-005 v0.2 §6` / `XY-PLAN-014 §7`）｜机器可读：`docs/test/evidence/engine-slice/e2/engine_bench_compare_20261225.json`

## 环境与命令

- 环境：Linux x86_64，rustc `1.100.1 (20ddd0171 2026-11-25)`，criterion 0.5
- 命令：`cargo bench --manifest-path tools/engine-bench/Cargo.toml -- new`
- 口径：与 E1 旧引擎基线同名、同合成输入；旧基线见 `docs/test/evidence/engine-slice/e1/engine_bench_baseline_20261225.md`。
- 说明：本表全部是合成数据，不含真实书源/正文/用户数据。

## 单页/列表抽取对照（中位数与 95% CI）

| 基准 | 旧引擎中位数 | 新引擎中位数 | 新引擎 95% CI | 速度比（旧/新） |
|---|---:|---:|---|---:|
| `json/list_200_items` | 181.19 µs | 176.66 µs | 175.47 µs–178.32 µs | 1.03× |
| `static/content_extract_120_paras` | 219.15 µs | 93.32 µs | 92.82 µs–93.88 µs | 2.35× |
| `static/content_replace_chain` | 223.19 µs | 92.95 µs | 92.61 µs–93.36 µs | 2.4× |
| `static/css_field_list_200` | 12755.57 µs | 819.85 µs | 815.75 µs–824.49 µs | 15.56× |
| `static/css_field_on_list_item` | 66.00 µs | 9.620 µs | 9.547 µs–9.712 µs | 6.86× |
| `static/css_list_200_items` | 989.16 µs | 898.74 µs | 893.70 µs–904.75 µs | 1.1× |
| `template/basic` | 2.760 µs | 377 ns | 377 ns–378 ns | 7.32× |

## 编译基准（E2 新增，无旧引擎同口径）

| 基准（`rule_compile/new/*`） | 中位数 | 95% CI |
|---|---:|---|
| `uncached_rule` | 7.120 µs | 7.087 µs–7.164 µs |
| `cache_hit` | 116 ns | 114 ns–117 ns |

## 结论与注意

- 7 项 `rule_eval/new/*` 全部不劣于 E1 旧引擎基线：`static_css_field_list_200` 约 **15.6×**、`static_css_field_on_list_item` 约 **6.9×**、正文抽取/替换链约 **2.35×**、`json_list_200_items` 约 **1.03×**、`static_css_list_200_items` 约 **1.10×**、`template_basic` 约 **7.3×**。
- `template_basic` 的旧基线（2.76 µs）实际走旧引擎模板失败/空路径；E2 修复模板 `@@`/JS 上下文后新引擎仍显著更快（0.377 µs），不能再把旧值当作有效正确输出性能。
- 基准仅覆盖静态规则求值/编译；JS 求值性能与 200 源端到端性能归 E3/E5。
