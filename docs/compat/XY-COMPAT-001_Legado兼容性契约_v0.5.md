# Legado 兼容性契约：JS 宿主 API 矩阵与规则用例集

| 项目 | 内容 |
|---|---|
| 文档编号 | XY-COMPAT-001 |
| 版本 | v0.5（补充 3：`XY-ADR-0021`/`XY-PLAN-033 Part B` WebView 1.0 内、仅 Windows、MVP 边界；含补充 1 MD3 对照与补充 2 Wave 5 核查） |
| 日期 | 2027-01-01（v0.5 补充 3） |
| 状态 | 评审中（S2 实测回填；作为 Phase 1 兼容性基线） |
| 关联文档 | `XY-PLAN-013 v1.0（补充 3）`、`XY-PLAN-014 v1.0（补充 1）`、`XY-ADR-0012`、`XY-ADR-0013`、`XY-ARCH-010 v1.1`、`XY-ARCH-011 v1.1`、`XY-SPEC-003 v1.5`、`XY-SPEC-005 v0.2（校订 3）`、`XY-ENG-002 v1.1`；XY-DESIGN-001 §2、§4.1–§4.2；XY-PLAN-001 S2；XY-PLAN-002（S0 语料/扫描统计回填本文件）；S0 简报 `docs/plan/spike-reports/S0.md`；语料快照 `docs/compat/corpus/20261222-200/`；API 清单 `docs/compat/api-list.json` |
| v0.1 范围 | ① 分层语料与统计口径；② **A 档 `java.*` API 清单（S2 实现范围）**；③ 规则表达式用例骨架（S2 最小集）；④ 20 源登记模板与判定口径 |
| v0.3 变更 | 回填 S2 harness 20 源实测与失败归因（§10.2）、冻结 C2 实现清单（§10.3）、Rhino 改写结论（§10.4）、补 `source/book/chapter/cache/cookie` 精确方法（§10.5）、`StrResponse`/`JsURL` 接口（§10.6）、各阶段注入默认值（§10.7）、R 系列 fixture（§10.8）；明确 A 档未实现项与 B 档解压缺口（§10.3）。 |
| v0.2 变更 | 以 S0 语料快照 `20261222-200`（去重后全量 4458 条）回填：§2.1 分层实际数量、§2.3 API 频次 TOP20、§3.7 待核对清单更新；**新增 §3.8 上下文绑定语义**（`java` 在 `AnalyzeRule.evalJS` 中绑定为 AnalyzeRule 实例，实现 `JsExtensions` 并额外提供 `put/getString/getElements/getElement/getStringList/setContent/refreshTocUrl`）；A 档补 `queryBase64TTF` 与上下文方法；`timeFormat` 优先级 P2→P1；`Packages.java.*` 计入 Rhino 包对象访问而非宿主 API |

> 依据：原版 `JsExtensions.kt`、`JsEncodeUtils.kt`、`AnalyzeRule.kt`、`AnalyzeUrl.kt` 与规则实体类（见 §8）。文中"行为要点"是从源码摘录的**必须对齐的语义**；标注"待核对"的条目对照原版源码与真机行为补齐。

---

## 1. 兼容级别速览

| 级别 | 名称 | 本文件对应内容 | 状态 |
|---|---|---|---|
| C0 | 数据互通 | 书源字段、规则组字段（见 DESIGN-001 §2.2） | v0.1 仅引用，详细映射在 XY-SPEC-001 |
| C1 | 规则执行 | 规则表达式用例骨架（本文件 §4） | v0.1 骨架 |
| C2 | 脚本执行 | `java.*` API 矩阵分级（本文件 §3）＋上下文门面（§3.8） | **v0.2：A 档已按 S0 频次复核** |
| C3 | 动态页面回退 | C 档 API 清单（本文件 §3.6） | v0.1 列清单，用例 v0.2 |
| C4 | 外围互通 | 深链/WebDAV/Web 服务 | 不在本文件（XY-SPEC-001 负责） |

---

## 2. 分层语料与统计口径（与 XY-PLAN-001 的 S2-A 对齐）

### 2.1 分层定义

S0 实际数据（快照 `20261222-200`，来源 AOAOSTAR 公开书源；原始 7568 条 → 有效 7567 → 去重 4458 条）：

| 层 | 标签 | 判定条件（静态扫描 + 人工复核） | 全量可用 | 快照 200 条中的数量 | S2 抽样数量 |
|---|---|---|---|---|---|
| 纯静态规则 | `STATIC` | 无 `<js>`/`@js:`，无 `java.*` 调用 | 1761（39.50%） | 72 | 5 |
| 含 JS 脚本 | `JS` | 含 `@js:` 或 `<js>`，或调用 `java.*`（非 WebView 类） | 1229（27.57%） | 69 | 8 |
| JSON API | `JSON` | `searchUrl`/`exploreUrl` 指向 JSON 接口 + `@json:` 规则 | 7（0.16%） | 7 | 3 |
| 特殊编码 | `ENCODING` | 声明或检测到 GBK/GB18030/Big5 等非 UTF-8 | 989（22.18%） | 32 | 1 |
| WebView 依赖 | `WEBVIEW` | 使用 `java.webView*` / `startBrowser*` / `getVerificationCode` | 7（0.16%） | 7 | 2 |
| 登录/Cookie | `LOGIN` | `loginUrl` 非空或 `loginUi` 非空；或依赖 `java.getCookie` 且需持久化 | 465（10.43%） | 13 | 1 |
| 合计 | — | — | **4458** | **200** | **20** |

> 分层可重叠；主标签按"最高依赖层"归一（优先级 STATIC < JS < JSON < ENCODING < WEBVIEW < LOGIN），`strata_all` 保留全部命中。S2 的 20 源构成必须与 PLAN-001 S2-A 一致（5 + 12 + 2 + 1 = 20，其中 12 = 8 JS + 3 JSON + 1 编码）。
>
> **S0 发现**：JSON 与 WEBVIEW 在真实语料中极稀缺（各 7 条，0.16%），沙盒配额 `JSON:25 / WEBVIEW:20` 无法满足，manifest 的 `shortfalls` 记为 JSON 18、WEBVIEW 13，由剩余语料确定性补齐；S2 所需 JSON 3 条、WEBVIEW 2 条在 7 条中可满足。另：含 JS 的源 1899 条（42.6%）但**调用 `java.*` 的仅 720 条（16.2%）**——多数 JS 只做字符串/JSON 处理，宿主 API 面比预期窄。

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

**S0 实测 TOP20（全量 4458 条；完整表见 `docs/compat/corpus/20261222-200/scan.md` §4 与 `api-freq.json`）**

| # | API | 覆盖源数 | 调用点 | 档位/优先级 | 备注 |
|---|---|---|---|---|---|
| 1 | `ajax` | 401 | 792 | A / P0 | |
| 2 | `put` | 230 | 723 | A / P0 | **AnalyzeRule 上下文方法**（§3.8） |
| 3 | `get` | 200 | 801 | A / P1 | 名字合并：网络 `get(url, headers)` 与 `AnalyzeRule.get(key)` |
| 4 | `getString` | 162 | 393 | A / P0 | AnalyzeRule 上下文 |
| 5 | `timeFormat` | 111 | 192 | A / P1（P2 上调） | |
| 6 | `log` | 69 | 163 | A / P0 | |
| 7 | `getElements` | 61 | 98 | A / P1 | AnalyzeRule 上下文 |
| 8 | `base64Decode` | 47 | 64 | A / P0 | |
| 9 | `md5Encode` | 46 | 598 | A / P0 | |
| 10 | `aesBase64DecodeToString` | 33 | 51 | A / P2（已弃用） | 存量源仍在用，S2 需实现 |
| 11 | `setContent` | 31 | 47 | A / P1 | AnalyzeRule 上下文 |
| 12 | `getElement` | 24 | 40 | A / P1 | AnalyzeRule 上下文 |
| 13 | `encodeURI` | 20 | 65 | A / P1 | |
| 14 | `getStringList` | 19 | 36 | A / P1 | AnalyzeRule 上下文 |
| 15 | `base64DecodeToByteArray` | 12 | 172 | A / P1 | |
| 16 | `base64Encode` | 12 | 36 | A / P0 | |
| 17 | `toast` | 12 | 22 | A / P2 | |
| 18 | `post` | 9 | 9 | A / P0 | |
| 19 | `refreshTocUrl` | 9 | 9 | A / P2 | AnalyzeRule 上下文 |
| 20 | `toNumChapter` | 7 | 18 | A / P2 | |

- 覆盖源数 TOP20 的方法 → 在 S2 中必须全部实现（PLAN-001 S2-B 的 20/20 门槛）；其中 `aesBase64DecodeToString`、`toast`、`refreshTocUrl`、`toNumChapter` 原为 P2，S0 后进入必测清单。
- A 档 P0 12/12 全部出现；B 档 P0 仅 `importScript` 未出现（0 源），S2 可后置验证。未列入契约的 `java.*` 名 2 个：`base64Decoder`（1 源）、`refreshBookUrl`（1 源）——低频，留待 S2 抽到再核对。
- Rhino 包对象访问：`Packages.java.*` 命中 512 处、`importClass` 7 处，共 43 源（0.96%）；未见直接 `java.<pkg>.*`（不带 `Packages.` 前缀）的用法。`java.util/lang/security/io/net` 等包名不再计为宿主 API。
- 优先级复核只上调 `timeFormat`（P2→P1）；新增 API 见 §3.5 与 §3.8，并同步到 `docs/compat/api-list.json`（92 项）。

---

## 3. JS 宿主 API 矩阵

### 3.1 A 档 · 网络

| # | 方法（JS 视角） | 原版签名 | 行为要点（必须对齐） | 优先级 | S2 用例 |
|---|---|---|---|---|---|
| A-N1 | `java.ajax(url)` | `ajax(url: Any): String?` | 入参若为 List 取首元素；走 `AnalyzeUrl`（带当前书源 header/cookie）；**成功返回 body，失败返回异常堆栈字符串而不抛出** | P0 | JS-001 |
| A-N2 | `java.ajaxAll(urlList)` | `ajaxAll(Array<String>): Array<StrResponse>` | 按全局线程数并发请求；返回 `StrResponse` 数组；元素字段至少含 `body`、`url`（完整字段 v0.2 核对） | P1 | JS-002 |
| A-N3 | `java.connect(url)` / `java.connect(url, headerJson)` | `connect(String): StrResponse`；`connect(String, String?): StrResponse` | 第二个参数是 JSON 字符串形式的 header Map；失败同样返回带异常信息的响应对象 | P0 | JS-003 |
| A-N4 | `java.get(url, headers)` | `get(String, Map): Connection.Response` | 基于 Jsoup：**不跟随重定向、忽略 Content-Type、宽松 SSL、受源限速**；用于拦截 302/Location 与取原始响应头。**同名分派**：`AnalyzeRule.get(key)`（1 参）返回变量，见 §3.8 | P1 | JS-004 |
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
| A-E9 | `java.timeFormat(time)` / `java.timeFormatUTC(time, format, sh)` | `String` | 毫秒时间戳格式化；UTC 版本带时区偏移小时数 `sh` | P1（S0 上调：覆盖 111 源） | JS-018 |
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
| A-F1 | `java.queryTTF(data[, useCache])` / `java.queryBase64TTF(data)` / `java.replaceFont(text, errorTTF, correctTTF[, filter])` | 解析 TTF 字形映射并替换错字；`queryBase64TTF` 为 base64 编码字体的入口（S0 在 `JsExtensions.kt` 第 802 行核对到）；`filter=true` 删除错误字体中不存在的字符 | P2 | 记录，不强制 |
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

> **C 档 1.0 边界（2026-12-25 原口径；2027-01-01 由 `XY-ADR-0021`/v0.5 补充 3 修订）**：原“全部不生效”口径废止。现行口径：WebView 是 **1.0 内能力**、**仅 Windows**（Linux/其他平台 `Unsupported`）；MVP 包含 `webView:true` 页面加载、`ruleContent.webJs` 页面脚本、`java.webView(html,url,js)`/`webViewGetSource`/`webViewGetOverrideUrl`/`getWebViewUA`（`html`/`url` 模式，`sourceRegex` 不执行）与 `java.startBrowser`/`startBrowserAwait`（隐藏页面加载，不弹人工验证）；`java.getVerificationCode`、登录态/Cookie 持久化、外部浏览器人工验证归 W2 后置，显式 `Unsupported`。**挑战 clearance 回注（`ChallengePageSolver`）≠ 页面执行（`WebPageFetcher`）**：两个端口独立、不复用结果缓存；均不得表述为“WebView 登录态/验证码绕过”。

### 3.7 待核对清单（状态更新于 v0.2，负责人：兼容性规格维护）

| 项 | 说明 | 状态 / 完成时点 |
|---|---|---|
| 宿主全局对象 | `source`、`book`、`chapter`、`cache`、`cookie` 的精确属性/方法（如源级变量 `putVariable/getVariable`、`book.name/author/bookUrl`） | ◐ S0 已核对上下文绑定名（§3.8）；剩余逐个对象的属性/方法 → S2 前 |
| `StrResponse` / `Connection.Response` JS 可见接口 | 属性与方法列表、`headers` 的形态 | ☐ S2 中 |
| `JsURL` 对象方法 | 属性（`url`/`path`/`query` 等） | ☐ S2 中 |
| 各阶段上下文注入 | `searchKey`、`searchPage`、`page`、`result`、`title`、`src`、`baseUrl` 在各阶段的注入时点与默认值 | ◐ 绑定名已核对（§3.8）；各阶段默认值 → S2 中 |
| Rhino 扩展语法 | `for each`、`importClass`、`Packages.`、`Java.type`、E4X 的语料命中统计与改写规则 | ◐ 已统计：43 源、519 处（`Packages.` 512、`importClass` 7；`for_each` / `Java.type` / E4X 0 处）；改写策略 → S2 验证 |
| `jsLib` 与脚本拼接 | 预置库的加载顺序与作用域 | ☐ S2 中 |
| 未列明方法 | `base64Decoder`（1 源）、`refreshBookUrl`（1 源） | ☐ 低频；S2 抽到再核对，暂不纳入 api-list |

### 3.8 上下文绑定语义（S0 核对原版源码的发现，重要）

原版 `AnalyzeRule.evalJS` 中：`bindings["java"] = this`（`AnalyzeRule` 实例，声明为 `class AnalyzeRule(...) : JsExtensions`），同时绑定 `cookie`、`cache`、`source`、`book`、`result`、`baseUrl`、`chapter`、`title`、`src`、`nextChapterUrl`、`rssArticle`。`AnalyzeUrl.evalJS` 同样把 `java` 绑定为自身（`AnalyzeUrl` 也实现 `JsExtensions`，并提供 `put/get`）。因此：

- **`java` 不是固定的工具对象，而是按阶段注入的上下文门面**：`@js:` 规则求值时 `java` = `AnalyzeRule`（`JsExtensions` 全部方法 + `put` `get` `getString` `getStringList` `getElement` `getElements` `setContent` `refreshTocUrl` 等，定义在 `AnalyzeRule.kt`）；`searchUrl`/`exploreUrl` 求值时 `java` = `AnalyzeUrl`（`JsExtensions` + `put/get`）；其他入口（登录校验、封面解密等）的绑定需在 S2 逐个打印确认。
- 对 `xy-js` 的要求：宿主按两层实现——基础 `JsExtensions` 垫片 + 各阶段上下文扩展；`put`（230 源，第 2 高）与 `getString`（162 源，第 4 高）为 S2 必做。
- 同名 `get`：`AnalyzeRule.get(key)`（1 参，取变量）与 `JsExtensions.get(url, headers)`（2 参，HTTP）按参数形态分派；静态扫描按名字合并统计（200 源）。
- Rhino JDK 包访问（`Packages.java.lang.*` 等，43 源）不是宿主 API：最小兼容策略（少量等价内建或预处理改写）在 S2 验证。

#### 3.8.1 AnalyzeRule 上下文方法（S0 新增，已核对 `AnalyzeRule.kt` / `AnalyzeUrl.kt`）

| # | 方法 | 原版签名（摘要） | 行为要点 | 优先级 | 覆盖源数（S0） |
|---|---|---|---|---|---|
| A-X1 | `java.put(key, value)` | `put(key: String, value: String): String` | 依次写 `chapter` → `book` → `ruleData` → `source` 变量（取首个非空对象）；返回 `value` | P0 | 230 |
| A-X2 | `java.getString(rule[, mContent, isUrl])` | `fun getString(ruleStr: String?, mContent: Any? = null, isUrl: Boolean = false): String` | 用当前 `AnalyzeRule` 求值一条规则并返回字符串 | P0 | 162 |
| A-X3 | `java.getElements(rule)` / `java.getElement(rule)` | 返回 `List<Any>` / `Any?` | 求值规则返回节点/元素列表或单个元素 | P1 | 61 / 24 |
| A-X4 | `java.getStringList(rule[, mContent, isUrl])` | 返回 `List<String>?` | 求值规则返回字符串列表 | P1 | 19 |
| A-X5 | `java.setContent(content[, baseUrl])` | `setContent(content: Any?, baseUrl: String? = null): AnalyzeRule` | 重设当前解析内容与 baseUrl，返回自身可链式调用 | P1 | 31 |
| A-X6 | `java.refreshTocUrl()` | `fun refreshTocUrl()` | 刷新目录地址（`AnalyzeRule` 上下文） | P2 | 9 |
| A-X7 | 变量读取 `java.get(key)` | `get(key: String): String` | 特例：`"bookName"` → 书名、`"title"` → 章节标题；否则依次查 chapter/book/ruleData/source 变量 | P1 | 与网络 `get` 合并统计（200） |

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
| v0.2 ✅ | S0 快照与频次表交付后（D5） | **已完成（本版）**：§2.1 分层实际数量；§2.3 TOP20 频次与优先级复核；§3.7 待核对更新；§3.8 上下文绑定语义与 AnalyzeRule 上下文方法；A 档补 `queryBase64TTF`；`api-list.json` 92 项 |
| v0.3 | S2 结束后（D10–D12） | 写入 20 源结果与失败归因；补充 `source/book/chapter/cache/cookie` 精确方法、`StrResponse`/`JsURL` 接口、各阶段注入默认值；Rhino 改写结论；冻结 C2 实现清单；R 系列用例 fixture（`@css`/`@xpath`/`@put@get`） |
| v1.0 | Phase 1a 前 | 完整 A/B/C 档矩阵 + 规则 BNF + C0–C4 验收用例清单 + 语料统计附录 |

---

## 7. 维护与变更规则

- 本文件每新增/修改一个 API，必须同步更新 `XY-PLAN-002` 扫描器的 API 名单与 `XY-ADR`（若涉及实现路线）。
- API 清单以原版源码为准，任何"推测语义"必须标注"待核对"，不得直接进入实现。

## 8. 参考来源

1. `JsExtensions.kt`（网络、编码、文件、字体、浏览器交互 API 的权威定义）：https://github.com/Rimchars/legado/blob/master/app/src/main/java/io/legado/app/help/JsExtensions.kt
2. `JsEncodeUtils.kt`（摘要、HMAC、对称/非对称加密、签名）：https://github.com/Rimchars/legado/blob/master/app/src/main/java/io/legado/app/help/JsEncodeUtils.kt
3. 规则实体类（SearchRule / ExploreRule / BookInfoRule / TocRule / ContentRule）：https://github.com/Rimchars/legado/tree/master/app/src/main/java/io/legado/app/data/entities/rule
4. `AnalyzeRule.kt`（`java` 上下文绑定、`put/getString/getElements/getElement/getStringList/setContent/refreshTocUrl`）：https://github.com/Rimchars/legado/blob/master/app/src/main/java/io/legado/app/model/analyzeRule/AnalyzeRule.kt
5. `AnalyzeUrl.kt`（`searchUrl`/`exploreUrl` 场景的 `java` 绑定与 `evalJS`）：https://github.com/Rimchars/legado/blob/master/app/src/main/java/io/legado/app/model/analyzeRule/AnalyzeUrl.kt
6. 本项目产物：`docs/compat/api-list.json`（API 清单 92 项）、`docs/compat/corpus/20261222-200/`（快照 manifest + 扫描报告 + API 频次）、`docs/plan/spike-reports/S0.md`（S0 简报）

## 9. 变更记录

| 日期 | 版本 | 变更内容 | 变更人 |
|---|---|---|---|
| 2026-12-22 | v0.1 | 初版：分层语料口径、A 档 API 矩阵（网络/编码/摘要加密/字体/日志）、B 档最小集、C 档清单、20 条规则用例骨架、20 源登记模板、v0.2 待办 | 项目负责人 |
| 2026-12-22 | v0.2 | S0 回填：全量 4458 条语料的分层实际数量与 TOP20 API 频次；新增 §3.8 上下文绑定语义与 7 个 AnalyzeRule 上下文方法（put/getString 等进入 A 档 P0/P1）；补 `queryBase64TTF`；`timeFormat` 上调 P1；Rhino `Packages.java.*` 与宿主 API 分离统计；待核对清单更新；v0.3 待办 | 项目负责人 |

---

## 10. v0.3 增补（S2 实测回填）

### 10.1 来源与口径

- S2 结果：`docs/plan/spike-reports/S2.md`（harness：`spikes/s2-js-host/`，Rust CLI + rquickjs 0.9，非原版 Legado 运行时）。
- 结果口径：**10 PASS / 0 PARTIAL / 10 FAIL**；S2-A 未达标（STATIC 4/5、非 WebView 6/12、WEBVIEW 0/2、LOGIN 0/1），按 XY-PLAN-001 §6 启动退路 B（1–2 周兼容专项）。对照原版 Legado 的 T3 指标未测，待人工复核。

### 10.2 20 源结果与失败归因

| ID | 分层 | 结果 | 归因/备注 |
|---|---|---|---|
| SRC-0272 古龙武侠网 | STATIC | PASS | — |
| SRC-0553 123言情网 | STATIC | PASS | — |
| SRC-0607 三九阅读 | STATIC | FAIL | 搜索页为 `Loading...` JS 挑战，跟跳后 503（站点反爬） |
| SRC-2325 书海阁③ | STATIC | PASS | — |
| SRC-3850 格格党④ | STATIC | PASS | — |
| SRC-0009 QB女生 | JS | PASS | — |
| SRC-0118 中文万维 | JS | PASS | — |
| SRC-0840 八一中文⑪ | JS | FAIL | 搜索无书/上游 503（站点上游故障） |
| SRC-0966 飞速小说 | JS | PASS | — |
| SRC-1146 读书阁网 | JS | FAIL | 搜索 403（封数据中心 IP） |
| SRC-1301 群小说网 | JS | PASS | exploreInit 回退 |
| SRC-1462 女生文学 | JS | FAIL | gzip 已解压，但站点搜索返回空结果表（待浏览器复核） |
| SRC-1760 米读小说 | JS | PASS | — |
| SRC-0236 笔书阁❶ | JSON | FAIL | 429 Too Many Requests；DESede/Rhino 桥已实现但未端到端验证 |
| SRC-0327 文趣阁 | JSON | FAIL | 429 Too Many Requests；同上 |
| SRC-2584 小说大全 | JSON | FAIL | `Loading...` 挑战后 401（封数据中心 IP） |
| SRC-3164 笔仙阁 | ENCODING | PASS | GB2312 POST，命中词「诛仙」 |
| SRC-1946 123读书 | WEBVIEW | FAIL | 404 + WebView 依赖；另暴露 `js_template_expr` 未支持 |
| SRC-1274 奇米动漫 | WEBVIEW | FAIL | 域名停放，站点停运 |
| SRC-2651 咪咕阅读 | LOGIN | FAIL | `webView:true`，HTTP 页面无书列表，需 WebView |

### 10.3 冻结的 C2 实现清单（S2 后基线）

- **必须实现（C2 承诺内）**：TOP20 全部 20 项（`ajax`、`put`、`get`、`getString`、`timeFormat`、`log`、`getElements`、`base64Decode`、`md5Encode`、`aesBase64DecodeToString`、`setContent`、`getElement`、`encodeURI`、`getStringList`、`base64DecodeToByteArray`、`base64Encode`、`toast`、`post`、`refreshTocUrl`、`toNumChapter`）；`java.ajax/ajaxAll/connect/head`、`getCookie`、`getWebViewUA`、`hex*`、`strToBytes/bytesToStr`、`digest*/HMac*`、`randomUUID/androidId/htmlFormat/toURL/timeFormatUTC`、`base64Encode/base64Decode`；`java.*` 上下文方法（`source/book/chapter/cache/cookie` 等见 §10.5）；Rhino-lite 的 `JavaImporter + javax.crypto(DESede/AES) + SecretKeySpec/IvParameterSpec + android.util.Base64 + String.getBytes`；`cacheFile/getFile/readFile/deleteFile/downloadFile/importScript` 最小实现。
- **S2 验证缺口、退路 B 专项内确认是否纳入 C2**：`t2s/s2t`、`createAsymmetricCrypto`、`createSign`、`queryTTF/queryBase64TTF/replaceFont`、旧式 `des*/tripleDES*/aes*` 全量重载、zip/rar/7z 解压类 B 档 API、规则 `js_template_expr`。
- **明确不在 S2 范围**：真实 WebView 通道（C 档）与登录态；C2 是否承诺 WebView 以退路 B 结论为准。

### 10.4 Rhino 改写结论

- 语料静态扫描命中 Rhino 43 源/519 处（极少数），**不引入 Rhino 边车作为默认路径**；在 JS 引擎 PRELUDE 内做 Rhino-lite 兼容（`JavaImporter/importPackage/importClass/Packages`、`String.getBytes`、`javax.crypto`、`android.util.Base64`）。
- 未支持的 Java 包访问抛 `rhino_java_interop_unavailable`（可解释失败，不静默返回空）。
- 结论：维持「rquickjs 主路径 + Rhino-lite 垫片」；退路 B 若发现无法覆盖的 Rhino 源，再评估边车（需 ADR）。

### 10.5 source / book / chapter / cache / cookie 精确方法（S2 实现口径）

| 上下文 | 方法/字段 | 说明 |
|---|---|---|
| `source` | `source.sourceUrl/sourceName/sourceKey/header/getKey()/getVariable()/setVariable(k,v)/put(k,v)/get(k)` | `sourceUrl` 为书源 URL；`header` 为书源自定义请求头 JSON 字符串 |
| `book` | `book.name/author/bookUrl/bookType/kind/intro/coverUrl/tocUrl/latestChapterTitle/wordCount` | 字段缺失返回空串 |
| `chapter` | `chapter.title/chapterUrl/index/url` | 详情阶段为空对象；目录/正文阶段注入 |
| `cache` | `cache.get(k)/put(k,v)/delete(k)`，持久化由宿主缓存层实现 | S2 进程内内存表 |
| `cookie` | `cookie.get(url)/set(url,value)/remove(url)`；`java.getCookie(url,key)`/`cookieRemove(url,key)` | S2 仅维护内存 cookie 字符串，正式实现接全局 Cookie 罐 |
| 上下文方法 | `put/getString/getStringList/getElements/getElement/setContent/refreshTocUrl` 及变量别名 `baseUrl/searchKey/page/...` | 与 §3.8 一致；`searchKey/page` 仅在搜索/发现阶段注入 |

### 10.6 `StrResponse` / `JsURL` 接口（供 C2 实现冻结）

- `StrResponse`：`url()`、`body()`、`statusCode()`、`headers()`、`header(name)`、`isSuccessful()`；失败抛出带状态码与 URL 的异常（宿主侧记录 `http_status_xxx`）。
- `JsURL`：`url`、`method`、`headers`（Map，可空）、`body`（String/对象，对象按 JSON 序列化并补 `Content-Type: application/json`）、`charset`（`utf-8/gbk/gb2312/...`）；默认 `GET`，存在 `body` 时默认 `POST`。
- 解析规则：`url,{json options}`，以 `rfind(",{")` 切分，options 允许字面换行/制表符（宽松 JSON）与单引号。

### 10.7 各阶段注入默认值

| 阶段 | 注入变量 | 默认值/说明 |
|---|---|---|
| 搜索 | `key`、`page`、`searchKey` | `page=1`；`key` 按 `charset` 编码后再套 `{{key}}`；URL 模板 `{{page-1}}` 经 JS 求值 |
| 发现 | `page` | `exploreUrl` 为 `名称::url` 行或 JSON 数组（取首个非空 `url`）；`{{page}}` 默认 `1` |
| 详情 | `baseUrl`、`bookUrl` | `baseUrl` 为详情页最终 URL |
| 目录 | `baseUrl`、`bookUrl`、`tocUrl` | `chapterUrl` 可带 `,{...}` options，透传给正文请求；`tocUrl` 含多行取首个非空行 |
| 正文 | `baseUrl`（章节页）、`title`、`chapterUrl`、`book`/`chapter` | 正文清洗去标签/脚本/样式、`<br>/<p>/<div>/<li>/<h1-3>` 转换行、解实体；有效正文 ≥50 字 |
| 回退 | `search` 失败关键词回退；403/429/404 不换词；`exploreUrl` 回退记 `via=explore_fallback` | 失败阶段写入 `error/status/url/rule` 与堆栈 |

### 10.8 R 系列 fixture 用例（评审冻结骨架）

| 用例 | 目标 | 断言 |
|---|---|---|
| R-01 `@css` | CSS 选择器与索引/属性 | 多元素换行拼接；单 token 属性规则（如 `href`）取首个元素属性 |
| R-02 `@xpath` | XPath 子集（`//*[@class="x"]/li/a`、`following-sibling`、`[-1]`） | S2 未实现，Phase 1 实现前标 XFAIL |
| R-03 `@put@get` | `@put:{k:path}` 与 `@get:{k}` 往返 | 变量存于章节/书级缓存，可跨规则引用 |
| R-04 JSONPath 多值 | `$..content`、`$.[*]`、`$.data[*].name` | 多值以换行拼接，单值直出 |
| R-05 模板/JS | `{{$.a}}`、`<js>...</js>`、尾部 `@js:`、宽松模式（`option=`、`V =`） | JS 结果再渲染模板；严格模式语法差异不报错 |
| R-06 编码 | GB2312 搜索词编码与响应解码、gzip 响应 | 中文关键词命中；gzip 透明解压 |
| R-07 加密 | `java.aesBase64DecodeToString`、DESede/CBC/PKCS5Padding + Base64 + `getBytes` | 与已知明密文向量一致 |
| R-08 失败语义 | 429/403 不换词重试；错误含阶段/规则/堆栈 | 结果 JSON 可定位失败阶段与规则原文 |

### 10.9 待办更新

- v0.3 已完成 §6 中 v0.3 行所列内容（20 源归因、C2 冻结清单、Rhino 结论、上下文精确方法、`StrResponse/JsURL`、阶段默认值、R fixture 骨架）。
- 遗留：R-02 XPath 与 `js_template_expr` 实现；A 档缺口与解压 B 档排期；退路 B 复测后更新 §10.2/§10.3。
- 变更记录追加：2026-12-22 | v0.3 | S2 实测回填与 C2 清单冻结 | 项目负责人

---

## 11. v0.4：S2 验收口径修订与 C2 最终范围（2026-12-22）

> 依据：`XY-ADR-0008`（XY-IR）、`XY-ADR-0009`（S2 验收口径修订）、`docs/plan/spike-reports/S2.md §13`、`S2-user-full.md §7`。
> 本节为 v0.4 新增，不修改 §1–§10 的历史实测记录。

### 11.1 范围边界（C2 = 本契约承诺范围）

- **C2 承诺**：纯静态 / JS（rquickjs + Rhino-lite）/ JSON / 编码类**可达**书源；列表、详情、目录、正文、搜索、发现全链路。
- **C2 明确不承诺（C3 / 扩展）**：
  - WebView 通道与登录态（`java.webview_verification_code`、`java.webview_load`、webView:true 源）；
  - TTF 字体反爬与字体替换（`queryTTF`、`queryBase64TTF`、`replaceFont`）；
  - 非对称加密/签名工具（`createAsymmetricCrypto`、`createSign`）；
  - RAR 解压（`unrar_file`、`get_rar_string_content`、`get_rar_byte_array_content`）；
  - 未列明的 Rhino Java 互操作（显式抛 `rhino_java_interop_unavailable`）。
- **判定约束**：书源若依赖 C3 能力，引擎必须给出可解释失败（阶段/缺失 API/规则片段），不得静默返回空成功。

### 11.2 API 状态快照（C2 范围）

| 档位 | C2 承诺数 | 已验证可用 | 说明 |
|---|---|---|---|
| A 档 | 62 / 67 | 已实现 62（非逐项穷举实测） | 5 项移入 C3：`createAsymmetricCrypto`、`createSign`、`queryTTF`、`queryBase64TTF`、`replaceFont`；其余由 TOP20、用户库与 19 项离线自测覆盖 |
| B 档 | 15 / 18 | 15 | `importScript/cacheFile/downloadFile/getFile/readFile/readTxtFile/deleteFile` 7 项 + zip 5 项 + 7z 3 项 + `getTxtInFolder`；rar 3 项列 C3。解压安全限制：≤2048 条、总量 ≤128MB、单条 ≤32MB、路径穿越拦截 |
| 上下文/Top20 | 20 项 + 上下文方法 | 全部实现 | 见 §10.3/§10.5 |
| C 档 | — | WebView 2 项不在 C2 | Phase 1 1b Kotlin WebView 桥 |

> 计数口径：B 档 18 项（v0.2 原表）中去掉 rar 3 项为 15 项；zip/7z 已在本轮代码实现并加入离线自测（`archive_zip_read`、`archive_zip_extract`、`archive_folder_txt`）。

### 11.3 确定性验收证据（S2-C/D/E 关闭）

- 自测：`spikes/s2-js-host/out/selftest.json`，**19/19 通过**（Legado 默认规则、CSS、XPath 子集、JSONPath、`##`、`||`、md5/encodeURI/base64/t2s、vars、getString、死循环/内存炸弹拒绝、2KB 响应摘要、zip 解压/目录读取）。
- 基准：`spikes/s2-js-host/out/bench.json`
  - 空脚本：P50 2.76ms / P90 2.99ms / max 4.60ms；
  - 死循环：3000.65ms 被中断；内存炸弹：403.79ms 被拒绝且宿主存活；
  - 跨线程取消延迟：0.21ms（阈值 ≤200ms）；
  - 20 次执行前后 VmRSS：80124→80252 KB（+128KB，+0.16%，阈值 ≤10%）；
  - `java.ajax` 本地 stub 宿主开销：P50 2.97ms / P90 3.03ms（阈值 ≤10ms）。
- 已知修复：`t2s_map` 误用 `S2T` 导致繁体不转简体的方向 bug 已修（`漢測試 → 汉测试`）。

### 11.4 用户库实测（保留为观察指标，非通过门槛）

- 样本：用户库 709 → 去重 694 → 预检可达 399（2026-12-22）。
- 结果（v3）：**109 PASS / 81 PARTIAL / 209 FAIL（27.3%）**；`missing_apis` 仅 WebView C 档 2 项；失败主因为站点/网络侧（`content skipped_toc_failed` 263、`info skipped_search_failed` 188、目录无章节、404/503/403、网络超时等）与少量 JS 异常/规则兼容。
- 口径：该指标衡量「站点当下可用性 + 引擎兼容性」的合成结果；站点侧失败不计为引擎失败，但免费源长期失效率高的事实保留为产品痛点，驱动 XY-IR 诊断、换源与离线回放（ADR-0008）。

### 11.5 后续

- XY-IR 实施时点已确定：2026-12-25 用户确认启动 `XY-PLAN-014`（`XY-ADR-0012` 修订 `XY-ADR-0008` 时点）；1.0 内 E2 落 `xy-reader-rule`（`XY-SPEC-005 v0.2`），G0-A 后由 `E6-M5` 收口（M5-5 删除旧引擎/`source_bridge`；`XY-ADR-0015`）。落地后以本契约为差分基线；R-02 XPath 与 `js_template_expr` 列入后续规则测试项。
- T3 原版 Legado 对照（2026-12-29 前）保留为 Phase 1 兼容性验证行动项。

---

## 12. v0.5：覆盖统计、L1/L2/L3 覆盖矩阵与边界用例（2026-12-25，E1 文档闸门）

> 依据：`XY-PLAN-013 v1.0（补充 2）§3.1/§5.4/§12.2（缺2、张2）`、`XY-PLAN-014 v1.0 §6`、`XY-ADR-0012`、`XY-ADR-0013`。统计口径：`corpus/private/unique.json`（4458 条去重书源，strip 判空，2026-12-25 复核）；静态初筛，最终以 S2 执行结果为准。

### 12.1 三套 JS 占比口径（并列登记，不得混用）

| 口径 | 数量 | 占比 | 判定 | 用途 |
|---|---:|---:|---|---|
| 规则字段使用 `@js:` 或 `<js>` | 1875 | 42.1% | 对 ruleSearch/Explore/BookInfo/Toc/Content/Review、searchUrl、exploreUrl、loginCheckJs、coverDecodeJs 扫描 | 规则词法器/`@js:`/`<js>` 切分与 E3 JS 宿主工作量 |
| 需 JS 非 WebView（C2） | 1892 | 42.44% | `docs/compat/corpus/20261222-200/scan.json` `by_level` | 1.0 新引擎 JS 覆盖面；WebView 类不计入 |
| 整源任意 `java.*`（非 WebView 类，原 `JS` 层） | 1229 | 27.57% | 含 `@js:` 或 `<js>`，或调用 `java.*`（非 WebView 类） | 旧分层 `JS` 层保留；与 C2 口径并存，不互相替代 |

补充事实：WebView 依赖 7 源（0.16%）；`enabledCookieJar=true` 1071 源（24.0%）；`jsLib` 非空 1 源（存在 3）；`concurrentRate` 非空 0 源（存在 151）；`@js:` 分隔符边界 333 源（7.5%）。

> 结论：1.0 的 JS 优先级由 C2 1892（42.44%）与规则字段 1875（42.1%）驱动；整源 `java.*` 1229（27.57%）不是同一口径，不得再作为“42%”或“25.7%”的唯一表述。

### 12.2 L1 / L2 / L3 通道分级与覆盖矩阵

| 级别 | 名称 | 含义 | 1.0 前（E1–E5） | 1.0 后 | 覆盖判定依据 |
|---|---|---|---|---|---|
| L0 | 默认 HTTP | `reqwest 0.12` + `tokio` + `rustls` + http2 + brotli；自建内存 `CookieStore`（按源 `enabledCookieJar`） | **做**（E4 `xy-reader-net`） | 保留 | 4458 源主通道；基础栈与挑战三分类（`Challenge`/`RateLimited`）在 E4 落地 |
| L1 | TLS 指纹档 | `wreq`（0.16.5 稳定线，桌面可选 feature，Android 不启用） | 不做（S-5b 后置） | 桌面可选 feature | 1.0 只做 HTTP 挑战三分类，不做 TLS 指纹与验证码清除 |
| L2a | 平台浏览器挑战回注 | Windows：隐藏 WebView2 sidecar 求解挑战后仅回注 clearance Cookie；Android：前台验证页 + 回注 | 已实现（Windows 待真机复核） | 保留 | **不是** 页面执行；不写登录态、不做验证码；clearance 只存内存、不落盘、不入备份/诊断 |
| L2b | WebView 页面执行（1.0 内，仅 Windows） | 复用 `browser-assist` WebView2 sidecar：URL options `webView:true`、`ruleContent.webJs`、`java.webView*`/`startBrowser*` 最小集；Linux/其他平台 `Unsupported` | 按 `XY-ADR-0021` 1.0 实施 | 保留；`getVerificationCode`/登录态/`sourceRegex` W2 | 与 L2a 端口分离；单页 ≤10s、父取消立即回收、不伪造成功 |
| L3 | 外部 solver | 桌面/服务端可选外部求解器适配 | 不做 | 后置 | 不随 1.0 发布 |

| 覆盖对象 | 覆盖量 | 1.0 处理 |
|---|---:|---|
| 纯静态规则 `STATIC` | 1761（39.50%） | L0 + `xy-reader-rule`（E2） |
| C2 需 JS 非 WebView | 1892（42.44%） | L0 + `xy-reader-rule` + `xy-reader-js`（E3，rquickjs 0.13、每 job 新 Context） |
| WebView 依赖 `WEBVIEW` / C 档 `java.webView*`、`startBrowser*`、`getVerificationCode` | 7（0.16%） | **1.0 内、仅 Windows**：`webView:true`/`webJs`/`java.webView*`/`startBrowser*` 最小集按 `XY-ADR-0021` 执行；`getVerificationCode`/登录态/`sourceRegex` 与 Linux 平台显式 `Unsupported`；不得表述为已通过 Windows 真机验收 |
| 登录/Cookie `LOGIN`（`loginUrl` 非空或 `loginUi` 非空） | 465（10.43%） | 1.0 不开放登录态；`enabledCookieJar` 仅内存 CookieJar；登录态归 P-01 安全存储（1.0 后） |
| JSON API `JSON` | 7（0.16%） | E2 `@json:`/JsonPath 覆盖 |
| 特殊编码 `ENCODING` | 989（22.18%） | E4 编码探测/转码 |

### 12.3 Rhino 范围收窄（1.0）

- 1.0 新引擎统一 `rquickjs 0.13`（`XY-ADR-0013`，S-1 验证），**不引入第二 JS 引擎**，不再以 Rhino 作为运行时；
- §10.4「Rhino 改写结论」与 §10.3「C2 冻结清单」继续作为旧 `xy-js` 宿主 API 语义与 C2 范围的依据；1.0 范围限定为 C2 非 WebView 清单（`java.*` 常用 API、`java.ajax`、`put/get`、`jsLib`）；
- Rhino 相关互操作（`Packages`/`importClass`/`JavaAdapter` 等）只按 `XY-COMPAT-001 §3.8` 与旧宿主现状行为兼容，不扩展；`java.webView*`/`startBrowser*` 按 `XY-ADR-0021` MVP 最小集进入 1.0（仅 Windows），`getVerificationCode` 与登录态仍不在 1.0 范围。

### 12.4 边界用例集（纳入 E1 200 源夹具与 E2/E3/E5 差分）

| 编号 | 边界 | 期望 |
|---|---|---|
| B-1 | `@js:` 后 200 字符内出现 `##` 或竖线连接符 `\|\|`（333 源，7.5%） | 词法器感知 JS 块与引号/括号，不误切 |
| B-2 | `###` 字面量转义、`##` 后空替换 | 按 Legado 口径编译为 `Replace` |
| B-3 | JS/正则/替换结果再被规则解析 | 每阶段二次解析上限 1 次，超限报 `Rule` 错误 |
| B-4 | `java.ajax` 内嵌请求、取消与限流 | 在 JS 线程 current-thread `block_on`，可取消，计入限流，不持许可跨等待 |
| B-5 | 含 lookaround/反向引用的正则 | 走 `fancy_regex` + 预算；超预算结构化失败，不按字面量 |
| B-6 | HTTP 403/429/503、HTML 挑战标记、TLS 握手重置 | 归 `Challenge`（不自动重试、不计源健康）；传输层连接重置归 `Network`（可重试） |
| B-7 | `@put/@get` 跨 job / 跨章节 | job 作用域隔离（每 job 清空），不写 `globalThis` |
| B-8 | `webView` 选项或 `java.webView*` | 1.0 内仅 Windows 走 `WebPageFetcher`；Linux/组件未开启/未安装/缺运行时返回 `Unsupported`/`Unavailable`（不静默回退 HTTP 或空成功）；`webView:true` 编译期不再诊断；`getVerificationCode` 仍 `Unsupported` |
| B-9 | `concurrentRate` 为 `N/ms` 形式 | 解析函数识别两种格式，但 1.0 不改库表类型（`XY-SPEC-006/007` 加注） |
| B-10 | `enabledCookieJar=true` | 内存 `CookieStore` 按源启用、不落盘；与 `java.ajax`/主客户端共享 |

### 12.5 v0.4 增补保持不变

`§11` 的 C2 范围、API 状态快照、确定性验收证据与用户库观察指标继续有效；v0.5 仅在覆盖统计口径、L1/L2/L3 与 C 档边界、Rhino 范围、边界用例上增补，不改变 C2 已冻结清单。

### 12.6 与 Legado-with-MD3 开发文档的差异登记（2026-12-25 补充 1）

> 依据：`https://hapelee.github.io/legado-with-MD3/dev/` 目录及语法、URL 参数、源字段、规则帮助、JS、XPath、正则、请求头、认证登录、发现 URL、源调试、扩展功能各页；与 `XY-SPEC-005 v0.2（校订 1）§4.1` 配套使用。**MD3 文档只用于语义核对与差异发现，不改变 C2 冻结清单与 1.0 交付范围。**

| 领域 | MD3 开发文档口径 | 1.0 兼容基线 / 明确边界 | 差异归因 |
|---|---|---|---|
| 规则语法 `%%`/`@@` | `%%` 为交替取值；`@@` 为 `{{}}` 模板内“默认规则”标志头 | 与文档一致：`%%` → `Interleave`；`@@` 仅模板标志；不得按 `Alt`/`Concat` 或顶层分隔符处理 | 文档口径；已同步 `XY-SPEC-005 §3.1/§4`（如实现不符按 `implementation_gap` 修） |
| `{{}}`/连接符/JS 位置 | URL 中 `{{}}` 只跑 JS；普通规则默认 JS，需标志切换；连接符仅同种规则且不含 JS/正则；`@js:` 仅尾部、`<js>` 任意位置；`@put/@get` 非 JS、JS 用 `java.put/get` | 1.0 按同口径静态校验并在编译期诊断 | 文档口径；E2 必须覆盖，违规即 `implementation_gap` |
| XPath | XPath 1.0 风格：13 种轴、谓语、内置函数、多路径；索引从 1 开始 | 当前只承诺旧实现子集 + S-4 结论；未支持轴/函数编译期诊断，不宣称完整 XPath | 超范围部分归 `unsupported_1_0` 或 `md3_only_deferred`（S-4 定） |
| Java 风格正则 | lookaround、反向引用、字符集、量词、内联标志等；文档列出常用正则 | 三档执行 + Java 正则特性对照表；不支持的构造编译期诊断，不静默按字面量 | 支持与否按对照表；否则 `unsupported_1_0` |
| URL 参数 | `method`、`charset`、`headers`、`body`、`webView`、`js`、`type`、`retry`、`proxy`；`<,{{page}}>` 分页简写与相对 URL 解析 | `charset/method/headers/body/js` 映射；`retry/proxy/type` 在 E4 明确映射或 `Unsupported`；`webView:true` 按 `XY-ADR-0021` 仅 Windows 走页面端口（`method/body` 与页面执行组合的支持上限由规格冻结）；`<,{{page}}>` 进模板/请求单测；相对 URL 按 `bookSourceUrl` 解析 | `webView` 已由 ADR-0021 从 `unsupported_1_0` 移入 1.0；`retry/proxy/type` 未定义即 `implementation_gap` |
| JS 运行时与宿主 API | Rhino v1.8.0，可直接访问部分 Java 类；`java.*`、`source/book/chapter/cookie/cache` API 面较宽；`jsLib` 全局共享并提示并发风险 | 1.0 统一 `rquickjs 0.13` + Rhino-lite（`XY-ADR-0013`）；C2 清单 + 旧 `xy-js` 行为为基线；清单外 API/Java 互操作显式报错；`Packages`/`importClass` 仅按旧宿主行为兼容，不扩展 | C2 外归 `unsupported_1_0`；旧行为与 MD3 不一致且属旧 bug 才归 `legacy_bug`，否则 `md3_only_deferred` |
| 登录/Cookie/WebView | CookieJar、Login UI、`loginUrl`/`loginCheckJs`、WebView 渲染、`sourceRegex` 媒体嗅探、`webJs` | 1.0 仅内存 CookieJar（按源 `enabledCookieJar`，不落盘）；登录态不开放；WebView 渲染与 `webJs` 按 `XY-ADR-0021` 仅 Windows 纳入 1.0；`sourceRegex`/登录态/`getVerificationCode` 显式 `Unsupported` | WebView/`webJs` 归 1.0（ADR-0021，待 Windows 真机复核）；`sourceRegex`/登录态归 `unsupported_1_0` 后置 |
| 五阶段外扩展 | `homepageModules`、`relatedBooks`、`bookInfoInit`、`themeAware`、字典/TTS/TXT 目录、字体解析、图片解密、`purchaseAction`、`canReName` 等 | 不进入 1.0 `xy-reader-rule` 承诺；词典走 `RealDictionaryExecutor`、订阅走 `RealFeedFetch`；`bookInfoInit`/`themeAware`/`relatedBooks`/`homepageModules` 当前 4458 源语料为 0 次出现，若出现须给 `Unsupported`/后置诊断；未知字段保留；`sourceRegex` 按上条 WebView 边界显式不支持，`webJs` 已纳入 ADR-0021 MVP | 归 `unsupported_1_0` 或 `md3_only_deferred`；不得当普通字段静默忽略 |
| 源调试页 | 搜索/发现/详情/目录/正文逐项调试、`java.log()`；无批量断言/回归语料契约 | 1.0 以 S-3 200 源差分 + R-1 验收集为主验收；调试面板/单源试跑为 `XY-PLAN-012` P-03 候选，不作为兼容完成依据 | 非 1.0 能力，`md3_only_deferred` |

**使用规则**：
1. 上表与 `XY-SPEC-005 §4.1` 冲突时以 `XY-SPEC-005` 为准并回改本表；
2. 1.0 的 S-3/S-5 差异按 `legacy_bug`、`unsupported_1_0`、`md3_only_deferred`、`implementation_gap` 四类逐条归因，不允许未解释差异；
3. MD3 文档与旧 `xy-js`/本契约观察行为不一致时，不自动改 C2 目标；先登记判定，确需变更走 `XY-ADR-0012` 评审并同步本契约与 `XY-SPEC-005`。


## 12.7 Wave 5 Step 0 核查（2026-12-29，XY-PLAN-023）

- **multipart/FormData**：语料汇总/API 清单无 `FormData`/`multipart` 命中；不提供 `FormData` 构造器，不列为 1.0 缺口。`body` 字符串 + 自定义 `Content-Type` 已覆盖手动 boundary 字符串 POST；如后续出现真实结构化需求再按无新增依赖方案补 multipart 契约。
- **zstd**：2026-12-29 已获批准启用 reqwest `zstd` feature，响应自动解压后按 `max_bytes` 流式截断（`XY-IMPL-062`）。
- **socks 代理**：2026-12-29 已获批准启用 reqwest `socks` feature，接受无凭据 `socks5://`/`socks5h://`（设置与请求级代理），`socks4`/非法仍显式 Unsupported 并回退全局策略，不静默直连（`XY-IMPL-062`）。
- **WebView/JS 挑战**：保持显式 Challenge/Unsupported 降级；用户文案提示站点要求浏览器验证且当前版本不支持自动验证；WebView 依赖与 ADR 待批准。
---

## 13. v0.5 变更记录

| 日期 | 版本 | 变更内容 | 变更人 |
|---|---|---|---|
| 2026-12-25 | v0.5 | E1 文档闸门（缺2、张2）：新增 §12——12.1 三套 JS 占比口径并列（整源 1229/27.57% vs 规则字段 1875/42.1% vs C2 1892/42.44%）；12.2 L1/L2/L3 通道分级与覆盖矩阵（L0 1.0 做、L1/L2/L3 后置；WebView 7 源 0.16% 1.0 不生效、显式 `Unsupported`；L2 ≠ C 档 `java.webView*`；CookieJar 仅内存）；12.3 Rhino 范围收窄（1.0 统一 rquickjs 0.13，不引第二引擎）；12.4 边界用例 B-1～B-10；§3.6 增 C 档 1.0 边界注；§11.5 XY-IR 时点改为 `XY-ADR-0012`（E2）；头部版本 v0.4 文件名不一致一并修正为 v0.5；v0.4 移入归档区 | 项目负责人 |
| 2026-12-25 | v0.5（补充 1） | 按 Legado-with-MD3 开发文档对照校订：新增 §12.6 MD3 文档差异登记（`%%`/`@@`、`{{}}`/连接符/JS 位置、XPath、Java 正则、URL 参数、Rhino/JS API、登录/WebView、五阶段外扩展、源调试页）；明确 MD3 文档不改变 C2 清单与 1.0 范围，差异按四分类归因；同步 `XY-SPEC-005 v0.2（校订 3）` 与四分类口径 | 项目负责人 |

| 2026-12-29 | v0.5（补充 2） | 新增 §12.7 Wave 5 Step 0 核查：multipart/FormData 不列为缺口；zstd 显式 Unsupported 守卫；socks 保持显式 Unsupported/回退全局代理；WebView 挑战保持降级与中文友好提示；未改 `Cargo.lock`/未新增依赖 | 项目负责人 |

---

## 12.8 v0.5 补充 3：WebView 1.0 内能力与 MVP 边界（2026-12-31 用户决策，2027-01-01 入档）

> 依据：`XY-ADR-0021`、`XY-PLAN-033 Part B`。本节优先于 §3.6 旧边界注、§12.2 旧“1.0 不生效”与 §12.6 对应行。

- **平台**：仅 Windows（`browser-assist` WebView2 sidecar）；Linux/其他平台固定 `Unsupported`/`Unavailable`，不新增第二套 WebView 技术栈。
- **MVP 纳入**：URL options `webView:true`（页面加载返回渲染后 HTML/最终 URL）；`ruleContent.webJs`（页面加载后执行脚本并将返回字符串作为正文规则输入）；`java.webView(html,url,js)`、`java.webViewGetSource`、`java.webViewGetOverrideUrl`、`java.getWebViewUA`；`java.startBrowser`/`startBrowserAwait`（隐藏页面加载，不弹交互窗、不等待人工验证）。
- **MVP 排除（W2 后置，显式 `Unsupported`）**：`java.getVerificationCode`、登录态/Cookie 持久化、真实外部浏览器/人工验证、`sourceRegex` 媒体嗅探。
- **端口与语义**：`WebPageFetcher`（页面执行）与 `ChallengePageSolver`（挑战 clearance 回注）分离；单页超时 `min(源剩余预算, 10s)`；父取消/停止/软截止立即 kill 回收 sidecar；失败不重试；组件未启用/未安装/运行时缺失不静默回退 HTTP。
- **测试口径**：协议与错误分支由 Linux mock 测试覆盖；真实 `webView:true`/`webJs`/`webView*` 样本与取消回收须 Windows 真机验收，未验不得写达标。

| 日期 | 版本 | 变更内容 | 变更人 |
|---|---|---|---|
| 2027-01-01 | v0.5（补充 3） | 按 `XY-ADR-0021` 将 WebView 从 1.0 外改为 1.0 内、仅 Windows；新增 §12.8 MVP 边界（含 `webJs`/`java.webView*`/`startBrowser*`，排除 `getVerificationCode`/登录态/`sourceRegex`）；同步 §3.6 注、§12.2 L2a/L2b 与覆盖行、§12.3、B-8、§12.6 URL/登录行 | 项目负责人 |
