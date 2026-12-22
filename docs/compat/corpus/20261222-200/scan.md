# 星阅 · 书源静态兼容扫描报告

| 项目 | 内容 |
|---|---|
| 工具 | compat-scan v0.1.0 |
| 生成时间 | 2026-12-22T16:06:59+08:00 |
| 语料快照 | 20261222-200（抽样 200 条） |
| 扫描范围 | 全量分类语料 4458 条（`corpus/work/classified.json`） |
| 口径 | 静态正则初筛，仅作归因与优先级参考；最终以 S2 执行结果为准（XY-COMPAT-001 §5） |

## 1. 总览

| 指标 | 数值 | 占比 |
|---|---|---|
| 语料总数（去重后） | 4458 | 100.00% |
| 含 JS 脚本（`<js>` / `@js:` / `java.*`） | 1899 | 42.60% |
| 调用 `java.*` 的源 | 720 | 16.15% |
| 依赖 WebView / 浏览器交互 | 7 | 0.16% |
| 依赖登录（loginUrl / loginUi） | 465 | 10.43% |
| 涉及非 UTF-8 字符集 | 1080 | 24.23% |
| 命中 Rhino 扩展语法 | 43 | 0.96% |

## 2. 分层分布（主标签，最高依赖层优先）

| 分层 | 数量 | 占比 |
|---|---|---|
| STATIC | 1761 | 39.50% |
| JS | 1229 | 27.57% |
| JSON | 7 | 0.16% |
| ENCODING | 989 | 22.18% |
| WEBVIEW | 7 | 0.16% |
| LOGIN | 465 | 10.43% |

## 3. 预计兼容级别分布

| 级别 | 含义 | 数量 | 占比 |
|---|---|---|---|
| C1 | 纯规则执行（无 JS） | 2559 | 57.40% |
| C2 | 需要 JS 脚本（非 WebView） | 1892 | 42.44% |
| C3 | 需要 WebView / 浏览器回退 | 7 | 0.16% |

## 4. `java.*` API 频次 TOP 20（已列入契约）

| 排名 | API | 档位 | 优先级 | 状态 | 覆盖源数 | 覆盖率 | 调用点 | 分层分布 |
|---|---|---|---|---|---|---|---|---|
| 1 | `ajax` | A | P0 | planned | 401 | 9.00% | 792 | ENCODING:57, JS:274, JSON:1, LOGIN:66, WEBVIEW:3 |
| 2 | `put` | A | P0 | planned | 230 | 5.16% | 723 | ENCODING:11, JS:154, JSON:1, LOGIN:62, WEBVIEW:2 |
| 3 | `get` | A | P1 | planned | 200 | 4.49% | 801 | ENCODING:9, JS:145, JSON:1, LOGIN:43, WEBVIEW:2 |
| 4 | `getString` | A | P0 | planned | 162 | 3.63% | 393 | ENCODING:9, JS:115, JSON:2, LOGIN:34, WEBVIEW:2 |
| 5 | `timeFormat` | A | P1 | planned | 111 | 2.49% | 192 | JS:79, JSON:3, LOGIN:29 |
| 6 | `log` | A | P0 | planned | 69 | 1.55% | 163 | ENCODING:11, JS:47, JSON:1, LOGIN:9, WEBVIEW:1 |
| 7 | `getElements` | A | P1 | planned | 61 | 1.37% | 98 | ENCODING:7, JS:41, LOGIN:10, WEBVIEW:3 |
| 8 | `base64Decode` | A | P0 | planned | 47 | 1.05% | 64 | ENCODING:1, JS:35, JSON:1, LOGIN:7, WEBVIEW:3 |
| 9 | `md5Encode` | A | P0 | planned | 46 | 1.03% | 598 | JS:45, LOGIN:1 |
| 10 | `aesBase64DecodeToString` | A | P2 | planned | 33 | 0.74% | 51 | JS:32, LOGIN:1 |
| 11 | `setContent` | A | P1 | planned | 31 | 0.70% | 47 | ENCODING:6, JS:9, LOGIN:13, WEBVIEW:3 |
| 12 | `getElement` | A | P1 | planned | 24 | 0.54% | 40 | ENCODING:5, JS:8, LOGIN:9, WEBVIEW:2 |
| 13 | `encodeURI` | A | P1 | planned | 20 | 0.45% | 65 | ENCODING:4, JS:14, WEBVIEW:2 |
| 14 | `getStringList` | A | P1 | planned | 19 | 0.43% | 36 | ENCODING:3, JS:7, LOGIN:9 |
| 15 | `base64DecodeToByteArray` | A | P1 | planned | 12 | 0.27% | 172 | JS:12 |
| 16 | `base64Encode` | A | P0 | planned | 12 | 0.27% | 36 | ENCODING:3, JS:5, LOGIN:4 |
| 17 | `toast` | A | P2 | planned | 12 | 0.27% | 22 | ENCODING:1, JS:7, LOGIN:2, WEBVIEW:2 |
| 18 | `post` | A | P0 | planned | 9 | 0.20% | 9 | JS:4, LOGIN:4, WEBVIEW:1 |
| 19 | `refreshTocUrl` | A | P2 | planned | 9 | 0.20% | 9 | JS:3, LOGIN:6 |
| 20 | `toNumChapter` | A | P2 | planned | 7 | 0.16% | 18 | ENCODING:2, JS:5 |

## 5. 未列入契约的 `java.*` 方法

> 这些方法出现在语料中但不在 XY-COMPAT-001 §3 的清单内，需在 v0.2 核对原版源码后决定归类（可能属于登录上下文或旧版 API）。

| API | 覆盖源数 | 覆盖率 | 调用点 | 分层分布 |
|---|---|---|---|---|
| `base64Decoder` | 1 | 0.02% | 1 | JS:1 |
| `refreshBookUrl` | 1 | 0.02% | 1 | ENCODING:1 |

## 6. 按档位汇总（API 覆盖）

| 档位 | 清单 API 数 | 语料中出现的 API 数 | P0 清单/出现 | P1 清单/出现 | 调用点 |
|---|---|---|---|---|---|
| A | 67 | 38 | 12 / 12 | 22 / 13 | 4410 |
| B | 18 | 1 | 1 / 0 | 1 / 0 | 1 |
| C | 7 | 4 | 0 / 0 | 1 / 1 | 7 |

## 7. Rhino 扩展语法

命中源数 43，总命中 519 处。

| 模式 | 命中处数 |
|---|---|
| Packages | 512 |
| importClass | 7 |

## 8. 高风险源 TOP 20（启发式评分，供 S2 抽样与兼容专项参考）

| # | ID | 书源名 | 分层 | 级别 | 评分 | 风险因素 |
|---|---|---|---|---|---|---|
| 1 | SRC-2174 | 🐣晋江百合 | LOGIN | C2 | 57 | 依赖登录；Rhino 扩展 4 处；JS 体积 25.3KB；调用 API 8 个 |
| 2 | SRC-2175 | 🐣晋江言情 | LOGIN | C2 | 55 | 依赖登录；Rhino 扩展 4 处；JS 体积 21.5KB；调用 API 8 个 |
| 3 | SRC-1089 | 💰晋江文学 | LOGIN | C2 | 50 | 依赖登录；JS 体积 56.6KB；调用 API 7 个；警告: [js_bytes_gt_50k] |
| 4 | SRC-1091 | 晋江[网页] | LOGIN | C2 | 50 | 依赖登录；JS 体积 56.5KB；调用 API 6 个；警告: [js_bytes_gt_50k] |
| 5 | SRC-1093 | 💵 晋江[言情标签] | LOGIN | C2 | 50 | 依赖登录；JS 体积 57.1KB；调用 API 7 个；警告: [js_bytes_gt_50k] |
| 6 | SRC-4453 | 通用书源 | LOGIN | C2 | 50 | 依赖登录；JS 体积 33.7KB；调用 API 6 个；警告: [no_search_and_explore] |
| 7 | SRC-4434 | 多吉搜书 | LOGIN | C2 | 45 | 依赖登录；JS 体积 35.7KB；调用 API 6 个 |
| 8 | SRC-4436 | 必应搜书 | LOGIN | C2 | 45 | 依赖登录；JS 体积 35.6KB；调用 API 6 个 |
| 9 | SRC-4438 | 搜狗搜书 | LOGIN | C2 | 45 | 依赖登录；JS 体积 35.6KB；调用 API 6 个 |
| 10 | SRC-4350 | 🚬 秋日蝉鸣 | WEBVIEW | C3 | 44 | WebView/浏览器 API；JS 体积 8.6KB；调用 API 7 个 |
| 11 | SRC-1946 | 123读书 | WEBVIEW | C3 | 41 | WebView/浏览器 API；JS 体积 2.4KB；调用 API 10 个 |
| 12 | SRC-0291 | 海棠书屋2 | WEBVIEW | C3 | 40 | WebView/浏览器 API；JS 体积 1.9KB；调用 API 6 个 |
| 13 | SRC-0321 | 移动阅读·出版 | LOGIN | C2 | 40 | 依赖登录；JS 体积 185.3KB；警告: [js_bytes_gt_50k] |
| 14 | SRC-0322 | 📚 移动阅读 | LOGIN | C2 | 40 | 依赖登录；JS 体积 185.3KB；警告: [js_bytes_gt_50k] |
| 15 | SRC-0325 | 移动阅读 m | LOGIN | C2 | 40 | 依赖登录；JS 体积 185.3KB；警告: [js_bytes_gt_50k] |
| 16 | SRC-4451 | 🎉 西瓜小说 | JS | C2 | 40 | Rhino 扩展 49 处；JS 体积 38.7KB；调用 API 6 个 |
| 17 | SRC-2176 | 晋江[m] | LOGIN | C2 | 37 | 依赖登录；JS 体积 14.6KB；调用 API 8 个 |
| 18 | SRC-2179 | 晋江🔸阅读 | LOGIN | C2 | 37 | 依赖登录；Rhino 扩展 4 处；JS 体积 5.2KB |
| 19 | SRC-4432 | 🎨 久久漫画 | LOGIN | C2 | 35 | 依赖登录；JS 体积 38.3KB |
| 20 | SRC-0256 | 雅谷中文 | LOGIN | C2 | 34 | 依赖登录；JS 体积 28.0KB |

## 9. 警告计数

| 警告 | 源数 |
|---|---|
| js_bytes_gt_50k | 8 |
| no_search_and_explore | 347 |

## 10. 回填建议（自动生成）

- **S2-B 的 TOP20 高频方法**（按覆盖源数）：`ajax`(401)、`put`(230)、`get`(200)、`getString`(162)、`timeFormat`(111)、`log`(69)、`getElements`(61)、`base64Decode`(47)、`md5Encode`(46)、`aesBase64DecodeToString`(33)、`setContent`(31)、`getElement`(24)、`encodeURI`(20)、`getStringList`(19)、`base64DecodeToByteArray`(12)、`base64Encode`(12)、`toast`(12)、`post`(9)、`refreshTocUrl`(9)、`toNumChapter`(7)
- **P0 API 在语料中出现**（12 个）：ajax、put、getString、log、base64Decode、md5Encode、base64Encode、post、getCookie、connect、md5Encode16、htmlFormat
- **P0 API 未出现**（1 个，S2 可后置验证）：importScript
- 未列入契约但出现的 API：2 个（见 §5），需在 XY-COMPAT-001 v0.2 核对归类。
