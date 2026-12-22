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

---

## 7. S2 收尾结论（2026-12-22）

> 本节为 S2 正式关单记录；口径以 `XY-PLAN-001 v1.1 §2/§5/§6` 与 `XY-COMPAT-001 v0.3` 为准。

### 7.1 最终判定

| 门槛 | 要求 | 实测 | 判定 |
|---|---|---|---|
| S2-A | 20 源分层：STATIC 5/5、非 WebView 12 源 ≥10/12、WebView ≥1/2、LOGIN 1/1 | 4/5、6/12、0/2、0/1（首轮）；用户库 399 可达源 109 PASS / 81 PARTIAL / 209 FAIL（27.3%） | **未达（硬门槛）** |
| S2-B | A 档 67 项 100%；TOP20 20/20；B 档 ≥80% | TOP20 20/20；A 档余 `createSign` / `createAsymmetricCrypto` / `queryTTF` / `queryBase64TTF` / `replaceFont` 等未实现；B 档解压类未实现；用户库实测 `missing_apis` 仅剩 WebView C 档 2 项 | **未达（硬门槛）** |
| S2-C | 死循环 ≤3s 中断；内存炸弹拒绝且宿主存活；取消 ≤200ms；连续 20 次 RSS ≤10% | 死循环 3000.5ms 中断、内存炸弹 202ms 拒绝且宿主存活；取消与 RSS 未测 | 部分达 |
| S2-D | 空脚本 ≤5ms；ajax 宿主开销 ≤10ms | 空脚本 P50 2.22ms / P90 2.45ms 达标；ajax 宿主开销未单测 | 部分达（软门槛） |
| S2-E | 20 个失败样本 100% 含阶段/行号或规则/堆栈/响应前 2KB | 阶段、错误、规则、堆栈已有；响应前 2KB 结构化字段未实现 | 部分达 |

**S2 结论：不判定通过。** 退路 B 已执行三轮补强（`jsLib` 注入、`{{@rule}}` 模板子规则、CSS 多索引/`:matches`、HashMap、`t2s/s2t`、旧式 DES/3DES/AES、XPath 子集、列表 `@js`/`&&`、CSS 归一化），并完成用户全量书源复测；**S2 正式收尾，不再在 Phase 0 继续打磨**。用户书源库（709 条，去重后 694，预检可达 399）作为兼容性主口径：109 PASS / 81 PARTIAL / 209 FAIL（27.3%），非 PASS 大头为站点侧（搜索无结果 85、网络/TLS 75、404/503 42、403 4 等），宿主缺口集中在少量 JS 语法不兼容与 WebView C 档 2 项。**对外不宣称「20 源 ≥90% 兼容」或「S2-A 通过」。**

### 7.2 遗留项、缓解计划与截止日

| 编号 | 遗留项 | 量化 | 缓解计划 | 截止日 |
|---|---|---|---|---|
| S2-L1 | S2-A 20 源分层未达 | 4/5、6/12、0/2、0/1 | 兼容主口径改用用户书源库可达源；主选 20 源在非数据中心网络用原版 Legado 人工复核（T3 对照） | 2026-12-29 |
| S2-L2 | WebView 通道未实现 | `java.webview_load`、`java.webview_verification_code` 各 1 源 | Android 壳（Phase 1 1b）提供 Kotlin WebView 桥并复测；桌面/服务端不承诺 WebView | Phase 1 1b 首个里程碑（2027-01-15） |
| S2-L3 | A 档未实现方法 | `createSign`、`createAsymmetricCrypto`、`queryTTF/queryBase64TTF/replaceFont` 等（用户库已无命中） | COMPAT-001 v0.4 冻结范围时标为「记录不承诺」或按需补；对外 C2 限定纯静态/JS/编码类可达源 | 2026-12-29 |
| S2-L4 | B 档解压类未实现 | `unzipFile/un7zFile/unrarFile/getZip*/getRar*/get7z*` 等 | 列入 C2 范围外；`importScript` 与缓存文件在 Phase 1 1a 按需最小实现 | 2026-12-29 |
| S2-L5 | 原版 Legado 对照（T3）未做 | 书名/作者/目录一致率/正文 Jaccard 无数据 | 用主选 20 源出人工对照表（原版结果 / harness 结果 / 差异归因） | 2026-12-29 |
| S2-L6 | S2-C/D/E 未测项 | 取消 ≤200ms、连续 20 次 RSS、ajax 宿主开销、响应前 2KB 字段 | 并入 Phase 1 1a JS 宿主正式测试用例；S2-D 为软门槛按带条件处理 | 2026-12-29 |

### 7.3 对 G1 的建议

按 `XY-PLAN-001 v1.1 §6`，S2 硬门槛未达且非「单项缺口」，**建议 G1 对 S2 记「不通过；C2 范围收敛后带条件进入 Phase 1」**：C2 承诺限定为纯静态 / JS / 编码类可达书源，WebView 依赖源与 TTF 反爬源单列 C3 不承诺；Phase 1 1a 前关闭 S2-L1/L3/L4/L5。若 G1 不接受范围收敛，则触发退路 B 最后一档（Android Rhino 兼容边车）并另立 ADR。

### 7.4 后续口径更新（2026-12-22，XY-ADR-0009）

> 本节 §7.1–7.3 是 S2 首轮收尾时的「不判定通过」记录，保留为历史证据。用户 2026-12-22 明确指令「现在通过 S2」后，按 `XY-ADR-0009` 采用 **C2 范围收敛 + 引擎确定性门禁 / 站点可用性观察** 双层口径，S2 最终判定为 **通过（C2 范围收敛，带条件）**，见 `S2.md §13` 与 `XY-COMPAT-001 v0.4 §11`。
>
> - L1/L3/L4/L6 已关闭（L1 转观察层，L3/L4 移 C3，L6 由 19 项离线自测与 bench 关闭）；L2 并入 Phase 1 1b；L5（T3 原版对照）保留为 Phase 1 1a 行动项。
> - 本章 27.3% 的实测数字与归因不变，继续作为 XY-IR 离线回放与产品痛点跟踪的基线。
