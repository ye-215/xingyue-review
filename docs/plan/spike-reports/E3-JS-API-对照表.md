# E3 JS API 对照表（Legado `java.*` 92 项）v1.0

> 日期：2026-12-25｜依据：`docs/compat/api-list.json`（92 项：A 67 / B 18 / C 7）+ `docs/compat/corpus/20261222-200/scan.json` `api_freq`（200 源样本 4458 源统计）。
> 实现：`crates/xy-reader-js`（prelude + `src/host/*`）；测试证据见 `XY-IMPL-035` 与 `docs/test/evidence/engine-slice/e3/`。
> 口径：支持=新宿主体内可与旧 `xy-js` 等价调用并以测试/结构核对；不支持=按 `XY-COMPAT-001 v0.5 §11.1/§11.2` 已登记的 C3/后置项（A 5 项移入 C3、B 的 RAR 3 项列 C3、C 档 WebView 7 项），调用返回明确错误（`unsupported_api` / `webview_unavailable`），不静默成功。

## 1. 汇总

| 档位 | 清单数 | 支持 | 不支持（已登记） | 说明 |
|---|---|---|---|---|
| A | 67 | 62 | 5 | 非对称加密/签名 + TTF（1.0 非目标） |
| B | 18 | 15 | 3 | RAR 解压/读取（未引入 RAR 解码，1.0 后置） |
| C | 7 | 0 | 7 | WebView/浏览器交互（`webview_unavailable`，C 档） |
| 合计 | 92 | 77 | 15 | 缺口全部登记，无未解释缺口 |

口径补充：`XY-COMPAT-001 §11.2` 的 C2 承诺数为 A 62/67、B 15/18；本表 A 62/67、B 15/18、C 0/7 与该快照一致。

额外基础：`Packages` / `importClass` / `importPackage` / `JavaImporter` 可用（最小 Rhino 桥：javax.crypto Cipher、android.util.Base64、java.lang.String、java.util.ArrayList/HashMap）；`org.jsoup.Jsoup`/`Parser.parseHtml/parseJson/parseXml` 可用；未列入最小桥的 `Packages.*` 访问给出 `rhino_java_interop_unavailable`（见 `pool_core.rs` 用例）。

## 2. 逐项对照（按清单顺序）

| # | API | 档位 | 优先级 | 语料源数（200样本/4458源） | 调用点 | 状态 | 备注 |
|---|---|---|---|---|---|---|---|
| 1 | `ajax` | A | P0 | 401 | 792 | ✅ 支持 | 网络 |
| 2 | `ajaxAll` | A | P1 | 1 | 1 | ✅ 支持 | 网络 |
| 3 | `connect` | A | P0 | 4 | 4 | ✅ 支持 | 网络 |
| 4 | `get` | A | P1 | 200 | 801 | ✅ 支持 | 网络 |
| 5 | `head` | A | P2 | 6 | 6 | ✅ 支持 | 网络 |
| 6 | `post` | A | P0 | 9 | 9 | ✅ 支持 | 网络 |
| 7 | `getCookie` | A | P0 | 7 | 7 | ✅ 支持 | 网络 |
| 8 | `getWebViewUA` | A | P1 | 0 | 0 | ✅ 支持 | 支持；返回固定 DEFAULT_UA（非真实 WebView UA） |
| 9 | `base64Decode` | A | P0 | 47 | 64 | ✅ 支持 | 编码 |
| 10 | `base64DecodeToByteArray` | A | P1 | 12 | 172 | ✅ 支持 | 编码 |
| 11 | `base64Encode` | A | P0 | 12 | 36 | ✅ 支持 | 编码 |
| 12 | `hexDecodeToByteArray` | A | P1 | 0 | 0 | ✅ 支持 | 编码 |
| 13 | `hexDecodeToString` | A | P1 | 0 | 0 | ✅ 支持 | 编码 |
| 14 | `hexEncodeToString` | A | P1 | 0 | 0 | ✅ 支持 | 编码 |
| 15 | `strToBytes` | A | P1 | 0 | 0 | ✅ 支持 | 编码 |
| 16 | `bytesToStr` | A | P1 | 0 | 0 | ✅ 支持 | 编码 |
| 17 | `encodeURI` | A | P1 | 20 | 65 | ✅ 支持 | 编码 |
| 18 | `htmlFormat` | A | P0 | 1 | 1 | ✅ 支持 | 编码 |
| 19 | `t2s` | A | P1 | 0 | 0 | ✅ 支持 | 文本 |
| 20 | `s2t` | A | P1 | 1 | 1 | ✅ 支持 | 文本 |
| 21 | `timeFormatUTC` | A | P2 | 2 | 8 | ✅ 支持 | 时间 |
| 22 | `timeFormat` | A | P1 | 111 | 192 | ✅ 支持 | 时间（S0 复核上调：覆盖 111 源） |
| 23 | `toNumChapter` | A | P2 | 7 | 18 | ✅ 支持 | 文本 |
| 24 | `randomUUID` | A | P2 | 3 | 3 | ✅ 支持 | 标识 |
| 25 | `androidId` | A | P2 | 0 | 0 | ✅ 支持 | 支持；返回固定占位值（与旧实现一致） |
| 26 | `md5Encode` | A | P0 | 46 | 598 | ✅ 支持 | 摘要 |
| 27 | `md5Encode16` | A | P0 | 2 | 2 | ✅ 支持 | 摘要 |
| 28 | `digestHex` | A | P1 | 1 | 2 | ✅ 支持 | 摘要 |
| 29 | `digestBase64Str` | A | P1 | 0 | 0 | ✅ 支持 | 摘要 |
| 30 | `HMacHex` | A | P1 | 2 | 16 | ✅ 支持 | 摘要 |
| 31 | `HMacBase64` | A | P1 | 0 | 0 | ✅ 支持 | 摘要 |
| 32 | `createSymmetricCrypto` | A | P1 | 3 | 6 | ✅ 支持 | 加密 |
| 33 | `createAsymmetricCrypto` | A | P2 | 0 | 0 | ❌ 不支持 | 不支持；替代：createSymmetricCrypto 或 JS 内实现（C 档登记后置） |
| 34 | `createSign` | A | P2 | 0 | 0 | ❌ 不支持 | 不支持；替代：createSymmetricCrypto 或 JS 内实现（C 档登记后置） |
| 35 | `aesDecodeToByteArray` | A | P2 | 0 | 0 | ✅ 支持 | 弃用 |
| 36 | `aesDecodeToString` | A | P2 | 0 | 0 | ✅ 支持 | 弃用 |
| 37 | `aesDecodeArgsBase64Str` | A | P2 | 0 | 0 | ✅ 支持 | 弃用 |
| 38 | `aesBase64DecodeToByteArray` | A | P2 | 0 | 0 | ✅ 支持 | 弃用 |
| 39 | `aesBase64DecodeToString` | A | P2 | 33 | 51 | ✅ 支持 | 弃用 |
| 40 | `aesEncodeToByteArray` | A | P2 | 0 | 0 | ✅ 支持 | 弃用 |
| 41 | `aesEncodeToString` | A | P2 | 0 | 0 | ✅ 支持 | 弃用 |
| 42 | `aesEncodeToBase64ByteArray` | A | P2 | 0 | 0 | ✅ 支持 | 弃用 |
| 43 | `aesEncodeToBase64String` | A | P2 | 1 | 1 | ✅ 支持 | 弃用 |
| 44 | `aesEncodeArgsBase64Str` | A | P2 | 0 | 0 | ✅ 支持 | 弃用 |
| 45 | `desDecodeToString` | A | P2 | 0 | 0 | ✅ 支持 | 弃用 |
| 46 | `desBase64DecodeToString` | A | P2 | 0 | 0 | ✅ 支持 | 弃用 |
| 47 | `desEncodeToString` | A | P2 | 0 | 0 | ✅ 支持 | 弃用 |
| 48 | `desEncodeToBase64String` | A | P2 | 2 | 8 | ✅ 支持 | 弃用 |
| 49 | `tripleDESDecodeStr` | A | P2 | 0 | 0 | ✅ 支持 | 弃用 |
| 50 | `tripleDESDecodeArgsBase64Str` | A | P2 | 0 | 0 | ✅ 支持 | 弃用 |
| 51 | `tripleDESEncodeBase64Str` | A | P2 | 0 | 0 | ✅ 支持 | 弃用 |
| 52 | `tripleDESEncodeArgsBase64Str` | A | P2 | 0 | 0 | ✅ 支持 | 弃用 |
| 53 | `queryTTF` | A | P2 | 4 | 5 | ❌ 不支持 | 不支持；保留原字体/忽略（C 档登记后置） |
| 54 | `queryBase64TTF` | A | P2 | 3 | 3 | ❌ 不支持 | 不支持；保留原字体/忽略（C 档登记后置） |
| 55 | `replaceFont` | A | P2 | 4 | 4 | ❌ 不支持 | 不支持；保留原字体/忽略（C 档登记后置） |
| 56 | `put` | A | P0 | 230 | 723 | ✅ 支持 | AnalyzeRule 上下文 |
| 57 | `getString` | A | P0 | 162 | 393 | ✅ 支持 | AnalyzeRule 上下文 |
| 58 | `getStringList` | A | P1 | 19 | 36 | ✅ 支持 | AnalyzeRule 上下文 |
| 59 | `getElement` | A | P1 | 24 | 40 | ✅ 支持 | AnalyzeRule 上下文 |
| 60 | `getElements` | A | P1 | 61 | 98 | ✅ 支持 | AnalyzeRule 上下文 |
| 61 | `setContent` | A | P1 | 31 | 47 | ✅ 支持 | AnalyzeRule 上下文 |
| 62 | `refreshTocUrl` | A | P2 | 9 | 9 | ✅ 支持 | AnalyzeRule 上下文 |
| 63 | `toURL` | A | P2 | 0 | 0 | ✅ 支持 | URL |
| 64 | `log` | A | P0 | 69 | 163 | ✅ 支持 | 调试 |
| 65 | `logType` | A | P2 | 0 | 0 | ✅ 支持 | 调试 |
| 66 | `toast` | A | P2 | 12 | 22 | ✅ 支持 | 调试 |
| 67 | `longToast` | A | P2 | 2 | 3 | ✅ 支持 | 调试 |
| 68 | `importScript` | B | P0 | 0 | 0 | ✅ 支持 | 脚本 |
| 69 | `cacheFile` | B | P1 | 0 | 0 | ✅ 支持 | 缓存 |
| 70 | `downloadFile` | B | P2 | 0 | 0 | ✅ 支持 | 缓存 |
| 71 | `getFile` | B | P2 | 0 | 0 | ✅ 支持 | 文件 |
| 72 | `readFile` | B | P2 | 0 | 0 | ✅ 支持 | 文件 |
| 73 | `readTxtFile` | B | P2 | 0 | 0 | ✅ 支持 | 文件 |
| 74 | `deleteFile` | B | P2 | 0 | 0 | ✅ 支持 | 文件 |
| 75 | `unzipFile` | B | P2 | 0 | 0 | ✅ 支持 | 压缩 |
| 76 | `un7zFile` | B | P2 | 0 | 0 | ✅ 支持 | 压缩 |
| 77 | `unrarFile` | B | P2 | 0 | 0 | ❌ 不支持 | 不支持（登记例外）；替代：unzipFile/un7zFile/unArchiveFile |
| 78 | `unArchiveFile` | B | P2 | 0 | 0 | ✅ 支持 | 压缩 |
| 79 | `getTxtInFolder` | B | P2 | 0 | 0 | ✅ 支持 | 压缩 |
| 80 | `getZipStringContent` | B | P2 | 1 | 1 | ✅ 支持 | 压缩 |
| 81 | `getZipByteArrayContent` | B | P2 | 0 | 0 | ✅ 支持 | 压缩 |
| 82 | `getRarStringContent` | B | P2 | 0 | 0 | ❌ 不支持 | 不支持（登记例外）；替代：getZipStringContent/get7zStringContent |
| 83 | `getRarByteArrayContent` | B | P2 | 0 | 0 | ❌ 不支持 | 不支持（登记例外）；替代：getZipByteArrayContent/get7zByteArrayContent |
| 84 | `get7zStringContent` | B | P2 | 0 | 0 | ✅ 支持 | 压缩 |
| 85 | `get7zByteArrayContent` | B | P2 | 0 | 0 | ✅ 支持 | 压缩 |
| 86 | `webView` | C | P1 | 1 | 1 | ❌ 不支持 | 不支持；显式 webview_unavailable，不触达交互验证（C 档） |
| 87 | `webViewGetSource` | C | P2 | 0 | 0 | ❌ 不支持 | 不支持；显式 webview_unavailable，不触达交互验证（C 档） |
| 88 | `webViewGetOverrideUrl` | C | P2 | 0 | 0 | ❌ 不支持 | 不支持；显式 webview_unavailable，不触达交互验证（C 档） |
| 89 | `startBrowser` | C | P2 | 2 | 2 | ❌ 不支持 | 不支持；显式 webview_unavailable，不触达交互验证（C 档） |
| 90 | `startBrowserAwait` | C | P2 | 1 | 1 | ❌ 不支持 | 不支持；显式 webview_unavailable，不触达交互验证（C 档） |
| 91 | `getVerificationCode` | C | P2 | 3 | 3 | ❌ 不支持 | 不支持；显式 webview_unavailable，不触达交互验证（C 档） |
| 92 | `openUrl` | C | P2 | 0 | 0 | ❌ 不支持 | 不支持；显式 webview_unavailable，不触达交互验证（C 档） |

## 3. 不支持项与替代/后置

- **非对称加密/签名/TTF（5 项）**：`createAsymmetricCrypto`/`createSign`/`queryTTF`/`queryBase64TTF`/`replaceFont`，调用即 `unsupported_api`；1.0 书源主链路不影响，列入 1.0 后候选。
- **RAR（3 项）**：`unrarFile`/`getRarStringContent`/`getRarByteArrayContent`，错误 `unknown_host_api`/`unsupported_api`，替代为 ZIP/7z/unArchiveFile；1.0 后评估引入 RAR 解码。
- **WebView/浏览器（7 项，C 档）**：`webView`/`webViewGetSource`/`webViewGetOverrideUrl`/`startBrowser`/`startBrowserAwait`/`getVerificationCode`/`openUrl`，统一 `webview_unavailable` 且记录 `webview_calls` 诊断；不自动触发交互验证，挑战按 `Challenge` 错误返回。
- **行为差异说明**：`java.ajax` 的 401 与旧 `xy-js` 一致（返回 status/body，不重试、不当作 Challenge，见 Host 本地回环用例）；`getWebViewUA` 为固定 UA；`androidId` 为固定占位；`t2s/s2t` 由 `dispatch_crypto` 先命中实现（`UNSUPPORTED_APIS` 中遗留条目不影响实际调用）。
