# XY-IMPL-026：VS-21 词典查词实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | XY-IMPL-026 v1.0 |
| 日期 | 2026-12-25 |
| 切片 | VS-21 词典查词应用（P1，主路径：C 阅读辅助） |
| 依据 | `XY-PLAN-006 v1.1 §4 VS-21`、`XY-PLAN-007 v1.3 §6`、`XY-DESIGN-006 v1.0 §1/§3/§4.7/§4.8/§7`、`XY-DESIGN-007 v0.1（已确认归档：候选 A）`、`XY-SPEC-003 v1.4 §2.12/§2.13`、`XY-SPEC-004 v0.1 S4/M7`、`XY-ARCH-005 v1.2`、`XY-ARCH-007 v1.2`、`XY-ARCH-008 v1.0`、`XY-ARCH-011 v1.0` |
| 结论 | **用户确认候选 A：长按选词 + 就近操作条「复制｜查词」，复制保留**。Core `dictionary/`、Data `DefaultDictionaryRepository` + `FixtureDictionaryExecutor`、Feature `DictionaryFeature`、Host `dictionary()/dictionary_mut()`、`Overlay::ReaderDictionary`（优先级 7）与阅读页 `ReaderText`/`ReaderDictionarySheet` 全链路落地；复用 `dict_rules`，**无新表、无新迁移（schema 仍 v11）**；五 crate **138 passed**（Core 26 / Data 14 / Platform 11 / Feature 8 / Host 79；较 VS-20 的 119 新增 19）、根 workspace **276 passed**、切片 **16 passed**，两个 workspace `cargo fmt --check` 与切片构建通过（零告警），`tools/ui_gate.py` 通过（`app.slint=686`，上限 760，0 errors/0 warnings）；Xvfb `:99` 1280×800 / 720×520 / 纸白与深色实测，证据 `docs/test/evidence/vs-21/` **18 张** |

## 1. 范围与交付

- **选词主入口（候选 A，已确认）**：正文长按约 450ms → 选区高亮 + 就近操作条「复制｜查词」；拖动按字符扩选；「复制」写系统剪贴板并提示「已复制选中文字」；「查词」打开词典底部浮层。不新增底栏工具项或三点菜单项（三点菜单保持现有 6 项）。
- **Core**：
  - 新增 `dictionary/` 域：`DictionaryQuery::parse`（仅 `trim`，空串返回 `ReadingError::InvalidInput("请选择要查询的文字")`）；`DictionaryMatch { rule_id, rule_name, title, definition, source }`；`DictionaryRuleFailure { rule_id, rule_name, message }`（`Serialize/Deserialize`）；`DictionaryLookupResult { query, matched, attempted_rules }`；端口 `DictionaryRepository::lookup(&str)`；用例 `LookupDictionary::execute(&str)`；`error.rs` 新增 `ReadingError::RuleFailed { failures: Vec<DictionaryRuleFailure> }`（thiserror 描述 `dictionary rules failed: {failures:?}`）。
  - `lib.rs` 导出 `DictionaryQuery`/`DictionaryMatch`/`DictionaryRuleFailure`/`DictionaryLookupResult`/`DictionaryRepository`/`LookupDictionary`。
- **Data**：
  - 新增 `dictionary/` 域：内部窄端口 `DictionaryRuleExecutor::execute(&DictRule, &str) -> Result<Option<DictionaryMatch>, String>`；`FixtureDictionaryExecutor` 仅识别 `url_rule == "fixture://dict"`（「星阅」→ 标题「星阅」；「剑」/「剑意」→ 标题「剑意」；其他词 `Ok(None)`），释义明确标注为「本切片内置示例词条/仅用于 VS-21 夹具验证」；其他 `url_rule` 返回 `Err("词典规则执行器尚未接入网络/规则引擎")`，不联网、不伪造释义。
  - `DefaultDictionaryRepository::new(Arc<dyn RuleRepository>, Arc<dyn DictionaryRuleExecutor>)`：读取 `RuleKind::Dict`，仅保留 `is_enabled`，按 `sort_order ASC, name ASC`（Rust 字符串字节序）排序；无启用规则返回 `Ok(matched=None, attempted_rules=0)`；首条命中立即短路，返回已尝试条数；全部执行无命中且有失败时收集为 `RuleFailed`，无失败则 `Ok(matched=None, attempted_rules=启用数)`。
- **Feature / Host**：
  - 新增 `DictionaryStatus { Idle, Loading, Ready }` 与 `DictionaryState { query, result, error, status }`（严格四字段，不直接访问规则表）；`DictionaryFeature::{new, snapshot, lookup, retry, clear}`：空查询置 `error="请选择要查询的文字"` 且不调仓储；`lookup` 先置 `Loading` 并清旧结果/错误，执行后归并 `Ready`；`RuleFailed` 格式化为「没有规则命中，且至少一条启用规则执行失败。\n· {rule_name}：{message}」，不暴露调试结构；`retry` 复用当前 `query`，`clear` 复位默认态。
  - Host `lib.rs` 增加 `dictionary` 字段与 `dictionary()/dictionary_mut()`；`bootstrap.rs` 在规则 Feature 前用 `rule_repo.clone()` + `FixtureDictionaryExecutor` 构造 `DefaultDictionaryRepository` → `LookupDictionary` → `DictionaryFeature`；新增集成测试 `tests/t_vs21_dictionary.rs`（2 项）。
- **Overlay / UI**：
  - `apps/reader-slice/src/shell/overlay.rs` 新增 `Overlay::ReaderDictionary`，`dismiss_priority=7`（位于 `ReaderSettings`=6 与 `ReaderMoreMenu`=8 之间），更新关闭顺序单测并新增位置关系单测。
  - `ui/theme.slint` 新增 `reader-selection-bg`、`reader-bar-bg`、`reader-bar-fg` 三个主题 token；`ReaderText`/`ReaderDictionarySheet` 全部经 `Theme.*` 取色。
  - 新增 `ui/components/ReaderText.slint`：逐字符单元格渲染正文，长按 450ms/7px 移动取消、拖动扩选、三区点击（左 28%/中 44%/右 28%）与选区外清除；候选 A 操作条 152×44、圆角 14、`复制`/`查词` 各 68×36、可 Tab 聚焦与 Enter/Space 触发；`复制` 经隐藏只读 `copy-buffer` 的 `select-all()` + `copy()` 写系统剪贴板并回调 `copy-done`。
  - 新增 `ui/components/ReaderDictionarySheet.slint`：全窗遮罩 + 底部面板；`status` 六态 `idle/loading/hit/nomatch/no-rules/failed`；宽屏（>760）`min(720, width-64)` 底部居中距底 16px，窄布局（641–760）`width-24` 底距 12px 并显示顶部 4px 拖动条，`≤640` 贴底全宽（代码实现，桌面最小窗口宽 720 未实测）；高度 `min(sheet-max-height, content.preferred-height)`；命中态显示徽标/词头/释义/「规则：X · 来源：Y」，未命中显示标题与已尝试规则数（正常结果态），失败态显示「规则失败」徽标 +「查词失败」+ 规则名与原因 + 重试/关闭，无规则态显示「未配置启用的词典规则」；底部固定说明与「Esc 关闭」。
  - `ui/pages/ReaderPage.slint` 接入 `ReaderText`（替换原 `ScrollView + Text` 与全屏三区 TouchArea）、新增选区外点击清选区层与 `ReaderDictionarySheet`；原三点菜单 6 项、底栏按钮未改动。
  - `page_ui.slint` `ReaderUi` 由 43 属性/33 回调扩为 **62 属性/40 回调**（新增 19 属性/7 回调）；`ui/app.slint` 660→**686 行**（导出 `ReaderCharCell`）；`src/reader_text.rs` 实现 `ReaderTextLayout::build/cell_at/selection_text/selection_rect`；`src/bindings/reader.rs` 实现重建/投影/回调与关闭顺序；`src/bindings/settings.rs` 在提交设置后重建正文布局。

## 2. 改动文件

**Core**（`crates/xy-reader-core/`）
- 新增 `src/dictionary/{mod.rs,dictionary_query.rs,dictionary_match.rs,dictionary_rule_failure.rs,dictionary_lookup_result.rs,ports/mod.rs,ports/dictionary_repository.rs,usecases/mod.rs,usecases/lookup_dictionary.rs}`；
- 修改 `src/{error.rs,lib.rs}`。

**Data**（`crates/xy-reader-data/`）
- 新增 `src/dictionary/{mod.rs,dictionary_rule_executor.rs,dictionary_repository.rs}`；修改 `src/lib.rs`。

**Feature**（`crates/xy-reader-feature/`）
- 新增 `src/dictionary/{mod.rs,state.rs,feature.rs}`；修改 `src/lib.rs`。

**Host**（`crates/xy-reader-host/`）
- 修改 `src/{lib.rs,bootstrap.rs}`；新增 `tests/t_vs21_dictionary.rs`（2 项）。

**App（`apps/reader-slice/`）**
- 新增 `src/reader_text.rs`（188 行）、`ui/components/ReaderText.slint`（289 行）、`ui/components/ReaderDictionarySheet.slint`（320 行）；
- 修改 `ui/theme.slint`（91 行）、`ui/page_ui.slint`（409 行）、`ui/app.slint`（686 行）、`ui/pages/ReaderPage.slint`（757 行）、`src/shell/overlay.rs`（176 行）、`src/{main.rs,app_state.rs,ui_model.rs}`、`src/bindings/{reader.rs,settings.rs}`。

**文档与证据**
- 修改 `XY-DESIGN-006`、`XY-DESIGN-007`（归档为决策记录）、`XY-SPEC-003/004`、`XY-ARCH-005/007/008`、`XY-PLAN-006/007`、`XY-IMPL-020 §16`、`README.md`、`XY-OVERVIEW-001 v1.7`、`00-项目文档总索引.md`（v4.36）；
- 证据目录 `docs/test/evidence/vs-21/` 共 18 张 PNG。

## 3. 接口与数据登记

- **模型（Core Dictionary 域）**：`DictionaryQuery`、`DictionaryMatch`、`DictionaryRuleFailure`、`DictionaryLookupResult`；错误 `ReadingError::RuleFailed { failures }`。
- **端口**：`DictionaryRepository::lookup(&str)`；Data 内部窄端口 `DictionaryRuleExecutor::execute(&DictRule, &str)`（不属 Core，Host 注入 `FixtureDictionaryExecutor`）。
- **用例**：`LookupDictionary::execute(&str)`（trim 校验后委托端口）。
- **Feature/Host 命令**：`DictionaryFeature::{lookup,retry,clear}`、`DictionaryState`/`DictionaryStatus`；`ReaderSliceHost::{dictionary,dictionary_mut}`。
- **数据/迁移**：无新表、无新迁移，schema 仍 **v11**；复用 VS-09 `dict_rules`（只读执行，不新增 CRUD）；备份快照已含 `dict_rules`，恢复后查词按新规则生效（Host 测试锁定）。
- **UI 契约**：`ReaderUi` 62 属性/40 回调；新增 `ReaderCharCell` 结构体；`Overlay::ReaderDictionary` 优先级 7；无新增 `Route`/页面 ID/global；不新增底栏或三点菜单项。

## 4. 交互与实现口径（实现锁定）

- **字符布局**：`ReaderTextLayout::build` 把章节正文按 `chars()` 拆成 `ReaderTextCell { index, ch, x, y, w, h, line }`；CJK 宽=字号、ASCII 0.56/0.62、空格 0.38、`\n` 换行；宽度下限 40px；`cell_at` 先命中当前/邻近字符（容差 2px），未命中取最近字符；选区为字符索引半开区间 `(start,end)`，`selection_text` 按字符区间切片，`selection_rect` 返回选区包围盒。
- **长按与扩选**：`TouchArea` 位于标题占位下方（`title-height = show-title ? page-font-size + 30px : 0`）；按下启动 450ms Timer，移动超过 7px 取消；到时长按取 `cell_at` 设 anchor 与单字选区并隐藏 chrome；已有选区时按下/按住走 `drag-extend`，按 anchor 与当前字符计算半开区间（反向拖动自动 `(min, max+1)`）；没有选区时轻点在左/中/右三区分别回调 `zone-clicked(-1/0/1)`，中区切换 chrome。
- **切换新选区**：已有选区时再次长按按「拖动扩选」处理（anchor 不变）；要开始新选区，先点击选区外/留白或按 Esc 取消，再长按新词——实测与代码一致。
- **操作条**：宽 152px、高 44px、圆角 14px；位于选区上方居中，上方不足翻到下方，水平 clamp 到阅读框内 8px；`复制` 为次按钮、`查词` 为主按钮（强调实色，聚焦时切回 `reader-fg`），中间竖向分隔；两按钮为 `FocusScope`，Tab 可聚焦、Enter/Space 触发（实测 Tab 焦点环、Tab→查词→Enter 打开词典）；复制完成显示 toast「已复制选中文字」，不改变选中文本。
- **查词流程**：Binder 读取当前 `page_text` 与选区得到查询词 → trim 为空时 toast「请选择要查询的文字」→ 推入 `Overlay::ReaderDictionary` 并保持 chrome 隐藏 → 投影 `loading`（查询词=选区原文 trim，清旧结果/错误）→ 同步调用 `host.dictionary_mut().lookup(&query)` → `sync_reader_overlays` 后投影结果；不调用翻页/保存进度，不读会话时间，不写书签/缓存。
- **状态映射**：`DictionaryStatus::Loading` → `loading`；`error.is_some()` → `failed`；`result.matched.is_some()` → `hit`；`attempted_rules == 0` → `no-rules`；其余 → `nomatch`；未打开时为 `idle`。由于当前执行器为同步夹具调用，`loading` 只做短暂投影，实测未捕获独立加载帧（状态与文案已实现，见 §8）。
- **关闭顺序**：Esc/返回先按 `dismiss_priority` 关顶层：`ReaderDictionary`=7 在 `ReaderSettings`=6 之后、`ReaderToc`=9/`More`=8 之前；关闭词典仅移除 Overlay，选区与操作条保留，同时清空 UI 词典投影（`sync_reader_overlays`）；再次 Esc 或点击选区外取消选区；离开阅读/切书清空选区与词典状态。
- **文档校准**：`XY-DESIGN-006 §4.8` 由「按字/词扩选待定、chrome 降低不透明度、再次长按切换新词、仅结果区滚动、≤760 显示拖动条」校准为已实现口径（字符级、隐藏 chrome、已有选区再长按为拖动扩选、结果区未做内部滚动、641–760 显示拖动条）。

## 5. 测试与构建证据

| 命令 | 结果 |
|---|---|
| `cargo fmt --all --check`（根）与 `apps/reader-slice` `cargo fmt --all --check` | 通过 |
| `cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host --offline` | **138 passed / 0 failed**（Core 26 / Data 14 / Platform 11 / Feature 8 / Host 79；较 VS-20 的 119 新增 19：Core +4、Data +9、Feature +4、Host +2） |
| `cargo test --workspace --offline` | **276 passed / 0 failed**（较 VS-20 的 257 新增 19） |
| `cd apps/reader-slice && cargo test --offline` | **16 passed / 0 failed**（较 VS-20 的 12 新增 4：`reader_text.rs` 3 + `overlay.rs` 1） |
| `cd apps/reader-slice && cargo build --offline` | 通过、**零告警** |
| `python3 tools/ui_gate.py` | 通过：`app.slint=686 行；errors=0 warnings=0`（上限 760） |

新增/更新的自动化覆盖：
- Core 4 项：`DictionaryQuery::parse` trim 与空串拒绝；`LookupDictionary` trim 后调用仓储、空串不调用仓储、`RuleFailed` 结构透传；
- Data 9 项：无启用规则返回 `attempted_rules=0`；按 `sort_order ASC, name ASC` 排序并首条命中短路；禁用规则跳过；正常未命中含已尝试数；未知执行器失败被收集而非伪造；先失败后命中仍返回命中；非法规则不返回假释义；规则 CRUD 后下次查词生效；夹具执行器只识别 `fixture://dict` 与固定示例词；
- Feature 4 项：命中/未命中/失败/空查询与 `retry/clear` 状态及统一错误文案（「没有规则命中…」且不重复「查词失败：」前缀）；
- Host `t_vs21_dictionary` 2 项：无规则→命中→失败→禁用后未命中→重新启用全链路；查词不改书名/页码/偏移/当页文本与书签数，备份恢复含 `dict_rules` 后查词生效；
- 切片 4 项新增：`ReaderTextLayout` 空文本/换行/半开区间/命中与包围盒（3 项）、`Overlay::ReaderDictionary` 优先级 7 位置（1 项），并更新关闭顺序断言。

## 6. 界面实测（Xvfb `:99` + Openbox，`docs/test/evidence/vs-21/`）

> 环境：Xvfb `:99` screen 1920×1080；应用 `DISPLAY=:99 XINGYUE_SLICE_DATA_DIR=/tmp/vs21-data ./apps/reader-slice/target/debug/xingyue-reader-slice`。因无 sqlite3 CLI，在应用停止后用 Python `sqlite3` 向 `/tmp/vs21-data/reader-slice.db` 的 `dict_rules` 写入两条规则：`dict-fixture`「夹具词典」`fixture://dict`（启用，sort 10）、`dict-offline`「未接线离线词典」`https://dict.example.com/{q}`（按场景切换启用，sort 20）；无规则态以仅含规则管理入口的干净数据目录复核。主要为纸白主题，另切换阅读主题=深色验证主题 token。

| 场景 | 实测结果 | 截图 |
|---|---|---|
| 1280×800 首次进入阅读页 | 正文按字符网格正常渲染，章标题首屏可见，无横向溢出 | `01-wide-reader.png` |
| 长按「星」拖到「阅」 | 两字选区高亮，上方显示操作条「复制｜查词」，chrome 隐藏 | `02-wide-selection-bar.png` |
| 点击「复制」 | 系统剪贴板 `xclip -o -selection clipboard` 输出 `星阅`，toast 显示「已复制选中文字」 | `03-wide-copy-toast.png` |
| 点击「查词」（命中） | 底部居中 720px 浮层显示查询词「星阅」、命中徽标、词头/释义、「规则：夹具词典 · 来源：fixture://dict」 | `04-wide-hit.png` |
| Esc 关闭词典后再 Esc/点击留白 | 第一次 Esc 关词典保留选区与操作条，再 Esc/点选区外清空选区 | `05-wide-selection-cleared.png` |
| 选「切片」点「查词」（无离线规则） | 显示「未找到释义」「已尝试 1 条启用规则，均未命中。此状态为正常结果态，不会打断阅读。」 | `06-wide-select-qiepian.png`、`07-wide-nomatch.png` |
| 720×520 阅读页重排 | 正文自动重排为 6 个可见段、footer 显示第 1/4 屏 25%，无横向溢出 | `08-reader-720x520.png` |
| 720×520 长按选「星阅」 | 选区与操作条正常，操作条在带章标题首行时覆盖标题区域但可读；窄布局触发 `ReaderDictionarySheet` 宽 696px | `09-selection-720x520.png` |
| 720×520 命中 / 未命中 | 命中态浮层宽 `720-24=696px`、底距 12px、顶部显示 4px 拖动条，高度随内容；未命中态（误选「：星」）同样正常显示 | `10-dict-hit-720x520.png`、`10-dict-nomatch-720x520.png` |
| 启用未接线离线规则后选「切片」查词 | 显示「规则失败」徽标、「查词失败」、说明「没有规则命中，且至少一条启用规则执行失败。」+「· 未接线离线词典：词典规则执行器尚未接入网络/规则引擎」+ 重试/关闭 | `11-wide-failed.png` |
| 点击中部呼出 chrome | 顶部返回/菜单/三点、底栏上一章/目录/设置/下一章与翻页圆钮/进度正常 | `12-wide-chrome.png` |
| 打开三点菜单 | 仍为现有 6 项（换源/刷新/离线缓存·暂不可用/添加书签/重新分段·暂不可用/日志·暂不可用），未新增查词项 | `13-wide-more-menu.png` |
| 深色主题选区操作条 | 操作条深底亮字可读，查词按钮聚焦态清晰 | `14-dark-selection-bar.png` |
| 深色主题词典命中 | 浮层深色底、标题/释义/规则来源文字清晰，选中词仍保留 | `15-dark-hit.png` |
| 键盘可达性 | 长按选区后 Tab 聚焦「复制」，再 Tab 聚焦「查词」按 Enter 打开词典命中 | `16-dark-keyboard-lookup.png` |
| 无启用词典规则 | 显示「未配置启用的词典规则」+ 去规则管理说明 | `17-wide-no-rules.png` |

> 证据目录 `docs/test/evidence/vs-21/` 共 **18 张**。说明：`17-wide-no-rules.png` 采集自去重前构建，页面状态与最终一致；`loading` 为同步查词前的短暂投影未捕获独立帧；`≤640px` 紧凑断点因桌面最小窗口宽 720 未实测。

## 7. 自查与复核

- **分层**：Core `dictionary/` 仅纯领域模型/端口/用例；Data 依赖 Core 的 `RuleRepository` 与内部 `DictionaryRuleExecutor`，不反向依赖 Platform；Feature 只依赖 `LookupDictionary`；Host 仅装配与注入；UI Binder 只经 `host.dictionary()`/`dictionary_mut()` 与投影，不访问规则表；未新增 `let _ =` 吞错。
- **范围**：仅阅读页选词/操作条/词典浮层与 `OverlayStack` 新变体；未新增 Route/页面/global，未修改底栏与三点菜单；不触碰既有翻页、目录、设置、书签与缓存逻辑。
- **数据**：复用 `dict_rules`，无新表/迁移，schema v11 不变；备份恢复已有 `dict_rules` 数据集，恢复后查词立即生效；查词不写阅读进度/会话/书签/缓存（Host 测试断言页码/偏移/当页文本/书签数不变）。
- **错误文案去重**：Feature `RuleFailed` 格式化不再带「查词失败：」前缀，UI 标题只显示一次「查词失败」，正文为结构化失败说明与逐条规则原因；`Feature` 与 `Host` 测试已同步断言「没有规则命中」。
- **UI 门禁**：`app.slint=686`，0 errors/0 warnings；`theme.slint` 外无硬编码颜色/字号；新增 3 个主题 token 覆盖选区/操作条；`ReaderPage` 757 行、`ReaderText` 289 行、`ReaderDictionarySheet` 320 行均在拆分标准内。
- **文档**：`XY-DESIGN-006 §4.8` 已按实现校准（字符级、隐藏 chrome、拖动扩选语义、窄布局条件、结果区无内部滚动）；`XY-DESIGN-007` 已标确认归档；总索引升至 v4.36；`XY-PLAN-006/007`、`XY-SPEC-003/004`、`XY-ARCH-005/007/008`、`XY-IMPL-020 §16`、README、OVERVIEW 已同步。

## 8. 已知边界与不做项

1. **词典规则执行器为夹具**：当前仅 `FixtureDictionaryExecutor` 识别 `fixture://dict` 的「星阅」「剑」「剑意」，其他 `url_rule` 返回结构化「规则执行器尚未接入网络/规则引擎」；未接入真实网络/JS/规则引擎，不提供真实在线释义；后续按 `XY-ARCH-010` 接入并替换执行器。
2. **字符级选区而非词级**：长按命中单字符、拖动按字符扩展，不做中文分词/词边界扩展；如需词级选词需扩展 `ReaderTextLayout` 分词逻辑并在文档另立口径。
3. **已有选区再长按不切换新词**：按「拖动扩选」处理（anchor 不变）；切换新词需先点选区外或 Esc 取消选区；实测符合当前规范。
4. **操作条覆盖章标题**：选中首行文字时操作条显示在选区上方，会覆盖章标题区域（文字仍可读）；未调整章标题留白，列为视觉待优化项。
5. **词典浮层结果区未做内部滚动**：面板高度以 `sheet-max-height` 封顶，但结果内容未加 ScrollView；当前 720×520 与 1280×800 实测文案均未溢出，若失败规则很多导致内容超出最大高度，需补结果区滚动。
6. **`≤640px` 未桌面实测**：组件按 `compact` 贴底全宽实现，但 Windows 桌面最小窗口宽 720px，Xvfb 实测断点为 1280×800 与 720×520；移动端/窄壳后续单独验收。
7. **`loading` 态为短暂投影**：查词为同步调用，UI 已支持 `loading` 文案/状态映射，但实测无法稳定截取独立加载帧；接入异步执行器后需补加载态与取消/防抖测试。
8. **不做项**：在线词典、AI 释义、划词翻译/朗读、词典规则编辑器增强（规则 CRUD 仍归 VS-09）、新表/新迁移、底栏/三点菜单新增查词入口；`XY-SPEC-004 S4/M7` 其余非词典验收项不在本切片范围，不宣称全量通过。
9. **平台范围**：仅在 Linux Xvfb + Openbox 下以桌面壳实测（浅色/深色），未在 Windows 目标实机运行，未做 Android 新基线壳验证；移动端触摸长按/剪贴板能力需后续平台验收。

## 9. 复核结论

- **VS-21 单切片闭环完成**；`XY-PLAN-006` 既定 VS-16～VS-21 全部完成，后续无既定切片。下一阶段为横切待办：按 `XY-ARCH-010` 准备真实网络/JS 源与词典规则执行器接入，按 `XY-ENG-002` 扩展架构门禁/CI，并按计划安排 Windows 实机验收。

## 后续口径同步（2026-12-28，`XY-PLAN-021 §10`，GAP-078）

- 查词取消贯通：`DictionaryRepository::lookup_with_cancel`、`DictionaryRuleExecutor::execute_with_cancel` 默认委托旧接口；Store 逐规则检查取消、`RealDictionaryExecutor` 传 cancel 至 `HttpFetcher::fetch`，桌面/测试 `CompositeDictionaryExecutor` 同步覆盖；`DictionaryLookupTask` 持 `SourceCancel`，Feature prepare/clear 取消旧请求，补 `clear_cancels_inflight_lookup_task` 单测；提交失败写安全中文错误重投影。慢源取消/worker 释放待真实复核。
