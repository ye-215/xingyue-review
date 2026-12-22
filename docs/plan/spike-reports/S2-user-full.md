# XY-SPIKE-S2-USER-FULL · 用户书源库全量可达源实测（补缺口后）

- 日期：2026-12-22
- 输入：用户 `bookSource.json`（709 条；排除成人/非文本等后 694 条，入库前已过滤）。
- 方法：先抽检 80 条，再对剩余 582 条预检（低强度、不绕风控）；两次预检共覆盖 662 条，其中 OK 331 + HOME_ONLY 68 = **399 条可达**，全部跑 harness 四环节。快跑档：`S2_KEYS=剑来,诛仙`、`S2_FAST=1`、`S2_HTTP_ATTEMPTS=1`、`--timeout 5/6`，通过率为下限。

## 1. 本轮补齐的规则/JS 缺口

| 缺口 | 实现 |
|---|---|
| `org.jsoup.Jsoup.parse(html, base)` | 宿主桥：`select/size/get/first/text/attr(abs:...)` 最小实现，支持 `[href^=/novel]` 未加引号属性值规范化 |
| CSS 索引区间 `sel[0:4]` / `sel[-1:-3]` | `html_dom` 新增区间后缀解析 |
| 正则列表规则 `:regex`（如 `:p_(\d+)::after{content:'([^']+)'}`） | `eval_list` 新增正则列表项（捕获组 `$0/$1/...`），字段规则支持 `$1`、`$1.html` 引用 |
| `{{cookie.removeCookie(...)}}` 渲染为 `null` | 模板求值 null/undefined 统一转空串 |
| `js:` 前缀、列表中段 `selector<js>...</js>`、`Array.toArray/size/get`、`java.net.URLEncoder`、`java.util.ArrayList`、`Packages.org` | PRELUDE/规则引擎补齐 |
| 未加引号属性选择器 `table[width=100%]` 等 | HTML 规则与 jsoup 路径统一规范化引号 |

修复验证：SRC（用户库）USR-0007、USR-0010 由 PARTIAL/FAIL 变为 PASS；USR-0013 搜索阶段通过；USR-0032 搜索通过（详情 404 为站点侧）。

## 2. 全量可达源结果（399 条，补缺口后）

| 分层 | 可达 | PASS | PARTIAL | FAIL | PASS 率 |
|---|---|---|---|---|---|
| JS | 211 | 49 | 57 | 105 | 23% |
| STATIC | 137 | 39 | 18 | 80 | 28% |
| ENCODING | 51 | 18 | 5 | 28 | 35% |
| **合计** | **399** | **106** | **80** | **213** | **26.6%** |

- 预检（662 条已检）：OK 331 / HOME_ONLY 68 / BLOCKED / DEAD 占约 4 成。
- 完整通过 106 条，另有 80 条 PARTIAL（多数只差正文或目录一步）。

## 3. 非 PASS 失败归因（293 条）

| 类别 | 数量 |
|---|---|
| 搜索无结果/选择器未命中（200 有页面） | 83 |
| 网络/TLS/超时 | 76 |
| 规则/引擎缺口 | 40 |
| 404 | 32 |
| 目录未解析 | 27 |
| 503 上游 | 18 |
| 正文过短 | 10 |
| 403 拒绝 | 4 |
| 其他（无搜索 URL、XPath 等） | 3 |

### 仍存在的规则/JS 缺口（样本）

- JS 变量/方法未定义：`QDSign`、`urlUserFavorite`、`urlSearchNovel`、`zzPost`、`jsLib` 公共脚本未注入；
- `Packages.org.jsoup` 仍有一例走 `Packages` 路径未命中；`org.jsoup` 的 `select` 伪类 `:matches(...)` 与 `li!-1` 单索引排除在部分规则路径仍报 CSS 解析错误；
- `java.util.ArrayList` 之外的 Java 容器（如 `java.util.HashMap`）未覆盖；`java.t2s` 仍未实现；
- 规则前缀 `@css:` 与多段 `@` 组合、`+dl` 相对选择器、`xpath //*[@class=...]` 仍未支持；
- 6 条命中 `js_template_expr`（模板 JS 表达式求值失败）。

## 4. 结论

- 用户库经补缺口后，可达源完整通过率约 **27%**（106/399），较补丁前首轮 50 源（13/50，26%）持平但样本扩大到 8 倍，数据更稳。
- 用户库可达率约 60%（399/662），失败大头已不是引擎而是站点侧（搜索无结果 83、网络 76、404/503 50）。
- 剩余 40 条规则/引擎缺口集中在 `jsLib` 注入、`java.*` 容器、CSS 伪类/XPath，适合作为退路 B 下一轮补强清单。

---

## 5. 第二轮补强与复测（v2，2026-12-22）

### 5.1 本轮补强

- **`jsLib` 注入**：书源 `jsLib` 公共脚本在 PRELUDE 之后、规则脚本之前加载。
- **`{{@rule}}` / `{{@@rule}}` 模板子规则**：`{{...}}` 内以 `@`/`@@` 开头的表达式按 Legado 规则在当前项求值（此前误按 JS 表达式处理，导致 7 条 `js_template_expr`）。
- **CSS 多索引排除支持负索引**：`li!-1` 等；`:matches(regex)` 文本/链接正则过滤；`+dl` 等相对选择器前缀归一化。
- **`java.util.HashMap`**、`Packages.org.jsoup` 桥接补齐。

定点验证：USR-0050、USR-0176、USR-0322、USR-0367 由 PARTIAL 转为 PASS；USR-0331 仍 PARTIAL（其他原因）；`js_template_expr` 命中清零。

### 5.2 399 可达源复测结果

| 分层 | 可达 | PASS | PARTIAL | FAIL | PASS 率 |
|---|---|---|---|---|---|
| JS | 211 | 50 | 61 | 100 | 24% |
| STATIC | 137 | 38 | 16 | 83 | 28% |
| ENCODING | 51 | 20 | 5 | 26 | 39% |
| **合计** | **399** | **108** | **82** | **209** | **27.1%** |

- 非 PASS 归因：搜索无结果/选择器未命中 85、网络/TLS/超时 75、规则/引擎缺口 36、目录未解析 34、404 30、正文过短 12、503 12、403 4、其他 3。
- 仍存在的 `missing_apis`：`java.t2s` 3、`java.tripleDESEncodeBase64Str` 2、`java.webview_verification_code` 1。规则缺口余项主要为 XPath、`@css:` 组合、`jsLib` 内自定义方法与少量 CSS 扩展。

---

## 6. 第三轮补强与复测（v3，2026-12-22）

### 6.1 本轮补强

- **简繁转换**：内嵌 2607 对简→繁 + 4048 反查表，实现 `java.t2s` / `java.s2t`（不再报 unsupported）。
- **旧式加解密补全**：`tripleDESEncodeBase64Str` / `tripleDESDecodeStr` / `tripleDESEncodeArgsBase64Str` / `tripleDESDecodeArgsBase64Str`、`desEncodeToString` / `desEncodeToBase64String` / `desDecodeToString` / `desBase64DecodeToString`、`aesEncodeToBase64String` / `aesEncodeToString` / `aesEncodeArgsBase64Str`（3DES/DES CBC&ECB PKCS7/NoPadding）。
- **XPath 子集**：支持 `//tag[@attr="v"]`、`/child`、`[tag]`、`[-1]`、`following-sibling::tag`（用于目录/书列表规则）。
- **规则与 JS 细节**：列表中段/尾部 `selector@js:code`、`&&` 多规则拼接、结果数组包装为可 `.text()/.select()/.attr()` 的 jsoup 风格对象；`java.android.text.TextUtils`、`java.lang`/`java.util` 补充。
- **CSS 归一化**：所有 HTML 选择器统一处理未加引号属性值（`table[width=100%]`）、前缀 `+`/`-`/`>`/`~` 相对选择器；`:matches(...)` 过滤已生效。

### 6.2 399 可达源复测（v3）

| 分层 | 可达 | PASS | PARTIAL | FAIL | PASS 率 |
|---|---|---|---|---|---|
| JS | 211 | 52 | 55 | 104 | 25% |
| STATIC | 137 | 40 | 18 | 79 | 29% |
| ENCODING | 51 | 17 | 8 | 26 | 33% |
| **合计** | **399** | **109** | **81** | **209** | **27.3%** |

- `missing_apis` 仅剩 WebView C 档：`java.webview_verification_code` 1、`java.webview_load` 1（需 Android WebView 通道，本环境不可实现）。
- 剩余非 PASS 中规则/引擎类错误已大幅减少，主要为站点侧（搜索无结果/网络/404/503）与少量 JS 语法不兼容（`Unexpected end of input`、个别 `not a function`）。
- 结论：A/B 档宿主 API 缺口已基本清零；后续若要继续提升，重点转向 WebView 通道与站侧复核。
