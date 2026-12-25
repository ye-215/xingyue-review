# engine-slice-200：1.0 前引擎切片 200 源受控夹具

> 归属：`XY-PLAN-014 v1.0` E1（`XY-SPEC-005 v0.2 §6`）；生成器：`tools/engine_fixture.py`；清单：`manifest.json`。

## 1. 它是什么

从本地语料 `corpus/private/unique.json`（4458 条去重书源，**已 `.gitignore`、不入库**）按固定 seed `20261225` 确定性抽出的 **200 条夹具清单**，用于：

- E2 起「旧引擎 vs 新 `xy-reader-rule`」双快照差分；
- E3/E5 的 `@js:`/`java.ajax`/`put-get`/WebView 边界回归；
- `XY-PLAN-009` R-1 真实书源验收集共用（同 200 条、同 hash 反查）。

## 2. 脱敏口径（受控）

`manifest.json` **只保存**：`index`、`id`（`ES-0001`～`ES-0200`）、`corpus_index`、`hash`（书源 JSON 规范化后的 `sha256`）、`name`、`host`（仅域名，不含路径/查询串）、静态特征（布尔/计数/字段名）、边界标记、入选原因。

**不保存**：规则正文、JS 片段、URL 路径与查询串、Cookie/Token、登录数据、响应内容。书源正文只留在本地 `corpus/private/unique.json`，回放时按 `hash` 反查（`manifest.json.verify.match_rule`）。

## 3. 抽样方法（`tools/engine_fixture.py`）

1. **必含**：`jsLib` 非空（1 条）、全部主标签 `WEBVIEW`（7 条）、全部主标签 `JSON`（3 条，语料中按主标签计仅 3 条）；
2. **分层配额**（主标签，最高依赖层优先：`LOGIN > WEBVIEW > ENCODING > JSON > JS > STATIC`）：`STATIC 60 / JS 70 / JSON 7 / ENCODING 30 / WEBVIEW 7 / LOGIN 26`；某层不足由剩余池补齐（实际入选：`STATIC 60 / JS 71 / JSON 3 / ENCODING 31 / WEBVIEW 7 / LOGIN 28`）；
3. **JS 层优先纳入 B-1 边界源**（`@js:` 后 200 字符内出现 `##` 或 `||` 的近似扫描）；
4. 层内顺序 = `sha256("<seed>:<hash>")` 升序（不依赖 Python `random`，跨机器可复现）；
5. 校验：`python3 tools/engine_fixture.py --check`（重算对比，CI 用；语料缺失时退出码 2）。

> 说明：本夹具的**主标签**与 S0 `20261222-200` 的**分层表（可重叠）**不是同一口径，数字不可直接对照；本清单只承诺可复现与可反查。B-1 近似扫描命中 480 / 4458（127 条入选），与 `XY-PLAN-013 §3.1` 的静态口径（333 源 / 7.5%）为不同扫描器，二者均作边界回归记号，不互相覆盖。

## 4. 选中结构（2026-12-25 生成）

- 总数：200 / 4458；`has_js` 137（68.5%）；`cookie_jar` 48（24.0%）；`needs_login` 28；`uses_webview` 7（3.5%）；`js_lib` 1；`boundary_b1` 127；`concurrent_rate_nonempty` 0；
- 边界标记：`B-1`（词法器分隔符）= 127；`B-8`（WebView 选项/API，1.0 应返回 `Unsupported`）= 7（与 `XY-COMPAT-001 v0.5 §12.4` B-1～B-10 对应）。

## 5. 更新规则

- 修改 `tools/engine_fixture.py` 的 seed/配额/特征口径 → 重新生成并提交 `manifest.json` 与本 README 的 §4；
- 不提交任何书源正文；`docs/compat/engine-slice-200/` 下只允许出现本 README 与 `manifest.json`（以及后续脱敏差分摘要）。