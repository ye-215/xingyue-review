# XY-ENG-002：架构门禁与 CI 检查规范 v1.1

| 项目 | 内容 |
|---|---|
| 编号 | XY-ENG-002 |
| 版本 | v1.1 |
| 日期 | 2026-12-25 |
| 状态 | 现行工程规范；2026-12-25 已落地切片级 `tools/ui_gate.py`（R2-06）与引擎切片门禁 `tools/engine_gate.py`（E1，`XY-PLAN-014`），其余按本文分阶段实施 |
| 适用范围 | 根 workspace `crates/*`、独立 workspace `apps/reader-desktop`、后续 `apps/<platform>` |
| 上位依据 | `XY-ARCH-003 v1.1` §5/§12、`XY-ARCH-004 v1.0` §6/§12、`XY-ARCH-007 v1.3`、`XY-ARCH-008 v1.0`、`XY-ARCH-009 v1.0`、`XY-ENG-001 v1.1`、`XY-ADR-0012`、`XY-ADR-0013`、`XY-ADR-0015` |
| 配套文档 | `XY-ARCH-010 v1.1`、`XY-ARCH-011 v1.1`、`XY-SPEC-003 v1.5`、`XY-PLAN-013 v1.0（补充 4）`、`XY-PLAN-014 v1.0（补充 2）`、`XY-ARCH-007 v2.0` |

> **M5 口径注记（2026-12-25 立注，2026-12-27 M5-4 后更新）**：本文正文的依赖矩阵与 allowlist 是 E1–E5 的门禁基线；当前 `engine_gate` 已升至 **v1.6（members=15：11 目标 `xy-reader-*` + `apps/xy-doctor` + 3 spike；`apps/reader-desktop` 为独立 workspace 由壳层检查覆盖）**，M5-4 的 `text/local/render` 与 M5-6 目标矩阵均已纳入检查（见下方 M5-6 记录）。1.0 已纳入完整 M0–M5，M5-6 已按 `XY-PLAN-014 §6.2`/`XY-ARCH-007 v2.0 §2.8` 扩写为 **11 个目标 `xy-reader-*` + `apps/reader-desktop`/`apps/xy-doctor`** 检查（`xy-reader-app` 默认只依赖 `xy-reader-model`，optional 仅 `test-support`；旧 `xy-*` 边在 M5-5 后为 0；平台外无 `cfg(target_os)`；迁移旧文件按长度棘轮）。门禁不降低，旧边不得以本文旧矩阵为依据恢复。
>
> **M5-5 旧边退场记录（2026-12-27，`task/m5-5-417d314`，`f98d456`，`XY-IMPL-056`，`remote-m5-5.md`）**：`tools/engine_gate.py` 已升 **v1.5（members=14：9 引擎 crate + `app` + `platform` + 3 spike，errors=0 warnings=0）**；G1 白名单收紧为 11 新 `xy-reader-*` + spikes，`LEGACY_ENGINE_CARRIERS` 置空、`LEGACY_TOOLCHAIN` 由放行白名单改为残留黑名单（移除误含的 `xy-reader-platform`，新增 `PLATFORM_CRATE`）；G7 要求任何成员（含 `apps/reader-slice` 与 `xy-reader-app` 的 `test-support` 可选依赖）对旧引擎/旧工具链依赖边为 0。§2.3 中 `xy-reader-platform -> xy-domain/xy-net/xy-source/xy-js/xy-rule` 过渡边与 `xy-reader-platform -> xy-reader-data` 历史边**均已到期清零**（旧 `source_bridge` 与 11 个旧 crate 已删除，`cargo tree` 旧 `xy-*` 命中 0）；这些 allowlist 行仅作历史基线快照保留，不得用于放行任何新边。M5-6 将按目标 11 crate + 2 壳扩写门禁与 CI。

> **M5-6 目标矩阵与门禁扩写记录（2026-12-27，`task/m5-6-8fe4252`，`XY-IMPL-057`，`remote-m5-6.md`）**：`tools/engine_gate.py` 升 **v1.6（members=15：11 目标 `xy-reader-*` + `apps/xy-doctor` + 3 spike；`apps/reader-desktop` 为独立 workspace 由壳层检查覆盖；errors=0 warnings=0）**。目标矩阵：`xy-reader-model` 零内部依赖；`rule/js/net/store/text/local` → `model`；`render` → `model + text`（M5-4 排版依赖已登记）；`source` → `model + rule`；`platform` → `model + text`（M5-4 字体注册表实际依赖已登记；计划允许的 `net`/`store` 方向保留在 allowlist）；`xy-reader-app` 默认只依赖 `model`（8 个 optional 实现依赖只允许 `test-support` 非默认 feature 启用）；壳层 `apps/reader-desktop` 与 `apps/xy-doctor` 可依赖 11 目标 crate，旧 `xy-*` 边为 0。G4 平台外 `cfg(target_os)` 为 0（桌面壳字体选择器已迁入 `xy-reader-platform::fonts::pick_font_file`）；G5 新文件 ≤400 行 + 迁移旧文件棘轮（33 项登记）；G6 禁 `utils/helpers/common/misc`（`xy-reader-app/tests/common` 已改名 `support`）；G9 旧 crate 目录与 `apps/reader-slice` 不存在。`tools/ui_gate.py` 路径切到 `apps/reader-desktop`（`app.slint=741`，0/0）。`.github/workflows/ci.yml` 已加入 `apps/reader-desktop` 与 `xy-doctor` 的 fmt/build/test、`ui_gate`、`engine_gate`；**仓库仍无托管 GitHub Actions 实跑，不得声称已由 CI 验证**；M5-6 在本机逐条执行等价命令并留证（根 step 因 root 权限 1 项失败，已用 `nobody` 复验同一二进制 7/7 通过；桌面壳 24/2 ignored；`xy-doctor` 7/7；bench 9 项通过；fixture 无私有语料跳过）。

> **engine_gate 基线清理记录（2026-12-31，`XY-PLAN-031` / `XY-IMPL-088`，CI run `52892511489`）**：G5 迁移旧文件棘轮条目由 33 项降为 **31 项**——`crates/xy-reader-app/src/features/explore/feature.rs`（746→127，拆分 `feature/{books,entries,selection}.rs`）与 `apps/reader-desktop/src/bindings/explore.rs`（1010→242，拆分 `explore/{callbacks,editor,models,spawn}.rs`）均已降到 ≤400 并从 `MIGRATED_OVER_400` 删除；同时 `xy-reader-net/src/client.rs`（423→377 + `client/proxy_cache.rs` 57）与 `xy-reader-platform/src/browser/assist.rs`（486→369 + `assist/tests.rs` 116）满足新文件 ≤400。`tools/engine_gate.py` 规则、阈值与其他基线条目未改；`engine_gate v1.6` 本地与 CI 均为 `errors=0 warnings=0`。以上记录追加于 M5-6 历史快照之后，不修改原“33 项登记”历史表述。

---

## 0. 目的与原则

架构文档里的“必须/禁止”必须能被检查，否则只能靠记忆。本文把分层、依赖矩阵、边界与 UI 规范落成可执行门禁。

原则：

> **原则先行、门禁随后；先冻结基线，再只降不升；例外必须有 ADR、有期限、有退出条件。**

- 本文不新增架构原则，只把已有原则映射为检查项；
- 门禁失败必须可复现，命令与输出写入评审/实现记录；
- 旧 `apps/android`、旧 `xy-*` 不要求立刻清零，但新增违规必须阻断；
- 当前仓库已有**命令清单骨架** `.github/workflows/ci.yml`（尚未在托管 CI 实跑，不能写成“已由 CI 验证”）；本地已有切片级 UI 门禁 `tools/ui_gate.py`（检查 `apps/reader-desktop` 依赖、吞错、`#![allow(dead_code)]`、根硬编码纸色、除 `ui/theme.slint` 外硬编码颜色与 `font-size: Npx` 字号字面量，以及 `app.slint` 冻结行数）与引擎门禁 `tools/engine_gate.py` v1.6（members=15：11 目标 `xy-reader-*` + `apps/xy-doctor` + 3 spike，`apps/reader-desktop` 独立 workspace 由壳层检查覆盖；目标矩阵/行长/边界/旧边 0 已落地，0/0）；其余层仍按人工检查单推进。`.github/workflows/ci.yml` 命令清单已同步 2 壳，但仓库仍无托管 CI 实跑，不得声称已由 CI 验证（M5-6 本机等价命令日志见 `remote-m5-6-ci-*.txt`）。

---

## 1. 门禁分层

| 层级 | 何时运行 | 目标 | 阻断方式 |
|---|---|---|---|
| L0 基础健康 | 每次提交/本地 | 格式化、编译、测试通过 | 硬阻断 |
| L1 依赖边界 | 每次提交/CI | Core/Data/Platform/Feature/Host/App 依赖方向 | 硬阻断（棘轮例外） |
| L2 代码纯度 | 每次提交/CI | 禁止类型/库穿透、直接存储/网络访问、吞错 | 硬阻断（新增） |
| L3 UI 边界 | UI 变更/CI | Slint 不写业务、不绕 Binder、页面不堆布尔路由 | 硬阻断（新增） |
| L4 规模与演进 | 合并前/周检 | 大文件、大 UseCase/State、迁移与重复代码告警 | 告警 + 棘轮 |
| L5 架构人工评审 | PR 评审 | 新边界、新端口、新平台、新目录、ADR 例外 | 评审阻断 |

---

## 2. 依赖矩阵与检查口径

### 2.1 当前基线依赖（必须保持一致）

```text
apps/reader-slice / 后续 apps/<platform>
        ├── xy-reader-host
        ├── xy-reader-feature（通过 Host，不直接依赖 Data/Platform）
        └── UI 框架（仅 App Shell）

xy-reader-host
        ├── xy-reader-core
        ├── xy-reader-data
        ├── xy-reader-platform
        └── xy-reader-feature

xy-reader-feature ──▶ xy-reader-core（唯一业务依赖；不得依赖 Data/Platform/UI）
xy-reader-data    ──▶ xy-reader-core（可依赖 serde/regex 等纯库）
xy-reader-platform──▶ xy-reader-core、xy-reader-data（仅实现数据源/Store 端口）
xy-reader-core    ──▶ 仅批准的纯库（当前：serde、thiserror、uuid）
```

**1.0 前引擎切片依赖矩阵（`XY-PLAN-014` E1–E5，`XY-ADR-0012` / `XY-ARCH-007 v1.3 §2.7`）**：

```text
xy-reader-model    ──▶ 无内部依赖（零 I/O；纯模型/错误/ports）
xy-reader-rule     ──▶ xy-reader-model
xy-reader-js       ──▶ xy-reader-model（经端口使用 HttpFetcher/CookieStore/RuleBridge；过渡适配只在 xy-reader-host）
xy-reader-net      ──▶ xy-reader-model
xy-reader-source   ──▶ xy-reader-model + xy-reader-rule（网络/JS/缓存经 HttpFetcher/JsEvaluator/SourceCache 端口注入；dev-dependencies 含 xy-reader-js 仅测试）
Host 过渡装配（E5）──▶ xy-reader-source + regex（host 内部 EngineBackend；旧 source_bridge 原样保留）
（新引擎五 crate 不依赖任何旧 xy-*；旧 xy-* 边只允许出现在 xy-reader-platform / xy-reader-host 过渡层）
```

### 2.2 允许/禁止

| 来源 \ 目标 | host | feature | data | platform | core | UI 框架 | 旧 `xy-*` |
|---|---:|---:|---:|---:|---:|---:|---:|
| app/shell | ✅ | ✅（经 Host 优先） | ❌ | ❌ | ❌（不直接写业务） | ✅ | ❌ |
| host | ✅ | ✅ | ✅ | ✅ | ✅ | ❌ | ❌（过渡期除外） |
| feature | ❌ | 同 Feature 内部 | ❌ | ❌ | ✅ | ❌ | ❌ |
| data | ❌ | ❌ | 同层按域 | ❌ | ✅ | ❌ | ❌（纯解析库需评审） |
| platform | ❌ | ❌ | ✅（仅实现端口） | 同层 | ✅ | ❌ | 过渡期可包装旧引擎 |
| core | ❌ | ❌ | ❌ | ❌ | 同层 | ❌ | ❌ |
| 旧 `xy-*` | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | 同层；不得被新核心反向依赖 |

说明：

1. `platform → data` 是 `XY-ARCH-009 §2.2` 的明确口径：crate 边允许（Rust trait 在 Data），但代码级禁止 Platform 引用 `Default*Repository`、UseCase、Feature 或业务服务；Platform 只实现 Data 定义的数据源/Store trait 与窄适配器；
2. `data → platform` 永远禁止；
3. 循环依赖一律禁止；
4. 旧 `xy-*` 根 workspace 仍存在；新 `xy-reader-*` 不得依赖旧业务 crate（`xy-source/xy-rule/xy-js/xy-net/xy-storage/xy-reader`）；过渡期只允许在 Platform/Data 适配层封装，例外登记并附退出条件；
5. 新平台壳不得直接依赖 `xy-reader-data/platform` 绕过 Host。

### 2.3 检查实现

- 读取 `Cargo.toml` + `cargo metadata --no-deps --format-version 1` 构建 crate 依赖图；
- 对每条不允许的边输出：`from -> to`、manifest 路径、违反规则编号；
- 旧路径/旧 crate 违规使用基线快照 allowlist（路径 + 最长到期日），新增即失败；
- 允许边 `platform → data` 用 allowlist 限定为 `xy-reader-platform -> xy-reader-data`，同时对 `crates/xy-reader-platform/src` 扫描/评审禁止 `Default*Repository` 依赖。

**当前人工 allowlist 事实（2026-12-25，`arch-gate` 落地时须原样纳入基线快照）**：

| from → to | 代码范围 | 原因 | 退出条件 / 期限 |
|---|---|---|---|
| `xy-reader-platform -> xy-reader-data` | `crates/xy-reader-platform/src` 实现 Data 窄端口，禁止引用 `Default*Repository`/UseCase/Feature | `XY-ARCH-009 §2.2` 允许边，Platform 落 SQLite Store 与仓储窄端口实现 | `arch-gate` 首次快照登记；若未来拆出独立存储 crate 再移除 |
| `xy-reader-platform -> xy-domain` | 仅 `source_bridge/`（旧书源结构 `BookSource` 等） | `XY-PLAN-008` 过渡期适配旧 `xy-source` 引擎，Core/Feature/UI 不接触旧类型 | `XY-PLAN-013` M5 / 1.0 后删除旧四件与 `source_bridge` 后移除（1.0 前保留，`XY-ADR-0012`） |
| `xy-reader-platform -> xy-net` | 仅 `source_bridge/`（`HttpClient`/`parse_feed`/URL 解析） | 同上；P4 `RealFeedFetch` 解析 RSS/Atom/RDF | 同上（`XY-PLAN-013` M5，1.0 前保留为回退与订阅现状实现） |
| `xy-reader-platform -> xy-source` | 仅 `source_bridge/`（`SourceEngine`、`java_url_encode`、`html_to_text`） | 同上；P4 词典 URL 编码/HTML 转文本复用 | `XY-PLAN-013` M5（1.0 前保留） |
| `xy-reader-platform -> xy-js` | 仅 `source_bridge/`（`QuickJsEvaluator`、`install_js_hook`） | 同上；书源与词典显示规则 `@js:` 脚本执行 | `XY-PLAN-013` M5（1.0 前保留；新引擎 JS 在 `xy-reader-js`） |
| `xy-reader-platform -> xy-rule` | 仅 `source_bridge/`（`eval_string` 等） | 同上；**P4 起直接依赖**（`xy-reader-platform/Cargo.toml`），用于词典 `show_rule` 求值；此前经 `xy-source` 传递 | `XY-PLAN-013` M5（1.0 前保留；新引擎规则在 `xy-reader-rule`） |

**新引擎依赖 allowlist（1.0 前，`XY-PLAN-014` E1；实施时按实际 crate 复核）**：

| 依赖 | 允许范围 | 用途 | 到期 / 复审条件 |
|---|---|---|---|
| `tokio` | `xy-reader-net`、`xy-reader-js`（JS 线程内 current-thread）、`xy-reader-source`（调度/`SyncSource`/请求门） | 异步 I/O 与调度、`java.ajax` 桥接；**E4 生效**：`xy-reader-net` 的 `NetClient` 与 `NetHttpFetcher` 专用工作线程 2-worker runtime；**E5 生效**：`xy-reader-source` 用 tokio rt/sync/time/macros 调度五段管线与合批收集器，阻塞 `HttpFetcher` 经自建共享 `CpuPool` 执行（不在 tokio 线程内阻塞） | E5 已复审并生效；1.0 后随 M5 复核（`XY-PLAN-013 §5.5`） |
| `rquickjs = 0.13` | `xy-reader-js` | JS 运行时（`XY-ADR-0013`；S-1 验证升级） | E3 已生效；旧 `xy-js` 为消除同进程双版本 C 符号冲突同步升 0.13（`XY-IMPL-035`）；E4/E5 复审，1.0 后保留 |
| `reqwest = 0.12`（`default-features = false`，features `rustls-tls`、`http2`、`brotli`、`gzip`） | `xy-reader-net` | 异步 HTTP 客户端（`XY-PLAN-013 §5.4`）；E4 生效 + S-5a 本地回环 h2c/br 已验 | E4 已生效；不含 `wreq`/平台 WebView（L1/L2 1.0 后）；S-5b 后置 |
| `fancy-regex = 0.16` | `xy-reader-rule`（正则第二档：lookaround/反向引用；`DEFAULT_FANCY_BACKTRACK_LIMIT=1_000_000`） | E2 S-3 已采用（1 条 lookahead 差异归 `legacy_bug`，lookaround 按规格支持） | E2 后保留；E5/1.0 后按 S-3/S-7 复核，若移除须先给替代回溯预算方案 |
| `scraper = 0.24` | `xy-reader-rule`（HTML DOM / 纯 CSS 快路径；`exec/dom.rs`、`fastpath.rs`）、`xy-reader-js`（`html.rs` 的 jsoup_select/text/attr 兼容） | 规则抽取底座 + JS 宿主 Jsoup 文本辅助 | E2 基线保留；E3 扩至 `xy-reader-js`；E5 复核真实源解析性能与升级必要性 |
| `url = 2` | `xy-reader-rule`（相对 URL 解析 `resolve_url`）、`xy-reader-js`（`to_url`/base_url 解析）、`xy-reader-net`（重定向 Location join/origin 判定，E4 生效） | 规则抽取字段、JS 宿主 URL 归一化与网络 URL 解析 | E2 基线保留；E3 扩至 `xy-reader-js`；E4 扩至 `xy-reader-net`（版本一致 2.5.9）；E5 复核 |
| `zip = 2.6.1`、`sevenz-rust = 0.6.1` | `xy-reader-js`（`host/archive.rs`、`dispatch_io.rs`） | 旧宿主 ZIP/7z 解压与 `getZip*/get7z*` 兼容（单条目上限/解压总上限保留）；不引入 RAR | E3 生效；E5/1.0 后按安全与维护状态复审（RAR 仍登记不支持） |
| 编码/摘要/对称加密组：`sha1 0.10`、`sha2 0.10`、`md-5 0.10`、`hmac 0.12`、`aes 0.8`、`des 0.8`、`cbc 0.1`、`base64 0.22`、`hex 0.4`、`encoding_rs 0.8` | 摘要/HMAC/加密/Base64/Hex 仅 `xy-reader-js`；`encoding_rs 0.8` 扩至 `xy-reader-net`（响应字符集 header/meta/hint 解码，GB18030 兜底，E4 生效） | 旧宿主 `java.*` 摘要/HMAC/AES/DES/3DES/Base64/Hex/字符集兼容；网络响应解码 | E3 生效；E4 扩 `encoding_rs` 至 `xy-reader-net`；E5/1.0 后按漏洞公告与旧引擎对等性复审 |
| `chrono 0.4`、`uuid 1`、`regex 1` | `xy-reader-js`、`xy-reader-rule`、`xy-reader-source`（`regex` 用于 clean/替换与 URL 处理）、`xy-reader-host`（E5 原生适配 `bookUrlPattern`） | `timeFormat/timeFormatUTC`、`randomUUID`、prelude/归档文本辅助、规则正则/正文替换/宿主发现匹配 | E3 生效；E5 复核：`regex` 扩至 source 与 host；`chrono`/`uuid` 仍在 js；1.0 后复审 |
| `serde 1`、`serde_json 1` | `xy-reader-model`/`xy-reader-rule`/`xy-reader-js`/`xy-reader-net`/`xy-reader-source`（模型与规则 JSON） | 模型序列化、Legado 规则/source JSON、JS 绑定与配置；无 I/O/平台依赖 | E2–E5 沿用；1.0 后随 M5 复核 |
| `httpdate = 1` | `xy-reader-net`（`src/transport.rs`） | `Retry-After` HTTP-date 解析（429 限流退避输入） | E4 生效；E5 调度器/1.0 后随 net 复审 |
| 仅测试依赖：`h2 0.4`、`http 1`、`bytes 1`、`brotli 9` | `xy-reader-net` 的 `[dev-dependencies]`（`examples/s5_http_bench.rs` 与测试支持） | S-5a 本地 h2c prior-knowledge + Brotli 基准服务器；不进入生产依赖、不引入 `wreq`/WebView/平台浏览器 | E4 生效；仅基准/测试使用，随 E4 证据保留 |
| CPU 池依赖 | 无新增外部 crate（未采用 `rayon`） | `xy-reader-source` 自建有界 `CpuPool`（`src/cpu.rs`）与共享阻塞池（`src/blocking.rs`，OS 线程 cores×2 clamp 4..16） | E5 已按实测决定不引入 `rayon`；1.0 后随 M5 复审 |

> 旧 `xy-*` 边只降不升；上表新依赖每项带用途与复审/到期条件，过期自动失败（§7 第 4 条）。新引擎五 crate 之间的边见 §2.1 依赖矩阵，由 `tools/engine_gate.py` 检查。

> 以上旧 `xy-*` 依赖均不得出现在 Core/Data/Feature/UI 及旧类型不得从 Platform 模块外泄；引擎切片级门禁 `tools/engine_gate.py` 已在 E1 落地（检查新 crate 不依赖旧 `xy-*`、无 `cfg(target_os)`、members 白名单、≤400 行、禁万能文件、旧引擎边只限 `xy-reader-platform`/`xy-reader-host`）；全量 `arch-gate` 仍按 `XY-PLAN-009` R-5 与 E1 同批落地。

> 建议落位：`tools/arch-gate/`（脚本或小型 Rust 工具）；当前尚未创建，实施前以人工 `cargo tree -p`/清单检查代替。切片级 UI 门禁先行落在 `tools/ui_gate.py`（W1-R2-06）。

---

## 3. 代码纯度检查

### 3.1 Core

- `crates/xy-reader-core/Cargo.toml` 依赖白名单：当前 `serde`、`thiserror`、`uuid`；新增依赖必须评审是否纯库、无 I/O/平台/UI/DB/网络；
- 禁止出现：`std::fs`、`std::net`、`std::process`、`rusqlite`、`tokio`、`reqwest`、Slint、平台 SDK、FFI；
- 公共签名禁止：数据库 Entity、HTTP DTO、平台句柄、窗口/控件、路径/文件句柄（除明确值对象）；
- 领域模型保持纯业务；`time`/`id` 等使用 Core 值对象或端口。

### 3.2 Data

- 不得依赖 Platform、UI、Feature、网络客户端、平台 SDK；
- 允许 `serde`/`regex`/`serde_json` 等纯处理库；
- 禁止把 SQL 字符串/HTTP 请求写入 Repository；SQL 只在 Platform Store 实现；
- 必须保持用户权威数据与缓存边界：缓存端口不得操作书架/进度/书源/订阅/设置等表。

### 3.3 Platform

- 不得依赖 Feature/App/Host；`platform → data` 仅限端口实现；
- 禁止在 Platform 写跨域业务编排、页面跳转、UI 文案拼装；
- 禁止把平台 SDK 错误类型直接暴露给 Core/Feature；必须映射为结构化错误；
- SQLite 迁移文件只增不改已发布版本；表结构改动必须附迁移与测试。

### 3.4 Feature

- 只能依赖 `xy-reader-core`（以及自身模块）；
- 不得出现 `rusqlite`、HTTP 客户端、文件读写、Slint、平台 `cfg`、`std::thread`；
- 禁止依赖其他 Feature 实现；跨 Feature 通过 Core 用例或 Host/Coordinator 编排；
- State 命名统一 `XxxState`，命令/错误结构化；不得把 `DataError`/平台错误原样透出。

### 3.5 Host / App Shell

- Host 只做组装、注入、时钟/版本/配置，不写业务规则；
- App Shell 只做窗口/路由/布局/主题/平台服务/Binder；不得直接访问 `ReaderSliceHost.store`（测试 `test-support` 除外）；
- 正式代码禁止 `let _ =` 吞掉关键结果；清理/保存/恢复/导入/换书结果必须显式处理（见 `XY-ARCH-011 §3`）。

---

## 4. UI 边界检查（Slint 壳）

按 `XY-ARCH-008` 与 `XY-ARCH-007 §2.6`：

1. `.slint` 不得出现 SQL、HTTP、文件路径、业务规则、条件分支形式的业务状态机；
2. 页面/组件不得直接持有 store/Repository；数据只来自 Binder 注入的 Model/State；
3. `app.slint` 只做根壳与 RouteHost；禁止用 `in-xxx` 布尔值堆叠整棵页面树；
4. 页面组件不得跨页面直接引用/互相调用；跨域通过 Binder/Shell；
5. 新增目录（`shell/`、`navigation.rs`、`layout.rs`、`theme.slint`）必须先登记 `XY-ARCH-007`；
6. 新增共享 UI 契约必须先登记 `XY-SPEC-003 §2.13`；
7. 页面未落地切片不得暴露死入口；
8. callback 捕获应避免强引用环/泄漏，耗时任务不得阻塞 UI 线程。

现状基线：`apps/reader-slice/src/main.rs` 约 2373 行、`ui/app.slint` 约 1849 行（R-2 前）；它们进入“存量棘轮”，**行数不得继续增长**，新增功能应通过 Binder 模块/Slint 组件拆出，直到按 R-2 完成 Shell/RouteHost 拆分。

---

## 5. 规模与代码质量告警

| 项 | 阈值（告警） | 处理 |
|---|---|---|
| 单 Rust 源文件 | 存量五 crate：> 300 宜拆、> 600 评审（棘轮）；**1.0 前新增的 5 个引擎 crate 新文件 ≤ 400 行（门禁，`tools/engine_gate.py`）** | 两类阈值写死为同一句口径：新引擎 5 crate ≤400 行门禁 / 存量五 crate 300 宜拆 600 评审；不得新文件超阈值 |
| 单 Slint 组件文件 | > 800 行 | 拆页面/组件；现有 `app.slint` 只降不升 |
| 单函数 | > 80 行或嵌套 > 4 层 | 拆分纯函数/UseCase |
| 单 State/UseCase | 字段 > 20 或方法 > 15 | 按职责拆状态/查询 |
| 单 Feature 目录 | > 15 个源文件 | 评估业务域再拆分 |
| `unwrap`/`expect` | 非测试生产代码新增 | 必须评审；启动期不可避免处需说明 |
| `let _ =` | 关键路径新增 | 禁止；必须显式处理/记录 |
| TODO/FIXME | 无 owner/期限 | 补齐追踪编号或删除 |
| 重复实现 | 3 处以上类似逻辑 | 抽纯函数/核心用例，不提前造大框架 |

阈值是评审告警线，不是为了让代码“刚好不到阈值”；大文件先登记基线，只降不升。

---

## 6. L0 命令与验收

在仓库根执行：

```bash
export PATH="$HOME/.cargo/bin:$PATH"

# 根 workspace
cargo fmt --all -- --check
cargo test --workspace

# 新基线独立 UI workspace
cd apps/reader-desktop
cargo fmt -- --check
cargo build
cargo test
```

- 根 workspace 当前基线（`XY-PLAN-014` E5 完成，2026-12-25）：**419 项**测试（E4 基线 402 + E5 新增：`xy-reader-source` 14 + Host `e5_native_source_host` 3 = +17；新基线五 crate 172 保持，旧 crate 与 spikes 其余）；改动后以实际输出为准，不在文档里写死未来数字；
- `apps/reader-slice` 当前构建零告警、**16 项**单测通过；`python3 tools/ui_gate.py` 通过（`app.slint=686`，上限 760；含仅 `theme.slint` 可定义硬编码颜色/字号的规则 6，`errors=0 warnings=0`）；
- 架构门禁脚本落地后追加：`cargo run -p xy-arch-gate -- --workspace .`（示例名称，实际以工具落地为准）；
- CI 必须保留命令输出与失败项；本地通过不等于已由 CI 验证。

---

## 7. 例外与棘轮

1. **基线快照**：首次落地前记录当前存量违规（依赖边、文件行数、直接 store 访问、吞错等），生成 machine-readable 基线；
2. **只降不升**：存量违规不得增加；修复后从基线删除，不能重新加入；
3. **例外登记**：任何新增偏离必须在 ADR 或 `XY-ARCH-004` 例外表记录：范围、原因、不这么做的成本、退出条件/到期日、负责人；
4. **allowlist 有期限**：CI allowlist 必须带原因与到期日，过期自动失败；
5. **禁止“临时”长期化**：无退出条件的例外视为违规；
6. 例外不得扩大为跨层普遍模式（例如不得以“过渡”为名让 Feature 依赖 Platform）。

---

## 8. 分阶段实施

### 阶段 0：人工基线与清单（现在）

- 用本文 §2–§4 清单做评审；
- 记录当前违规基线：新基线依赖边、`main.rs`/`app.slint` 行数、生产 `let _ =`、UI 直接访问 Host 的位置；
- 不因门禁未落地而放过新代码明显违规。

### 阶段 1：依赖与基础门禁

- 落 `tools/arch-gate`：解析 `cargo metadata` 检查 crate 依赖边、白名单、循环；
- CI/本地脚本接 `cargo fmt`、`cargo test --workspace`、slice 构建；
- 纳入旧 `xy-*` 棘轮基线；
- 1.0 前引擎切片：`tools/engine_gate.py` 与 `XY-PLAN-009` R-5 同批落地并接入 CI（`XY-PLAN-014` E1）。

### 阶段 2：纯度与 UI 边界

- 增加源码扫描：Core/Data/Feature 禁止符号与依赖；Platform 禁止 Repository；UI `.slint` 禁止关键字/直接 store；
- 引入文件规模/吞错告警；基线只降不升。

### 阶段 3：强阻断与报告

- 所有新违规硬阻断；
- 生成架构报告（依赖图、违规数、基线趋势、例外到期）；
- 与发布检查单关联；未通过不得标记里程碑完成。

---

## 9. 评审检查单（人工兜底）

- [ ] 改动是否引入新的跨层依赖或循环；
- [ ] `platform → data` 是否只实现 Store/数据源端口，没有引用 `Default*Repository`；
- [ ] Core/Data/Feature 公共签名是否泄漏平台/DB/UI/HTTP 类型；
- [ ] Feature 是否直接调用 SQLite/HTTP/文件/Slint/`std::thread`；
- [ ] UI 是否绕过 Host/Binder 直接访问 store 或复制业务状态；
- [ ] 新增 UI 目录/共享契约/端口是否先更新对应架构/规范文档；
- [ ] 是否新增了 `let _ =` 吞错、无上限 TODO、无退出条件例外；
- [ ] 新平台/新能力是否更新 `XY-ARCH-009` 能力矩阵；
- [ ] 测试/构建命令与结果是否写入 `XY-IMPL-*` 或评审记录。

---

## 10. 变更记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-24 | v1.0 | 初版：将架构依赖矩阵、纯度、UI 边界、规模告警落成 L0–L5 门禁；明确 `platform → data` 口径、旧代码棘轮与分阶段 CI 落地路线 |
| v1.0（补充） | 2026-12-25 | 登记 W1-R2-06 切片级门禁脚本 `tools/ui_gate.py` 与 `app.slint` 冻结基线 820 行；CI 仍未接入 |
| v1.0（补充） | 2026-12-25 | VS-17 同步：`R2-02` 拆分后 `app.slint` 冻结上限由 819 降至 **760**（实测 623，只降不升）；`tools/ui_gate.py` 检查项口径不变，运行结果 `errors=0 warnings=0`（`XY-IMPL-022 §2/§5`） |
| v1.0（补充） | 2026-12-25 | VS-18 同步：`app.slint` 630 行（仍低于冻结上限 760，不调阈值）；`tools/ui_gate.py` `errors=0 warnings=0`；未新增开关/阈值（`XY-IMPL-023 §4`） |
| v1.0（补充） | 2026-12-25 | VS-19 同步：`tools/ui_gate.py` 新增规则 6（除 `ui/theme.slint` 外禁止硬编码 `#hex` 颜色与 `font-size: Npx` 字面量）；`app.slint` 648 行（上限 760 不调）；§6 基线更新为五 crate 106 / 根 workspace 244 / 切片 12、切片构建零告警；`errors=0 warnings=0`（`XY-IMPL-024 §4/§5`） |
| v1.0（补充） | 2026-12-25 | VS-20 同步：§6 基线更新为五 crate 119 / 根 workspace 257 / 切片 12、`app.slint=660`（上限 760 不调）、`errors=0 warnings=0`、切片构建零告警（`XY-IMPL-025 §5`） |
| v1.0（补充） | 2026-12-25 | 真实源接入准备 P4 同步：§2.3 登记当前人工 allowlist 事实，补充 `xy-reader-platform -> xy-rule` 直接依赖（P4 词典显示规则求值，原因/退出条件同旧引擎过渡依赖）；§6 基线更新为五 crate 171 / 根 workspace 309 / 切片 16 / `app.slint=686`（上限 760）；`arch-gate` 仍未创建，归 `XY-PLAN-009` R-5 |
| v1.1（E2 依赖复核） | 2026-12-25 | 按 `XY-IMPL-034` 复核新引擎依赖：`fancy_regex` 改为实际 crate `fancy-regex 0.16`（预算 1,000,000，E2 保留）；新增 `scraper = 0.24`、`url = 2` 两项 allowlist（允许范围仅 `xy-reader-rule`，用途与 E5 复审条件）；`xy-reader-rule` 依赖矩阵保持仅 `xy-reader-model` + `serde/serde_json/regex/fancy-regex/scraper/url` |
| v1.1（E1 文档闸门） | 2026-12-25 | 冲2（§5 阈值统一为“新引擎 5 crate 新文件 ≤400 行门禁 / 存量五 crate 300 宜拆 600 评审”，与 `XY-ARCH-007 v1.3` 同一句口径）、冲6（§2.1 增 1.0 前引擎五 crate 依赖矩阵；§2.2 旧 `xy-*` 边退出条件由 `XY-PLAN-011` 改为 `XY-PLAN-013` M5 / 1.0 前保留；新增 `tokio`/`rquickjs 0.13`/`reqwest http2+brotli`/`fancy_regex`/CPU 池依赖 allowlist，各带用途与复审条件；§2.3 登记 `tools/engine_gate.py` 已落地）、§8 阶段 1 增引擎门禁接入；v1.0 移入归档区 |
| v1.1（E3 依赖复核） | 2026-12-25 | 按 `XY-IMPL-035` 复核新引擎依赖：`rquickjs 0.13` E3 生效并记录旧 `xy-js` 同步升 0.13 消除双版本 C 符号冲突；`scraper 0.24`/`url 2` 允许范围扩至 `xy-reader-js`（Jsoup 文本/URL 解析）；新增 `zip 2.6.1`/`sevenz-rust 0.6.1`、编码/摘要/对称加密 crate 组、`chrono`/`uuid`/`regex` allowlist（均仅 `xy-reader-js`，含用途与 E5/1.0 后复审条件）；AES 旧别名本地 ECB 宏在 crate 内实现，无新增外部 ECB crate |
| v1.1（E4 依赖复核） | 2026-12-25 | 按 `XY-IMPL-036` 复核新引擎依赖：`tokio`/`reqwest 0.12`（`default-features=false`，`rustls-tls`/`http2`/`brotli`/`gzip`）E4 生效；`url 2`、`encoding_rs 0.8` 允许范围扩至 `xy-reader-net`；新增 `httpdate 1`（仅 net，Retry-After HTTP-date）；登记仅测试依赖 `h2 0.4`/`http 1`/`bytes 1`/`brotli 9`（仅 net dev-dependencies，S-5a 回环基准）；确认未引入 `wreq`/WebView/平台浏览器 |
| v1.1（E5 依赖复核） | 2026-12-25 | 按 `XY-IMPL-037` 复核新引擎依赖：`xy-reader-source` 实际仅依赖 `xy-reader-model`+`xy-reader-rule` + `tokio`/`serde`/`serde_json`/`regex`（dev 依赖 `xy-reader-js` 仅测试）；网络/JS/缓存经端口注入，不直接依赖 net；Host 过渡装配新增 `xy-reader-source` + `regex`；`regex` allowlist 扩至 source/host，补 `serde/serde_json` 行；CPU 池采用自建有界 `CpuPool`，未引入 `rayon`；`engine_gate.py` source 允许内部依赖同步为 `model+rule`（dev 允许 `js`）；§6 基线更新为根 419 / 切片 18 / `app.slint=686` |
| v1.1（同步） | 2026-12-27 | 文档一致性复核：M5 口径注记更新为当前 `engine_gate` v1.4（22 members、11 个 `xy-reader-*`、`text/local/render` 已纳入）；§0 更正为 `.github/workflows/ci.yml` 命令清单骨架已存在但未在托管 CI 实跑，本地 `ui_gate` 与 `engine_gate` v1.4 已可运行；M5-6 继续补 11 crate + 2 壳矩阵与 CI 实跑 |
| v1.1（M5-5 旧边退场） | 2026-12-27 | 按 `XY-IMPL-056` / `remote-m5-5.md` 追加旧边退场记录：`engine_gate` 升 v1.5（members=14，0/0）、G1 白名单收紧、`LEGACY_ENGINE_CARRIERS` 置空、`LEGACY_TOOLCHAIN` 改黑名单；§2.3 中 `platform -> xy-domain/xy-net/xy-source/xy-js/xy-rule` 与 `platform -> xy-reader-data` 过渡 allowlist 行全部到期清零（仅作历史快照保留）；旧 `xy-*` 依赖边为 0 |
| v1.1（M5-6 目标矩阵/CI） | 2026-12-27 | 按 `XY-IMPL-057` / `remote-m5-6.md` 记录 `engine_gate` v1.6（11 crate + 2 壳，members=15，0/0）、目标依赖矩阵与 M5-4 已登记边（`render/platform → text`）、`app` optional 仅 `test-support`、旧 `xy-*` 边 0、平台外 `cfg(target_os)` 0、33 项迁移旧文件棘轮与 `common→support` 改名；`ui_gate` 路径切 `apps/reader-desktop`；CI 清单已扩写为 2 壳但未在托管 CI 实跑（本机等价日志 `remote-m5-6-ci-*.txt`）；fixture 私有语料与 Android NDK 环境受限 |
| v1.1（engine_gate 基线清理） | 2026-12-31 | 按 `XY-PLAN-031`/`XY-IMPL-088` 记录 `tools/engine_gate.py` 的 `MIGRATED_OVER_400` 由 33 项降为 31 项：删除已拆分达标的 `feature.rs` 与 `bindings/explore.rs` 两条基线，门禁规则/阈值与其他条目未改；`engine_gate v1.6` 本地与 CI run `52892511489` 均 0/0 |
