# M5 前旧 crate 与 `source_bridge` 引用盘点（2026-12-25）

- 基线：`fc90a85`（E6-M5-0 文档提交前 HEAD；干净 worktree `/tmp/xy-m5-clean` 实测，主工作区并发 UI 改动不在范围内）
- 对应计划：`XY-PLAN-014 v1.0（补充 2）` §5 M5-0 动作 2
- 目标：记录 M5-2～M5-5 需要迁移或删除的旧依赖、代码与文档引用；**M5-2 起才动生产代码，M5-5 删除旧引擎/旧四件/`source_bridge`/运行时 `Legacy`**。
- 根 workspace 成员：23 个（11 个旧成员 + 10 个 `xy-reader-*` 新基线/引擎成员 + 2 个 `spikes/*`）；`apps/reader-slice` 独立 workspace，不直接依赖旧引擎。

## 1. 根成员与直接旧依赖

| 归属 | Crate | 直接旧/过渡依赖 | 现状说明 | 迁移步骤 | 退场步骤 |
|---|---|---|---|---|---|
| 旧工具链 | `xy-domain` | 无旧依赖 | 旧领域模型/端口（`JsEvaluator`/`SourcePhase` 等）；新 `xy-reader-model` 已复制所需类型 | M5-2 迁入 `xy-reader-app` 仍被新基线用到的类型（如有），其余归档 | M5-5 移出 members/删除或归档 |
| 旧工具链 | `xy-storage` | `xy-domain` | 旧存储抽象；新基线已用 `xy-reader-platform` SQLite store | M5-3 核对无新基线依赖后不再使用 | M5-5 移出 members/归档 |
| 旧引擎 | `xy-net` | `xy-domain` | 旧 HTTP/`parse_feed`；`RealFeedFetch` 仍用 `parse_feed` | M5-3 将 RSS/Atom `parse_feed` 能力落到 `xy-reader-net`（或新实现） | M5-5 删除/归档 |
| 旧引擎 | `xy-rule` | `xy-domain`、`xy-net` | 旧规则引擎；`RealDictionaryExecutor` 用其显示规则求值 | M5-3 把词典显示规则迁到 `xy-reader-rule`/`xy-reader-js` | M5-5 删除/归档 |
| 旧引擎 | `xy-js` | `xy-domain`、`xy-net`、`xy-rule` | 旧 QuickJS；`RealDictionaryExecutor` 仍用旧 JS 执行 | M5-3 词典执行迁到 `xy-reader-js` | M5-5 删除/归档 |
| 旧引擎 | `xy-source` | `xy-domain`、`xy-js`、`xy-net`、`xy-rule` | 旧书源引擎；仍被 `source_bridge` 的 Legacy 路径使用 | M5-3 仅保留 `source_bridge` 中 Legacy 薄适配至 M5-5 | M5-5 删除/归档 |
| 旧工具链 | `xy-cli` | `xy-domain`、`xy-js`、`xy-local`、`xy-net`、`xy-reader`、`xy-source`、`xy-storage` | 旧 CLI；新基线未依赖 | 无 | M5-5 移出 members/归档 |
| 旧工具链 | `xy-text` | 无 | 旧排版；`text_layout.rs` 仍用 | M5-4 迁到 `xy-reader-text` | M5-5 删除/归档 |
| 旧工具链 | `xy-local` | 无 | 旧本地 TXT 解析；`txt.rs` 仍用 | M5-4 迁到 `xy-reader-local` | M5-5 删除/归档 |
| 旧工具链 | `xy-render` | `xy-domain`、`xy-text` | 旧渲染；新基线未依赖 | 无 | M5-5 移出 members/归档 |
| 旧工具链 | `xy-reader`（旧） | `xy-domain`、`xy-local`、`xy-render`、`xy-storage`、`xy-text` | 旧应用模型；与新 `xy-reader-*` 前缀不同，注意 grep 边界 | 无（新应用归 `xy-reader-app`） | M5-5 移出 members/归档 |
| 新基线 | `xy-reader-core` | `xy-reader-model` | 过渡应用用例层，M5-2 合并到 `xy-reader-app` | M5-2 迁入 `xy-reader-app` | M5-2 移出 members/归档 tag |
| 新基线 | `xy-reader-data` | `xy-reader-core` | 用例/仓储端口，M5-2/M5-3 分拆 | M5-2 用例归 `app`；M5-3 存储实现归 `xy-reader-store` | 移出 members/归档 tag |
| 新基线 | `xy-reader-feature` | `xy-reader-core` | 页面状态/Feature，M5-2 合并到 `xy-reader-app` | M5-2 迁入 `xy-reader-app` | M5-2 移出 members/归档 tag |
| 新基线 | `xy-reader-host` | 新基线 + `xy-domain`（旧）；`xy-js`/`xy-rule` 仅 `legacy-engine` 可选 | 组合根/状态/适配；`s3_diff` 示例与 `legacy-engine` 是唯一旧引擎编译入口 | M5-2 装配/路由/状态迁 `xy-reader-app`；组合根移壳；M5-3 处理 platform 依赖 | M5-2 移出 host；M5-5 删除 `legacy-engine`/`s3_diff` 与旧 crate 依赖 |
| 过渡平台 | `xy-reader-platform` | **旧 7 项**：`xy-text`、`xy-local`、`xy-domain`、`xy-net`、`xy-source`、`xy-js`、`xy-rule`（加新 `core/data`） | `source_bridge`、`text_layout.rs`、`local/txt.rs` 是旧代码集中点；DB/备份/诊断迁 `xy-reader-store` | M5-3 拆 `store`/`platform` 并迁词典/订阅；M5-4 迁 text/local/render | M5-5 旧 7 项依赖清零、`source_bridge` 删除 |
| 新引擎 | `xy-reader-model`/`rule`/`js`/`net`/`source` | 无旧 crate 依赖 | 门禁 G2/G3/G7 已约束；文件中的旧名仅注释或历史对齐说明 | 无需迁移 | 保留为 1.0 目标 crate |
| 壳 | `apps/reader-slice` | 无旧 crate 直接依赖 | 依赖 `xy-reader-core/feature/host`；`README.md` 仅文档提到 `xy-storage` | M5-2 改依赖 `xy-reader-app` + 注入实现 | M5-6 改名 `apps/reader-desktop`（UI 内容等价） |
| Spike | `spikes/s3-render`、`spikes/s4-local-books` | `spikes/s3-render` 依赖 `xy-text` | 研究代码，不属 1.0 产品路径 | 不改 | M5-5 前保持或随旧 crate 归档一起处理（不纳入产品门禁） |

> `xy-reader-host/Cargo.toml` 的 `legacy-engine = ["dep:xy-js", "dep:xy-rule"]` 默认不启用；默认构建的旧引擎路径来自 `xy-reader-platform` 的强制依赖。`xy-reader-platform` 另外传递引入旧 `xy-storage`/`xy-domain`（`cargo tree` 可见），M5-5 必须使旧 `xy-*` 边为 0。

## 2. 新基线及切片文件中的旧 crate 名引用（按 2026-12-25 盘点）

计数口径：在 `crates/xy-reader-*` 与 `apps/reader-slice` 的 `.rs`/`.toml`/`.md` 中按 crate 名边界匹配（`xy-reader` 单独匹配旧 crate，不计 `xy-reader-*` 前缀）；同一文件多行只计 1 个文件。原始计数与 M5-0 动作 2 一致：**domain 5、text 2、local 2、net 8、source 5、js 17、rule 9；storage 1（仅 README 文本）；cli/render 0；旧 `xy-reader` 46 为前缀误匹配，不计入旧 crate 依赖。**

### 2.1 直接编译依赖（必须迁移）

| crate | 文件 | 用途 | 迁移步骤 | 退场步骤 |
|---|---|---|---|---|
| `xy-reader-platform` | `Cargo.toml` | 7 项旧依赖 + 新 core/data | M5-3 拆 `xy-reader-store`（DB/备份/诊断/缓存）；M5-4 拆 text/local/render | M5-5 旧依赖移除；M5-3 后不得新增 |
| `xy-reader-host` | `Cargo.toml` | `xy-domain` 直接依赖；`xy-js`/`xy-rule` 为 `legacy-engine` 可选（`s3_diff`） | M5-2 合并到 `xy-reader-app`；`xy-reader-app` 仅依赖 `xy-reader-model` | M5-5 删除 `legacy-engine` feature、`s3_diff` 示例与旧依赖 |
| `xy-reader-platform` | `src/source_bridge/mod.rs` | 包装 `xy-js::QuickJsEvaluator`、`xy-net::HttpClient`、`xy-source::SourceEngine`；导出 `LegacyChapterSource`/`LegacySourceDiscovery`/`RealDictionaryExecutor`/`RealFeedFetch` | M5-3 先迁 `RealDictionaryExecutor`/`RealFeedFetch` 到新 rule/js/net；删除 `discovery`/`chapter`/`mapping`/`errors` 的 Legacy 适配（由 `native_source` 取代） | M5-3 删除 `source_bridge` 模块及 `lib.rs` 导出；M5-5 删除旧依赖 |
| `xy-reader-platform` | `src/source_bridge/dict.rs`（174 行） | `RealDictionaryExecutor`：旧 `xy-rule` 显示规则 + `xy-js` JS + `xy-net` HTTP | M5-3 按 `XY-PLAN-013 §4.2` 用 `xy-reader-rule`/`xy-reader-js`/`xy-reader-net` 重写并迁测试 | M5-5 删除旧实现 |
| `xy-reader-platform` | `src/source_bridge/feed.rs`（150 行） | `RealFeedFetch`：旧 `xy-net` HTTP + `parse_feed` 抓 RSS/Atom | M5-3 在 `xy-reader-net` 落 feed 抓取/解析能力并迁测试 | M5-5 删除旧实现 |
| `xy-reader-platform` | `src/source_bridge/{discovery,chapter,mapping,errors}.rs` + `tests.rs` | Legacy 发现/正文适配与换源错误归一化；`source_bridge` 单测 857 行 | M5-2 前保留作回退；M5-3 删除 Legacy 适配并保留/迁移仍有价值的映射/错误归一测试到 `native_source` 或 app | M5-3 删除模块与测试（或迁移后删除） |
| `xy-reader-platform` | `src/layout/text_layout.rs` | 基于 `xy-text` 的章节排版偏移适配 | M5-4 迁入 `xy-reader-text` 并更新调用方 | M5-5 删除旧 `xy-text` 依赖 |
| `xy-reader-platform` | `src/local/txt.rs` | 本地 TXT 编码检测复用 `xy-local` | M5-4 迁入 `xy-reader-local` 并更新调用方 | M5-5 删除旧 `xy-local` 依赖 |
| `xy-reader-host` | `src/bootstrap.rs`（`source_bridge` 导入）；`src/engine_backend.rs` | 组装 Legacy/Native；构造 `RealDictionaryExecutor`、`RealFeedFetch`；`EngineBackend::{Legacy,Native}` | M5-2 装配/路由器迁 `xy-reader-app` 或壳组合根；M5-3 词典/订阅改用新实现 | M5-5 删除 `EngineBackend::Legacy`、旧适配导入与 `source_bridge` 引用 |
| `xy-reader-host` | `examples/s3_diff.rs`（`required-features = ["legacy-engine"]`） | E2 200 源差分采集工具（旧 xy-js/xy-rule 对比） | 不迁入产品；M5-5 前保留作历史工具（不默认构建） | M5-5 随旧 crate 删除示例/feature；证据保留在 E2 文档 |

### 2.2 仅注释/对齐说明/线程名引用（不形成依赖；M5-5 清理或保留历史说明）

| crate | 文件 | 引用性质 | 处理步骤 |
|---|---|---|---|
| `xy-domain` | `xy-reader-js/src/lib.rs`、`xy-reader-model/src/failure.rs`、`xy-reader-rule/src/lib.rs` | 注释“不依赖旧 xy-domain”/阶段同构说明 | 保留说明即可；M5-5 确认门禁旧边 0 |
| `xy-net` | `xy-reader-js/src/lib.rs`、`xy-reader-model/src/ports/js_bridge.rs`、`xy-reader-net/src/{encode,request,tls}.rs`、`source_bridge/{dict,feed}.rs` | 行为对齐/移植说明；`dict/feed` 为真实依赖另见 2.1 | M5-5 清理过时“E3 由旧 xy-net 适配”注记（如需要） |
| `xy-rule` | `xy-reader-js/src/{html,lib}.rs`、`xy-reader-rule/src/{lib,exec/json}.rs`、`host/Cargo.toml`、`examples/s3_diff.rs`、`source_bridge/{mod,dict}.rs` | 行为对齐说明 + `Cargo.toml` 可选依赖 + 桥接真实依赖 | M5-3/M5-5 随桥接删除；文档对齐说明可保留 |
| `xy-js` | `xy-reader-js/src/{lib,prelude,t2s,t2s_data}.rs`、`host/*.rs`（7 文件）、`xy-reader-model/src/ports/js_evaluator.rs`、`xy-reader-rule/src/lib.rs`、`source_bridge/dict.rs`、`host/Cargo.toml`、`host/tests/e3_host_adapters.rs` | 多数为“旧实现迁移/对齐”注释；`source_bridge/dict` 与 `Cargo.toml` 为真实依赖；`dict.rs` 含 `xy-js-script` 错误串兼容判断（M5-3 改写） | M5-3 词典迁移后清除；M5-5 删除可选 feature |
| `xy-source` | `xy-reader-source/src/{clean,sync}.rs`（注释/线程名）、`host/src/engine_backend.rs`（旧适配器注释/枚举）、`source_bridge/mod.rs`（真实）、`platform/Cargo.toml`（真实） | `clean/sync` 无依赖；线程名 `xy-source-sync` 可在 M5-5 改为 `xy-reader-source-sync`（不改行为） | M5-5 清理旧名；`source_bridge` M5-3 删除 |
| `xy-text` | `platform/Cargo.toml`、`platform/src/layout/text_layout.rs` | 真实依赖 | M5-4 迁移后删除 |
| `xy-local` | `platform/Cargo.toml`、`platform/src/local/txt.rs` | 真实依赖 | M5-4 迁移后删除 |
| `xy-storage` | `apps/reader-slice/README.md` | 仅 README 文本遗留 | M5-6 更新壳 README（不改 UI） |
| `xy-cli`/`xy-render`/旧 `xy-reader` | 无新基线文件引用（旧 `xy-reader` 前缀匹配已排除） | 无 | M5-5 移出 members/归档 |

## 3. `source_bridge` 两处真实实现迁移要点

| 能力 | 现状 | 目标归属（1.0） | M5-3 动作 | 验收 |
|---|---|---|---|---|
| 词典规则执行 | `RealDictionaryExecutor`：旧 `xy-net::HttpClient` + `xy-rule::eval_string` + 旧 `xy-js` 钩子；`DictionaryRuleExecutor` 端口由 Host 构造注入 | `xy-reader-rule`（显示规则）+ `xy-reader-js`（JS）+ `xy-reader-net`（HTTP）；适配器可放 `xy-reader-app`/`platform` 的窄适配（仅新 crate） | 重写执行器与错误映射（`xy-js-script` 兼容判断去除），迁/补测试；Host 组装改用新执行器 | 字典查询用例/测试通过；无旧 `xy-*` 依赖；错误脱敏不泄露内容 |
| 订阅抓取 | `RealFeedFetch`：旧 `xy-net::HttpClient` + `parse_feed`；`FeedFetchPort` 由 Host 构造注入 | `xy-reader-net`（HTTP + feed 解析/抓取）；端口适配保留在新 app/platform 窄层 | 落 `parse_feed` 等价能力并迁测试；Host 组装改用新实现 | 订阅刷新/条目抓取测试通过；无旧 `xy-net` 依赖 |

## 4. 退场顺序与门禁命令（M5 执行时使用）

1. **M5-2**：`core + feature + host → xy-reader-app`，仅 `xy-reader-model` 内部依赖；`xy-reader-core/feature/host` 移出 members；命令：`cargo test --workspace`、`cargo tree -p xy-reader-app --edges normal`、`python3 tools/engine_gate.py`、`python3 tools/ui_gate.py`。
2. **M5-3**：`data/platform DB/备份/诊断/缓存 → xy-reader-store`；`source_bridge` 中词典/订阅迁新 crate；删除 `source_bridge` 与 `xy-reader-data` 成员；命令：`cargo tree -p xy-reader-platform --edges normal | grep -E 'xy-(js|rule|net|source|domain|text|local)'` 应无输出、schema v11 断言。
3. **M5-4**：`text/local/render` 落 `xy-reader-text/local/render` 并替换 `text_layout.rs`/`txt.rs`；命令：`python3 tools/engine_gate.py`、全量测试。
4. **M5-5**：删除旧四件、`xy-text/local/render/storage/domain/cli/reader`、`source_bridge`、`EngineBackend::Legacy`/`legacy-engine`/`s3_diff`，打归档 tag；命令：`git grep -nE 'xy-(domain|storage|net|rule|js|source|cli|text|local|render)([^A-Za-z0-9_-]|$)' -- crates apps` 仅允许历史/证据文档命中；`cargo tree --workspace | grep -E 'xy-(domain|storage|net|rule|js|source|cli|text|local|render) v'` 无输出。