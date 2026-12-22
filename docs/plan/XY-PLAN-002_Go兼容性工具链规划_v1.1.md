# Go 兼容性工具链规划

| 项目 | 内容 |
|---|---|
| 文档编号 | XY-PLAN-002 |
| 版本 | v1.1（S0 完成回填版） |
| 日期 | 2026-12-22 |
| 状态 | 已定稿（v1.0 评审通过；v1.1 仅回填 S0 执行结果，不改规划口径） |
| 关联文档 | XY-DESIGN-001 §2.6、§4.9；XY-PLAN-001 v1.1 S0 / S2；XY-SPIKE-S0；XY-COMPAT-001 v0.2；XY-ADR-0002（Go 只用于工具链） |
| v1.1 变更 | ① §2 增补进度列：T1、T2 的 S0 最小版已完成（2026-12-22，PASS），T3–T5 未开始；② §3.1 目录树改为 S0 实际结构（`tools/cmd/{corpus,compat-scan}`、`tools/internal/{corpus,scan}`，无第三方依赖）；③ §5.1 补实际可用参数（`--classified`/`--manifest`/`--emit-api-freq`/`--dump-api-list`），导出 `docs/compat/api-list.json`（92 项）；④ §10 依赖改为"当前仅标准库"；⑤ §9 标注 D1–D5 全部完成 |
| 定位 | 规定用 Go 编写、**不进入 App 产物**的兼容性工具链：语料采集/抽样、静态兼容扫描、差分回归、批量校验、规则调试 CLI |

---

## 1. 目标与边界

**要解决的工程问题**

1. 兼容性是项目最大风险，需要把"1000 源兼容"从口号变成可重复运行、可比较、可进入 CI 的度量。
2. 书源生态变化快，需要每周自动给出"引擎回归 vs 站点变化 vs 需 WebView"的归因。
3. Rust 侧 `java.*` 垫片与规则引擎的开发顺序，需要由真实语料的调用频次驱动，而不是凭感觉。
4. 语料与报告必须在 Windows / Linux / macOS 与 CI 上零依赖运行——Go 单文件二进制最合适。

**边界（明确不做）**

- 不进入 APK / 桌面安装包，不参与 App 运行时；
- 不实现生产级书源引擎（不替代 `xy-source`/`xy-rule`）；规则调试 CLI 只做"单条规则 + 单段 HTML/JSON"的辅助求值，用于对照；
- 不抓取受登录/付费保护的内容，不绕过任何访问控制或验证码；
- 不把抓取到的书源 JSON 提交进仓库：仓库只保存**快照清单、哈希与统计**；实际源文件放本地 `corpus/private/`（gitignore）。

**在路线图中的位置**：S0 交付 T1（采集/抽样）与 T2（静态扫描）的最小可用版；T3–T5 在 Phase 1 内补齐，Phase 2 接入每周回归与发版门禁。

---

## 2. 工具清单与职责

| 编号 | 工具 | 职责 | 交付阶段 | 关键产出 | 进度（2026-12-22） |
|---|---|---|---|---|---|
| T1 | `corpus` 语料采集与抽样 | 从公开可获取的源清单抓取、打标、分层抽样、生成快照 manifest | S0（D1–D5） | `manifest.json`（≥200 条；1.0 前扩到 1000）、分层统计 | **S0 最小版完成**（v0.1.0；快照 20261222-200，`valid: true`） |
| T2 | `compat-scan` 静态兼容扫描 | 解析每条源 JSON：提取 `java.*` 调用、规则特性、Rhino 扩展语法，估算兼容级别，统计 API 频次 | S0（D1–D5） | `scan-report.json` + `scan-report.md`、API 频次表 | **S0 最小版完成**（v0.1.0；输出 `scan.json`/`scan.md`/`api-freq.json`，新增 `--dump-api-list`） |
| T3 | `diff-runner` 差分回归 | 对同一输入，比较星阅调试 CLI 的输出与基准快照（由原版 Legado 采集或历史基准），归一化后判定 PASS/DIFF/FAIL | Phase 1 | `diff-report.md`（周报）、差异归因清单 | 未开始 |
| T4 | `validator` 批量校验 | 并发校验一批书源可用性（搜索/目录/正文抽检），限速、超时、重试策略统一 | Phase 1 | 校验报告（可用/部分可用/失效+原因） | 未开始 |
| T5 | `playground` 规则调试 CLI | 给定 URL/本地 HTML + 规则，打印中间 DOM/JSON 摘要、规则输出与耗时；输出格式与 Rust 调试台对齐 | Phase 1 | 终端/Markdown/JSON 输出 | 未开始 |

**为什么用 Go**：单文件静态二进制、跨平台交叉编译零负担、goroutine 适合并发跑源、`net/http` + `golang.org/x/net/html`（或 `goquery`）适合解析与抓取、`go test -race` 方便验证并发安全；工具不涉及 UI 与 FFI，收益最大、风险最低（见 XY-ADR-0002）。

---

## 3. 通用约定

### 3.1 仓库目录

```
tools/
  go.mod                      # module xingyue-tools（go 1.23，无第三方依赖）
  README.md                   # 命令、口径与构建说明
  cmd/
    corpus/main.go            # T1 入口（fetch / classify / sample / manifest）
    compat-scan/main.go       # T2 入口（--dump-api-list / --emit-api-freq）
    diff-runner/main.go       # T3（Phase 1 新建）
    validator/main.go         # T4（Phase 1 新建）
    playground/main.go        # T5（Phase 1 新建）
  internal/
    corpus/                   # T1 实现与单测（corpus.go / classify.go / sample.go / corpus_test.go）
    scan/                     # T2 实现与单测（apilist.go / scan.go / report.go / scan_test.go）
    diff/  validate/  ruleeval/   # T3–T5（Phase 1 新建）
  bin/                        # 构建产物（gitignore）
  testdata/                   # 小样本 HTML/JSON/源 JSON（Phase 1 按需新增）
corpus/                       # 本地数据目录（gitignore）
  private/sources/            # 原始书源 JSON
  private/unique.json         # fetch 输出（去重语料）
  work/classified.json        # classify 输出（按源明细）
  snapshots/<snapshot_id>/    # manifest.json（可提交副本放 docs/compat/corpus/<id>/）
  reports/                    # fetch-stats、<snapshot_id>/{scan.json,scan.md,api-freq.json}
docs/compat/corpus/<id>/      # 只放可提交的 manifest 摘要与统计（无书源正文）
```

### 3.2 输出与退出码

- 输出：机器可读 `*.json`（固定 schema，字段带 `schema_version`）+ 人类可读 `*.md`；同时写 stdout。
- 退出码：`0` 正常完成且未触发阈值；`2` 完成但触发失败阈值（供 CI 判定）；`1` 运行错误；`64` 参数错误。
- 所有报告头部包含：工具版本、命令、参数、生成时间、输入快照 ID/哈希、宿主平台。

### 3.3 网络与合规默认值

| 项 | 默认 | 可配 |
|---|---|---|
| 并发（全局） | 4 | `--concurrency`（上限 16） |
| 单主机并发 | 1 | `--per-host 1` |
| 单主机速率 | 1 req/s 起，最小间隔 500ms | `--rate` |
| 超时 | 连接 10s / 总 20s | `--timeout` |
| 重试 | 仅网络错误与 5xx，最多 2 次，指数退避 | `--retry` |
| 请求头 | 明确 UA（`xingyue-tools/<ver>`）+ 可选 `--header-file` | — |
| 禁止事项 | 不绕过认证/验证码/付费墙；不抓取受保护内容；不绕过站点反爬限制 | 代码评审红线 |

---

## 4. T1 `corpus` —— 语料采集与抽样

### 4.1 子命令

| 命令 | 作用 |
|---|---|
| `corpus fetch --out corpus/private/sources` | 从给定清单来源（URL 列表文件或本地目录）获取书源 JSON；按 `bookSourceUrl` 去重；规范化后保存并计算 SHA-256 |
| `corpus classify --in corpus/private/sources --out corpus/snapshots/<id>/classified.json` | 逐条判定分层标签与特征（见 §4.3 规则） |
| `corpus sample --classified ... --size 200 --seed 20261222 --out .../manifest.json` | 按分层配额确定性抽样（固定随机种子，结果可复现） |
| `corpus manifest --snapshot <id>` | 重新输出/校验 manifest（含哈希与统计） |

### 4.2 manifest schema（v1）

```json
{
  "schema_version": 1,
  "snapshot_id": "2026-12-22-200",
  "created_at": "2026-12-22T10:00:00+08:00",
  "seed": 20261222,
  "source_origin": "公开清单（URL/文件指纹）",
  "totals": { "fetched": 0, "valid_json": 0, "deduped": 0, "sampled": 0 },
  "strata": { "STATIC": 0, "JS": 0, "JSON": 0, "ENCODING": 0, "WEBVIEW": 0, "LOGIN": 0 },
  "items": [
    {
      "id": "SRC-0421",
      "name": "...",
      "url": "...",
      "group": "...",
      "hash": "sha256:...",
      "stratum": "JS",
      "strata_all": ["JS", "ENCODING"],
      "features": { "has_js": true, "uses_webview": false, "needs_login": false, "utf8_ok": false,
                    "apis_used": ["ajax", "base64Decode"], "rhino_ext_hits": 0 }
    }
  ]
}
```

### 4.3 分层判定规则（与 XY-COMPAT-001 §2.1 一致）

| 标签 | 判定要点 |
|---|---|
| `LOGIN` | `loginUrl` 非空，或脚本显式读 cookie 且源声明需登录验证 |
| `WEBVIEW` | 规则或脚本中出现 `java.webView(`、`webViewGetSource(`、`webViewGetOverrideUrl(`、`startBrowser(`、`startBrowserAwait(`、`getVerificationCode(` |
| `ENCODING` | 规则/URL options 声明非 UTF-8 `charset`，或扫描到 `gbk/gb2312/gb18030/big5` 字样 |
| `JSON` | `searchUrl`/`exploreUrl` 含 JSON 迹象或规则大量使用 `@json:` |
| `JS` | 出现 `@js:`、`<js>` 或 `java.` 且不属于 WEBVIEW 类 |
| `STATIC` | 以上均不命中 |

> 判定顺序（主标签取"最高依赖层"）：`STATIC < JS < JSON < ENCODING < WEBVIEW < LOGIN`。`strata_all` 保留全部命中标签，供 `--strata` 过滤。

### 4.4 验收（S0，PLAN-001 S0）

- 产出 ≥200 条快照（`manifest.json` + 分类统计），抽样可复现（同输入同种子同结果）；
- 每条记录具备 §4.2 字段；`items[].hash` 可校验；
- 统计输出可回答：各层数量、含 JS 占比、WebView 占比、登录占比。

---

## 5. T2 `compat-scan` —— 静态兼容扫描

### 5.1 输入 / 命令

- 实际命令（S0）：`compat-scan --classified corpus/work/classified.json --manifest corpus/snapshots/<id>/manifest.json --out corpus/reports/<id> --emit-api-freq corpus/reports/<id>/api-freq.json --top 20`
- 可选：`--api-list docs/compat/api-list.json`（由 `compat-scan --dump-api-list` 从内置清单导出，字段：`name`、`tier`、`priority`）；缺失时使用内置清单。当前导出 92 项（A 67 / B 18 / C 7），含 S0 新增的 AnalyzeRule 上下文方法（见 COMPAT-001 §3.8）与 `queryBase64TTF`。
- 说明：S0 实现中 `scan.json` 的 per-source 结果留在 `classified.json`（含 `apis_used`/`rule_features`/`warnings`），`scan.json` 输出聚合统计与 TOP N 明细；T1/T2 的其他子命令与参数见 `tools/README.md`。

### 5.2 检测项

| 类别 | 检测方法（示意） | 输出 |
|---|---|---|
| `java.*` 调用 | 正则 `java\.([A-Za-z_][A-Za-z0-9_]*)`；再对方法名归并重载 | `apis_used[]`、调用点计数 |
| 内嵌脚本 | `<js>`、`@js:` 出现次数与长度 | `js_blocks`、`js_bytes` |
| Rhino 扩展语法 | `for\s+each\s*\(`、`importClass\s*\(`、`Packages\.`、`Java\.type`、E4X 特征（按 S0 后补充） | `rhino_ext_hits` + 明细 |
| 动态页面特征 | `webView`/`startBrowser`/`getVerificationCode` | `uses_webview` |
| 编码特征 | `gbk`、`gb2312`、`gb18030`、`big5`、`charset` | `charset_hits[]` |
| 规则语法使用 | `@css:`、`@xpath:`、`@json:`、`@js:`、`&&`、`\|\|`、`##`、`{{`、`@put`/`@get`、`nextTocUrl`、`nextContentUrl` | `rule_features{}`（布尔/计数） |
| 规律风险 | 脚本长度 > 50KB、嵌套 `{{}}` 内过长脚本、异常规则（空 searchUrl 等） | `warnings[]` |

> 正则扫描是**初筛**：所有 `JAVA-*`/`RULE-*`/`WEBVIEW` 结果进入 S2 前需人工复核；扫描器只做归因辅助，不替代执行验证。

### 5.3 输出

1. `scan.json`：per-source 结果（`apis_used`、`missing_apis`、`rhino_ext_hits`、`rule_features`、`estimated_level` 及 `reasons[]`）+ 聚合统计。
2. `scan.md`：总览（快照 ID、总数、各层比例、预计兼容级别分布）+ **API 频次 TOP N 表**（`api_name`、`sources_with_call`、`call_sites`、`priority`）+ **缺失 API TOP N**（相对于当前 `api-list` 的 `status=implemented`）+ 风险 Top 20 源列表。
3. API 频次导出：`--emit-api-freq corpus/reports/<id>/api-freq.json`，供回填 XY-COMPAT-001 §2.3 / S2-B 的 TOP20 门槛。

### 5.4 验收（S0）

- 对快照 ≥200 条可在 60s 内完成扫描（不含抓取）；
- 输出 `scan.json` / `scan.md` / `api-freq.json` 三件套；
- API 频次表至少给出覆盖源数 TOP20 的方法名单（写入 COMPAT-001 v0.2 与 S2 报告）。

---

## 6. T3 `diff-runner` —— 差分回归（Phase 1 完善）

### 6.1 工作方式

- 输入：语料快照子集（`--strata`、`--ids` 或 `--file` 指定源列表）+ 基准集 + 待测命令。
- 适配器（`--adapter`）：
  - `xingyue`：调用星阅调试 CLI（`xy-cli debug --source <json> --stage search|info|toc|content --target <...> --json`，Phase 1a 提供）；
  - `snapshot`：读取基准快照目录（由原版 Legado 在固定设备/时间采集的归一化输出）；
  - `legado-adb`（可选，Phase 2）：通过 adb 驱动模拟器上的原版 Legado 执行并抓取结果。
- 比较：按环节字段比较，归一化规则写入配置（去首尾空白、合并连续空白、统一全/半角标点前的空格、去除站点动态时间戳行等），逐字段报告差异。

### 6.2 判定

| 环节 | 通过标准 |
|---|---|
| 搜索 | 基准前 10 条中，书名+作者完全匹配 ≥8 条（允许源站排序变化） |
| 详情 | `name/author/kind/coverUrl` 关键字段一致（布尔/缺失按归一化规则） |
| 目录 | 章节数一致；前 10 章与最后 10 章标题一致率 ≥90% |
| 正文 | 前 3 段文本相似度（去除空白后的字符 bigram Jaccard）≥0.90 视为一致 |
| 失败 | 任一环节得到与基准不同的"失败"归类（引擎错误、缺失 API、WebView、站点失效）时输出归因 |

### 6.3 报告与退出码

- `diff-report.md`：总通过率、按分层通过率、差异列表（源、环节、字段、基准值摘要、实测值摘要、归因建议）；
- `diff-report.json`：同结构机器可读；
- 退出码：默认 `0`；带 `--threshold`（如 `--threshold static=0.95`）时未达标返回 `2`，供 CI 门禁。

### 6.4 验收（Phase 1）

- 可对 200 源快照子集生成差分报告；
- 差异可一键导出为"待归因清单"，并区分"引擎缺陷 / 站点变化 / 需 WebView"。

---

## 7. T4 `validator` —— 批量校验（Phase 1）

- `validator --input sources.json --stages search,toc,content --out report`；
- 每源独立 goroutine + 全局限速（复用 §3.3）；单源超时（默认 30s）与全量上限（`--max-duration`）；
- 结果分类：`OK`（核心环节通过）、`PARTIAL`（部分环节通过）、`FAIL_ENGINE`（规则/API 错误）、`FAIL_SITE`（站点失效/反爬）、`NEED_WEBVIEW`、`NEED_LOGIN`、`UNREACHABLE`；
- 输出：`validator.json` + `validator.md`（可按分类筛选、失败原因聚类）；
- 不做：修改书源、自动"修复"规则（避免越权与误伤）。

---

## 8. T5 `playground` —— 规则调试 CLI（Phase 1）

| 能力 | 说明 |
|---|---|
| `playground rule --html <file> --rule <expr>` | 对本地 HTML 执行单条规则；打印：输入摘要、DOM 路径或 JSON 路径命中节点数、输出值（截断）、耗时 |
| `playground rule --url <url> --rule <expr> [--charset gbk]` | 先抓取再执行（复用 §3.3 默认策略） |
| `playground fetch --url <url> --out <file>` | 保存响应，供离线复现 |
| `playground inspect --html <file>` | 打印 DOM 结构摘要（标签计数、常见 class/id 列表），辅助手写规则 |
| `--format json` | 输出事件流 JSON，字段与 Rust 调试台事件对齐（`stage`、`rule`、`output`、`elapsed_ms`、`error`），具体 schema 在 XY-SPEC-003 中确定 |

> 求值实现是 Go 侧的**极简子集**（默认规则 + `@js`/`@json` 基础），只用于快速查看与对照；不承诺与 `xy-rule` 完全一致，差异以 `xy-rule` 为准。

---

## 9. S0 交付计划（D1–D5，对应 PLAN-001）

| 日 | 任务 | 产出 | 完成判定 |
|---|---|---|---|
| D1–D2 | `go.mod` 初始化；`corpus fetch/classify` 骨架；本地读取与规范化 | 能从给定清单读取并规范化书源 | `go test ./...` 通过；样例 20 条跑通 |
| D2–D4 | `classify` + `sample` 完成；抓取快照 ≥200（或使用本地源文件回退） | `manifest.json` + 分层统计 | 抽样可复现；字段齐全 |
| D3–D5 | `compat-scan` 完成：`java.*`、脚本、Rhino 扩展、规则特征、汇总报告 | `scan.json`、`scan.md`、`api-freq.json` | 报告含 API 频次 TOP20；耗时 <60s |
| D5 | 输出 S0 简报；把 TOP20 API 与缺失 API 回填 `XY-COMPAT-001` v0.2 | `docs/plan/spike-reports/S0.md` | 与 PLAN-001 S0 验收一致 |

**执行结果（2026-12-22）**：D1–D5 全部完成并通过验收（XY-SPIKE-S0）。语料 3 文件 → 去重 4458 条；快照 `20261222-200` 200 条（seed 20261222，manifest `valid: true`）；扫描耗时 classify 1.43 s + scan 0.06 s；输出 `scan.json`/`scan.md`/`api-freq.json`；`api-list.json` 92 项；COMPAT-001 升至 v0.2。实现与规划的偏差：仅用 Go 标准库（未引入 `golang.org/x/net`、`rate`）；无 `tools/testdata/`（单测用内联 fixture）；新增 `--dump-api-list`。

---

## 10. 依赖与不变量

- 依赖现状（v1.1）：**T1/T2 仅使用 Go 标准库**（未引入 `golang.org/x/net`、`golang.org/x/time/rate`），不引入 cgo；T3–T5 若需 HTML 解析再评估 `golang.org/x/net/html`。
- Go 版本：以 Phase 0 启动时最新稳定版为准，写入 `go.mod` 与 `docs/runbook`（XY-RUNBOOK-001）。
- 工具不读取 App 的 SQLite 数据库（只读写文件与 JSON/命令接口），避免与主程序耦合。

---

## 11. 风险与应对

| 风险 | 应对 |
|---|---|
| 公开源清单获取受限/失效 | 支持 `corpus fetch --from-dir <本地源文件夹>` 作为回退；S0 可用用户提供的本地源文件 |
| 站点变动导致源大面积失效 | 统计报告以"快照 + 固定测试目标"为准，区分站点变化与引擎回归；不承诺源长期可用 |
| 抓取被反爬拦截 | 严格限速与默认 UA；不绕过验证码；失败记入 `UNREACHABLE`；不重试风暴 |
| 扫描器正则误报 | 扫描只做初筛，S2 以实际执行为准；报告同时给"扫描结果 vs 实测结果"的混淆统计（v0.2 起） |
| Go 工具链与 Rust 调试台输出不一致 | 事件 schema 写入 XY-SPEC-003；`playground --format json` 与之对齐并由集成测试校验 |

---

## 12. 变更记录

| 日期 | 版本 | 变更内容 | 变更人 |
|---|---|---|---|
| 2026-12-22 | v1.0 | 初版：T1–T5 工具职责、目录与输出约定、网络合规默认值、T1 manifest schema 与分层判定、T2 检测项与报告、T3 差分判定、T4 校验分类、T5 调试 CLI、S0 D1–D5 交付计划、风险 | 项目负责人 |
| 2026-12-22 | v1.1 | 回填 S0 执行结果：T1/T2 最小版完成、T3–T5 未开始；目录树与命令对齐实际实现；依赖改为仅标准库；§9 标注完成并记录与规划的偏差；关联更新为 PLAN-001 v1.1 / XY-SPIKE-S0 / COMPAT-001 v0.2 | 项目负责人 |