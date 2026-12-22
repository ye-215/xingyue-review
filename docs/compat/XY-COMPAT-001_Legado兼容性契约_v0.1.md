# Legado 兼容性契约：JS 宿主 API 矩阵与规则用例集

| 项目 | 内容 |
|---|---|
| 文档编号 | XY-COMPAT-001 |
| 版本 | v0.1（Phase 0 专用草案） |
| 日期 | 2026-12-22 |
| 状态 | 起草中 |
| 关联文档 | XY-DESIGN-001 §2、§4.1–§4.2；XY-PLAN-001 S2；XY-PLAN-002（S0 语料/扫描统计回填本文件） |
| v0.1 范围 | ① 分层语料与统计口径；② **A 档 `java.*` API 清单（S2 实现范围）**；③ 规则表达式用例骨架（S2 最小集）；④ 20 源登记模板与判定口径。B/C 档完整语义、Rhino 差异全量用例、C0–C4 验收清单在 v0.2 / v1.0 补齐 |

> 依据：原版 `JsExtensions.kt`、`JsEncodeUtils.kt` 与规则实体类（见 §8）。文中"行为要点"是从源码摘录的**必须对齐的语义**；标注"待核对"的条目在 v0.2 前对照原版源码与真机行为补齐。

---

## 1. 兼容级别速览

| 级别 | 名称 | 本文件对应内容 | 状态 |
|---|---|---|---|
| C0 | 数据互通 | 书源字段、规则组字段（见 DESIGN-001 §2.2） | v0.1 仅引用，详细映射在 XY-SPEC-001 |
| C1 | 规则执行 | 规则表达式用例骨架（本文件 §4） | v0.1 骨架 |
| C2 | 脚本执行 | `java.*` API 矩阵分级（本文件 §3） | **v0.1 重点：A 档** |
| C3 | 动态页面回退 | C 档 API 清单（本文件 §3.6） | v0.1 列清单，用例 v0.2 |
| C4 | 外围互通 | 深链/WebDAV/Web 服务 | 不在本文件（XY-SPEC-001 负责） |

---

## 2. 分层语料与统计口径（与 XY-PLAN-001 的 S2-A 对齐）

### 2.1 分层定义

| 层 | 标签 | 判定条件（静态扫描 + 人工复核） | S0 快照数量 | S2 抽样数量 |
|---|---|---|---|---|
| 纯静态规则 | `STATIC` | 无 `<js>`/`@js:`，无 `java.` 调用 | ≥60 | 5 |
| 含 JS 脚本 | `JS` | 含 `@js:` 或 `<js>`，使用 `java.*`（网络/编码类） | ≥60 | 8 |
| JSON API | `JSON` | `searchUrl`/`exploreUrl` 指向 JSON 接口 + `@json:` 规则 | ≥25 | 3 |
| 特殊编码 | `ENCODING` | 声明或检测到 GBK/GB18030/Big5 等非 UTF-8 | ≥25 | 1 |
| WebView 依赖 | `WEBVIEW` | 使用 `java.webView*` / `startBrowser*` / `getVerificationCode` | ≥20 | 2 |
| 登录/Cookie | `LOGIN` | `loginUrl` 非空或依赖 `java.getCookie` 且需持久化 | ≥10 | 1 |
| 合计 | — | — | **≥200** | **20** |

> 分层可重叠；抽样时按"最高依赖层"归一（优先级 STATIC < JS < JSON < ENCODING < WEBVIEW < LOGIN）。S2 的 20 源构成必须与 PLAN-001 S2-A 一致（5 + 12 + 2 + 1 = 20，其中 12 = 8 JS + 3 JSON + 1 编码）。

### 2.2 每条源登记字段（快照 manifest 与 S2 报告共用）

| 字段 | 说明 |
|---|---|
| `id` | 稳定编号（快照内序号，如 `SRC-0001`） |
| `bookSourceUrl` / `bookSourceName` / `bookSourceGroup` | 源标识与分组 |
| `stratum` | 上表标签（主标签）+ `strata_all`（重叠标签） |
| `has_js` / `uses_webview` / `needs_login` / `utf8_ok` | 布尔特征 |
| `apis_used` | 扫描得到的 `java.*` 方法名集合 |
| `rhino_ext_hits` | `for each` / `importClass` / `Packages.` / `Java.type` 等命中计数 |
| `estimated_level` | 预计兼容级别（C0–C3）与依据 |
| `hash` | 源 JSON 规范化后的 SHA-256（用于快照比对） |
| `s2_result` | S2 执行结果（PASS / PARTIAL / FAIL / SKIP + 环节 + 原因） |

### 2.3 API 频次表（S0 产出，回填优先级）

字段：`api_name`、`sources_total`、`sources_with_call`、`call_sites`、`stratum_breakdown`、`priority`（P0/P1/P2，按覆盖源数排序）。

- 覆盖源数 TOP20 的方法 → 在 S2 中必须全部实现（PLAN-001 S2-B 的 20/20 门槛）。
- 本文件 §3 的"优先级"列在 S0 数据回来后按此表复核一次（允许上调，不上调实现范围）。

---

## 3. JS 宿主 API 矩阵

### 3.1 A 档 · 网络

| # | 方法（JS 视角） | 原版签名 | 行为要点（必须对齐） | 优先级 | S2 用例 |
|---|---|---|---|---|---|
| A-N1 | `java.ajax(url)` | `ajax(url: Any): String?` | 入参若为 List 取首元素；走 `AnalyzeUrl`（带当前书源 header/cookie）；**成功返回 body，失败返回异常堆栈字符串而不抛出** | P0 | JS-001 |
| A-N2 | `java.ajaxAll(urlList)` | `ajaxAll(Array<String>): Array<StrResponse>` | 按全局线程数并发请求；返回 `StrResponse` 数组；元素字段至少含 `body`、`url`（完整字段 v0.2 核对） | P1 | JS-002 |
| A-N3 | `java.connect(url)` / `java.connect(url, headerJson)` | `connect(String): StrResponse`；`connect(String, String?): StrResponse` | 第二个参数是 JSON 字符串形式的 header Map；失败同样返回带异常信息的响应对象 | P0 | JS-003 |
| A-N4 | `java.get(url, headers)` | `get(String, Map): Connection.Response` | 基于 Jsoup：**不跟随重定向、忽略 Content-Type、宽松 SSL、受源限速**；用于拦截 302/Location 与取原始响应头 | P1 | JS-004 |
| A-N5 | `java.head(url, headers)` | `head(String, Map): Connection.Response` | 同 A-N4，HEAD 方法，无 body | P2 | JS-005 |
| A-N6 | `java.post(url, body, headers)` | `post(String, String, Map): Connection.Response` | 同 A-N4，POST + 请求体 | P0 | JS-006 |
| A-N7 | `java.getCookie(tag)` / `java.getCookie(tag, key)` | `getCookie(String, String?): String` | 按源 key（tag）读持久 Cookie；带 key 读单项；与 `enabledCookieJar` 联动 | P0 | JS-007 |
| A-N8 | `java.getWebViewUA()` | `getWebViewUA(): String` | 返回平台 WebView 默认 UA（Android/Windows 各自值；无 WebView 的实现返回固定 UA 并记录） | P1 | JS-008 |

**宿主响应对象需要暴露的最小字段/方法（v0.2 细化）**：`body`、`url`、`code`/`statusCode()`、`headers`/`header(name)`、`cookies()`（Jsoup 风格）。JS 中既有按属性访问也有按方法调用，垫片需同时兼容（v0.2 给出字段表）。

### 3.2 A 档 · 编码 / 文本 / 时间

| # | 方法 | 原版签名 | 行为要点 | 优先级 | S2 用例 |
|---|---|---|---|---|---|
| A-E1 | `java.base64Decode(str)` / `(str, charset)` / `(str, flags)` | 返回 `String` | 支持字符集与 Android Base64 flags（`2`=NO_WRAP 等；映射到 flags 位语义） | P0 | JS-010 |
| A-E2 | `java.base64DecodeToByteArray(str)` / `(str, flags)` | 返回 `ByteArray?` | 空串返回 null；供二进制解密流程使用 | P1 | JS-011 |
| A-E3 | `java.base64Encode(str)` / `(str, flags)` | 返回 `String` | 默认按 NO_WRAP 语义输出 | P0 | JS-012 |
| A-E4 | `java.hexDecodeToByteArray(hex)` / `hexDecodeToString(hex)` / `hexEncodeToString(utf8)` | 字节数组 / String | 十六进制与 UTF-8 互转 | P1 | JS-013 |
| A-E5 | `java.strToBytes(str[, charset])` / `java.bytesToStr(bytes[, charset])` | 字节数组 / String | 默认 UTF-8；支持指定字符集 | P1 | JS-014 |
| A-E6 | `java.encodeURI(str)` / `(str, enc)` | `String` | URLEncoder 语义（空格→`+`）；失败返回空串 | P1 | JS-015 |
| A-E7 | `java.htmlFormat(str)` | `String` | 保图格式化：保留段落/图片，去脚本样式，转纯文本 | P0 | JS-016 |
| A-E8 | `java.t2s(text)` / `java.s2t(text)` | `String` | 简繁互转 | P1 | JS-017 |
| A-E9 | `java.timeFormat(time)` / `java.timeFormatUTC(time, format, sh)` | `String` | 毫秒时间戳格式化；UTC 版本带时区偏移小时数 `sh` | P2 | JS-018 |
| A-E10 | `java.toNumChapter(s)` | `String?` | 章节数字规范化（如"第1234章"→数字不转换，仅规范化数字串；按原版 `toNumChapter` 行为） | P2 | JS-019 |
| A-E11 | `java.randomUUID()` / `java.androidId()` | `String` | 平台标识；`androidId` 在桌面端返回稳定设备标识（迁移策略 v0.2） | P2 | JS-020 |

### 3.3 A 档 · 摘要与加解密（来自 `JsEncodeUtils`）

| # | 方法 | 原版签名 | 行为要点 | 优先级 | S2 用例 |
|---|---|---|---|---|---|
| A-C1 | `java.md5Encode(str)` / `java.md5Encode16(str)` | `String` | 32 位 / 16 位小写十六进制 | P0 | JS-021 |
| A-C2 | `java.digestHex(data, algorithm)` / `java.digestBase64Str(data, algorithm)` | `String` | algorithm 为 JDK 名（MD5/SHA-1/SHA-256 等） | P1 | JS-022 |
| A-C3 | `java.HMacHex(data, algorithm, key)` / `java.HMacBase64(data, algorithm, key)` | `String` | HMAC 摘要 | P1 | JS-023 |
| A-C4 | `java.createSymmetricCrypto(transformation, key[, iv])` | 返回对象；key 支持 `ByteArray`/`String`，iv 可空 | 返回对象需支持 `decrypt(data)`、`decryptStr(data)`、`encrypt(data)`、`encryptBase64(data)`、`encryptHex(data)`；transformation 形如 `AES/CBC/PKCS5Padding`、`DESede/ECB/...` | P1 | JS-024 |
| A-C5 | `java.createAsymmetricCrypto(transformation)` / `java.createSign(algorithm)` | 返回对象 | 对象方法与参数（公钥/私钥注入方式）v0.2 对照原版 `AsymmetricCrypto` / `Sign` 核对；S2 只验"可创建、可调用基础方法" | P2 | JS-025 |
| A-C6 | 旧版 `aes*/des*/tripleDES*` 系列 | 多个重载 | 原版已标注 Deprecated 但存量源可能仍用；按调用频次决定实现或提示替代 | P2 | JS-026 |

### 3.4 B 档 · 文件、缓存与压缩（S2 只需最小集）

| # | 方法 | 行为要点 | S2 是否实现 |
|---|---|---|---|
| B-1 | `java.importScript(path)` | `http(s)` 或私有缓存目录相对路径；读取失败抛出异常 | ✅ |
| B-2 | `java.cacheFile(url)` / `java.cacheFile(url, saveTime)` | 下载文本文件并按 URL 的 MD5-16 缓存；返回内容；`saveTime` 秒 | ✅ |
| B-3 | `java.downloadFile(url)` | 下载到缓存目录，返回相对路径（缓存目录的 MD5-16 + 扩展名） | ✅ |
| B-4 | `java.getFile(path)` / `readFile(path)` / `readTxtFile(path[, charset])` / `deleteFile(path)` | 仅允许缓存根目录内相对路径；`getFile` 需拒绝越界（原版 `SecurityException`） | ✅ |
| B-5 | `java.unzipFile/un7zFile/unrarFile/unArchiveFile(zipPath)` | 解压到临时目录并返回相对路径；需防解压炸弹/路径穿越 | 仅 zip ✅，7z/rar 留待 Phase 1 |
| B-6 | `java.getTxtInFolder(path)`、`java.getZipStringContent(url, path[, charset])`、`getZipByteArrayContent`、`getRar*`、`get7z*` | 按原版语义实现；rar/7z 可后置 | zip 系列 ✅，其余后置 |

### 3.5 A 档 · 字体反爬与 URL 辅助

| # | 方法 | 行为要点 | 优先级 | S2 |
|---|---|---|---|---|
| A-F1 | `java.queryTTF(data[, useCache])` / `java.replaceFont(text, errorTTF, correctTTF[, filter])` | 解析 TTF 字形映射并替换错字；`filter=true` 删除错误字体中不存在的字符 | P2 | 记录，不强制 |
| A-F2 | `java.toURL(url[, baseUrl])` | 返回 JsURL 对象（相对路径解析；具体方法 v0.2 核对） | P2 | 记录 |
| A-F3 | `java.log(msg)` / `java.logType(any)` / `java.toast(msg)` / `java.longToast(msg)` | 日志写入调试记录并返回 `msg`；`logType` 输出类型名；toast 回传 UI | P0（log）/P2（其余） | JS-027 |

### 3.6 C 档 · 浏览器交互（S2 只验 1 个 WebView 用例）

| 方法 | 语义 | S2 安排 |
|---|---|---|
| `java.webView(html, url, js)` | 后台 WebView 载入 URL 或 HTML，执行 js 取返回值（js 为空返回源码） | Android 真机跑通 1 例；Windows 记录 |
| `java.webViewGetSource(html, url, js, sourceRegex)` | WebView 取资源 URL | v0.2 |
| `java.webViewGetOverrideUrl(html, url, js, overrideUrlRegex)` | 获取跳转 URL | v0.2 |
| `java.startBrowser(url, title)` / `java.startBrowserAwait(url, title[, refetchAfterSuccess])` | 唤起内置浏览器人工验证并等待结果 | v0.2（需 UI） |
| `java.getVerificationCode(imageUrl)` | 弹图片验证码等待输入 | v0.2（需 UI） |
| `java.openUrl(url[, mimeType])` | 经确认弹窗后打开外部链接 | v0.2 |

### 3.7 待核对清单（v0.2 完成，负责人：兼容性规格维护）

| 项 | 说明 | 完成时点 |
|---|---|---|
| 宿主全局对象 | `source`、`book`、`chapter`、`cache`、`cookie` 的精确属性/方法（如源级变量 `putVariable/getVariable`、`book.name/author/bookUrl`） | S2 前（对照原版 `JsRuntime`/实体与真机打印） |
| `StrResponse` / `Connection.Response` JS 可见接口 | 属性与方法列表、`headers` 的形态 | S2 中 |
| `JsURL` 对象方法 | 属性（`url`/`path`/`query` 等） | v0.2 |
| `bookSource` 上下文注入 | `searchKey`、`searchPage`、`page`、`result`、`title`、`src`、`baseUrl` 在各阶段的注入时点与默认值 | S2 中 |
| Rhino 扩展语法 | `for each`、`importClass`、`Packages.`、`Java.type`、E4X 的语料命中统计与改写规则 | v0.2（取 S0 统计） |
| `jsLib` 与脚本拼接 | 预置库的加载顺序与作用域 | S2 中 |

---

## 4. 规则表达式用例骨架

用例资产位置：`assets/testdata/rules/`（每个用例一个输入 HTML/JSON + 期望输出 JSON）。v0.1 先约定用例编号与断言点，fixture 在 Phase 0 的 S2 细化阶段补齐。

| 用例 ID | 语法特性 | 规则示例（骨架） | 断言点 | S2 最小集 |
|---|---|---|---|---|
| RULE-001 | 默认规则（class/tag/text） | `class.odd.0@tag.a.0@text` | 命中第 1 个 class=odd 内第 1 个 a 的文本 | ✅ |
| RULE-002 | 属性取 html | `id.content@html` | 返回内部 HTML（保留标签） | ✅ |
| RULE-003 | tag/textNodes/ownText | `tag.dd.1@textNodes`、`tag.h1@ownText` | textNodes 含子节点文本；ownText 仅直属文本 | ✅ |
| RULE-004 | 索引与排除 | `class.list@tag.li!0@tag.a@href` | 跳过第 0 个 li；返回绝对/原始 href（按规则语义） | ✅ |
| RULE-005 | 末项/负索引 | `class.list@tag.li.-1@tag.a@text` | 取最后一个节点 | ✅ |
| RULE-006 | 内建备选 | `class.a@text\|class.b@text` 等 | 取第一个有值的结果 | ✅ |
| RULE-007 | 逻辑与/或 | `class.a@text&&class.b@text` 等 | `&&` 合并、`\|\|` 取首个非空（按原版求值语义） | v0.2 |
| RULE-008 | `@css:` | `@css:.book-list li a@href` | CSS 选择器 + 属性后缀 | v0.2 |
| RULE-009 | `@xpath:` | `@xpath://div[@id='content']//text()` | XPath 文本节点合并 | v0.2 |
| RULE-010 | `@json:` | `@json:$.data.list[*].name` | JSONPath 数组求值 | ✅ |
| RULE-011 | `@js:` 直出 | `@js:result.replace(/\\s+/g,'')` | `result` 为上游结果；返回值即字段值 | ✅ |
| RULE-012 | `<js>…</js>` 内联 | `{{(function(){return baseUrl;})()}}` 或 `<js>` 片段 | 模板内脚本求值 | ✅ |
| RULE-013 | `##` 正则替换 | `class.content@text##广告\|推广##` | 字段结果二次替换；支持仅匹配不替换写法 | ✅ |
| RULE-014 | URL 模板变量 | `https://x.com/search?q={{searchKey}}&p={{page}}` | 关键字 URL 编码、页码替换 | ✅ |
| RULE-015 | URL options | `https://x.com/api,{"method":"POST","body":"k={{key}}","charset":"gbk"}` | 方法/请求体/字符集生效 | ✅ |
| RULE-016 | `@put` / `@get` 变量 | `@put:{bid:class.book@data-id}` → 后文 `@get:{bid}` | 书源变量在同一次任务内可读 | v0.2 |
| RULE-017 | 章节下一页 | `ruleToc.nextTocUrl` 返回 URL 列表 | 多页目录合并、去重、上限保护 | ✅（引擎级） |
| RULE-018 | 正文下一页 | `ruleContent.nextContentUrl` | 多页正文拼接、上限保护 | ✅（引擎级） |
| RULE-019 | `preUpdateJs` / `formatJs` | 目录更新前脚本、章节名格式化脚本 | 脚本执行时点与返回值替换 | v0.2 |
| RULE-020 | 登录校验/封面解密/图片解密 | `loginCheckJs`、`coverDecodeJs`、`imageDecode` | 钩子执行并替换结果 | v0.2 |

**断言原则**：所有期望值必须由原版 Legado 在固定输入上的实际输出生成，不靠"合理猜测"；无法用原版复现的行为记为差异项而不是通过项。

---

## 5. 20 源登记模板（S2 使用）

| 字段 | 填写要求 |
|---|---|
| `id` | `S2-01` … `S2-20` |
| `source_name` / `source_url` | 源名与 `bookSourceUrl` |
| `stratum` | STATIC / JS / JSON / ENCODING / WEBVIEW / LOGIN |
| `apis_used` | 扫描器输出 + 人工复核 |
| `test_target` | 搜索关键词 / 详情页 URL / 目标章节 URL |
| `steps_result` | 搜索、详情、目录、正文 各自 PASS/PARTIAL/FAIL + 备注 |
| `overall` | PASS（四环节全过）/ PARTIAL / FAIL |
| `failure_reason` | 归类：缺口 API / 缺口语法 / WebView / 站点失效 / 网络 / 其他 |
| `evidence` | 日志摘要、响应片段哈希或截图路径 |

**S2 判定口径**（与 XY-PLAN-001 §2 一致）：STATIC 5/5；非 WebView 12 层 ≥10/12；WEBVIEW 2 层 ≥1/2（Android 回退通道）；LOGIN 1/1；A 档清单 100%，TOP20 高频方法 20/20。

---

## 6. v0.2 / v1.0 待办

| 版本 | 触发时点 | 增加内容 |
|---|---|---|
| v0.2 | S0 快照与频次表交付后（D5–D7） | 补齐 §3.7 待核对表；更新优先级；补全 B 档与 C 档的签名/语义表；R 系列用例的 `@css`/`@xpath`/`@put@get` 等 |
| v0.2 | S2 结束后（D10–D12） | 写入 20 源结果与失败归因；补充实测发现的 Rhino 差异；确认 C2 实现清单冻结 |
| v1.0 | Phase 1a 前 | 完整 A/B/C 档矩阵 + 规则 BNF + C0–C4 验收用例清单 + 语料统计附录 |

---

## 7. 维护与变更规则

- 本文件每新增/修改一个 API，必须同步更新 `XY-PLAN-002` 扫描器的 API 名单与 `XY-ADR`（若涉及实现路线）。
- API 清单以原版源码为准，任何"推测语义"必须标注"待核对"，不得直接进入实现。

## 8. 参考来源

1. `JsExtensions.kt`（网络、编码、文件、字体、浏览器交互 API 的权威定义）：https://github.com/Rimchars/legado/blob/master/app/src/main/java/io/legado/app/help/JsExtensions.kt
2. `JsEncodeUtils.kt`（摘要、HMAC、对称/非对称加密、签名）：https://github.com/Rimchars/legado/blob/master/app/src/main/java/io/legado/app/help/JsEncodeUtils.kt
3. 规则实体类（SearchRule / ExploreRule / BookInfoRule / TocRule / ContentRule）：https://github.com/Rimchars/legado/tree/master/app/src/main/java/io/legado/app/data/entities/rule

## 9. 变更记录

| 日期 | 版本 | 变更内容 | 变更人 |
|---|---|---|---|
| 2026-12-22 | v0.1 | 初版：分层语料口径、A 档 API 矩阵（网络/编码/摘要加密/字体/日志）、B 档最小集、C 档清单、20 条规则用例骨架、20 源登记模板、v0.2 待办 | 项目负责人 |