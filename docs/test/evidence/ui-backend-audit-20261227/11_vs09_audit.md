# VS-09 规则管理 · 阶段 2 垂直切片复核（主机 A 初检）

- 审计日期：2026-12-27
- 排查计划：`XY-PLAN-017`（UI 改造后端闭环与垂直切片复核排查）
- 切片：`VS-09 规则管理`（`XY-IMPL-010`，叠加 `XY-IMPL-020 §7.3 / §9 / §10`、`XY-DESIGN-004/005/006`、`XY-PLAN-016` 与最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`）
- 主机 A 分支：`task/vs09-audit-a`（基线 `task/vs08-audit-a @ 10a7d4f`；工作树 `/home/user/Doubao/chats/38461405970773506-vs09-audit-a-20261227`）
- 主机 B：当前不可用，本片完成后提供可转发提示词（§7），待主机 B 恢复后复核
- 本轮范围：**只读审计**——未改业务代码、UI、schema、依赖；新增审计文档与 `host-a/vs09_*` 证据
- 初检结论：**暂不判 A**；新增 `GAP-025`～`GAP-029`、`OBS-021`～`OBS-023`，待主机 B 真实 UI/自动化复核与用户确认修复批次

## 1. 范围与不变量核对

`XY-IMPL-010` 范围：三张用户表 `replace_rules` / `txt_toc_rules` / `dict_rules`（迁移 `0008_create_rules.sql`），规则中心分类切换、列表、新增/编辑/启停/删除；替换净化、TXT 目录规则、词典规则字段维护；E2 设置与维护页三个入口接入；规则纳入备份；清缓存保留；不预置规则。范围为管理闭环，不包含规则执行器实现（归 VS-10 / VS-13 / VS-21）、Legado 导入导出、规则调试/正则测试器、高亮标签与规则订阅。

| 不变量（`XY-IMPL-010` §1） | 源码/实测 | 结论 |
|---|---|---|
| 名称非空；替换模式非空；标题/正文范围至少勾一项；超时 > 0 | `save_rule.rs` 校验；`h_rules::invalid_rules_are_rejected_without_persisting` 通过 | 基本满足（错误文案见 GAP-026） |
| TXT 至少填章节规则或卷名规则 | `save_rule.rs` 校验；`h_rules` 通过 | 满足 |
| 词典查词 URL 非空；词典名称唯一、重复保存返回明确错误 | 新增重复名称映射为 `DataError::Invalid(词典规则名称已存在: …)`；**编辑重命名撞名走 SQLite `UNIQUE` 原始错误**（探针 `dict_dup_update_display`） | **不满足「明确错误」** → GAP-025 |
| 更新不存在规则返回错误 | 返回 `replace rule not found: <id>`（内部标识直出） | 返回错误符合，文案不合 → GAP-026 |
| Replace/TXT 排序 `sort_order ASC, updated_at DESC, name ASC`；Dict `sort_order ASC, name ASC` | `rule_store.rs` + `h_rules::three_rule_kinds_support_crud_order_and_enable` | 满足 |
| 规则纳入备份、清缓存保留、不预置伪造规则、不影响阅读 | `h_rules::cache_clear_keeps_rules_backup_roundtrips_and_reading_is_unaffected`、`i_rule_application` 4 项通过 | 满足 |

补充核对：迁移目录只有 `0001`～`0011`，`LATEST_SCHEMA_VERSION = 11`，无新增表/迁移；`Cargo.lock` 无改动。

## 2. 五层链路静态核查

1. **Model / 端口**：`crates/xy-reader-model/src/source/rule.rs`（191 行）定义 `Rule` / `RuleKind` / `ReplaceRuleInput` / `TxtTocRuleInput` / `DictRuleInput`；`parse_rule_sort_order`、`parse_rule_timeout_ms` 返回纯中文错误；`ports/rule_repository.rs` 28 行。
2. **UseCase**：`crates/xy-reader-app/src/source/usecases/save_rule.rs` 校验三类的名称/模式/作用域/超时/TXT 章节或卷名/词典 URL，错误统一 `ReadingError::InvalidInput("中文原因")`；`list_rules` / `delete_rule` / `set_rule_enabled` 提供列表/删除/启停。
3. **Store**：`crates/xy-reader-store/src/database/stores/rule_store.rs`（335 行）三表 CRUD；`save_dict_rule` 仅在 INSERT 分支捕获 `UNIQUE`，UPDATE 分支走 `db_err(error)` → `storage error: UNIQUE constraint failed: dict_rules.name`（GAP-025）；备份 `backup_store.rs` 覆盖三表。
4. **App / Feature / Host**：`crates/xy-reader-app/src/features/rule/feature.rs`（203 行）、`state.rs`（12 行）；`RuleFeature` 提供 `select_kind` / `begin_create` / `begin_edit` / `cancel_edit` / `save_replace` / `save_txt` / `save_dict` / `delete` / `toggle_enabled` / `save_rule` / `reload` / `snapshot`。成功动作写 `message`，失败动作写 `last_error = error.user_message()` 且不清旧 `message`（GAP-026 / OBS-021）。
5. **Binder / UI**：`apps/reader-desktop/src/bindings/rule.rs`（541 行）、`ui/pages/RulePage.slint`（539 行）、`ui/pages/page_ui.slint` `RuleUi`、`ui/app.slint` 路由 10 与账户菜单：718「规则」→`open-rules(0)`、719「字典规则」→`open-rules(2)`；`bindings/maintenance.rs` 维护页三个入口 `open_rules_view(0/1/2)`；`shell/window.rs` Esc / Alt+Left 在规则编辑态整体分发到 `cancel_rule_edit`。
   - `on_cancel_rule_edit` 调 `apply_rule_nav_action(RuleNavAction::Close, false)`：非 dirty 时清 baseline → `cancel_edit()` → `routes.current()==Rules` 时 `routes.back()`，否则 `clear_to(Shelf)`。宽屏左列表+右编辑器的「取消」因此直接退出规则中心；窄屏直接离开规则编辑，而非回到列表（GAP-027）。
   - `on_delete_rule_confirmed` / `on_toggle_rule` 失败时在 `apply_rule_snapshot` 后再次 `set_rule_error(error.to_string())`，绕过 `user_message()`，更直接直出原始错误；`on_save_rule` 仅依赖 Feature 快照错误（GAP-026）。
   - `apply_rule_snapshot` 同步 `rule_message` / `rule_error` / 列表 / 编辑态；`reset_rule_form` 与 `RuleFormBaseline` 负责 dirty 判定与 `DiscardRule` 确认。
6. **规则实际应用接线（仅确认边界，归属下游切片）**：
   - 替换净化：`ReplaceRuleTextFilter` 按 `list_rules(Replace)` 顺序执行标题/正文、包含/排除作用域、禁用跳过、非法正则跳过；`i_rule_application` 4/0。**`timeout_ms` 字段未传入过滤执行器**（OBS-022）。
   - TXT 目录规则：`import_local_txt_book.rs` 按 `sort_order` 应用章节/卷名规则；保存时未校验章节/卷名正则合法性（探针 `txt_bad_regex_saved=true`，OBS-023）。
   - 词典规则：`t_vs21_dictionary` 2/0、`u_p4_dictionary_feed_host` 2/0，仅覆盖既有查词与夹具；不将下游应用完备性计入 VS-09 结论。

## 3. 验证与证据（全部真实执行）

证据目录：`docs/test/evidence/ui-backend-audit-20261227/host-a/`

| 检查 | 命令/对象 | 真实结果 | 日志 |
|---|---|---|---|
| 规则管理集成 | `cargo test -p xy-reader-app --test h_rules --offline -j 1` | **3 passed / 0 failed** | `vs09_h_rules.txt` |
| 规则应用/词典关联回归 | `--test i_rule_application --test t_vs21_dictionary --test u_p4_dictionary_feed_host` | **4 + 2 + 2 = 8 passed / 0 failed** | `vs09_related_integrations.txt` |
| App 层单测 | `cargo test -p xy-reader-app --lib --offline -j 1` | **30 passed / 0 failed** | `vs09_app_lib.txt` |
| 只读错误文案探针 | 临时 `vs09_probe.rs`（已删源码，仅留日志） | **1 passed / 0 failed**；记录 GAP-025/026 与 OBS-021/023 实际字符串 | `vs09_probe.txt` |
| 格式 | 根 workspace `cargo fmt --check`；`apps/reader-desktop` 同命令 | 均 exit 0 | `vs09_format_and_gates.txt` |
| UI 门禁 | `python3 tools/ui_gate.py` | `app.slint=742 行；errors=0 warnings=0`（注意：`XY-IMPL-020` 记录的 741 为 M5-6 快照，当前基线为 742） | 同上 |
| 引擎门禁 | `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor']`，errors=0 warnings=0 | 同上 |
| Schema | 迁移目录 + `LATEST_SCHEMA_VERSION` | `0001`～`0011`，`LATEST_SCHEMA_VERSION=11`，无 `0012+` | 同上 |

探针关键实测（原文摘录）：

- `save_empty_display=Err("invalid input: 规则名称不能为空")`；`bad_regex_display=Err("invalid input: 正则表达式无法编译: regex parse error:\n    (\n    ^\nerror: unclosed group")`
- `dict_dup_create_display=Err("invalid input: 词典规则名称已存在: 词典甲")`
- `dict_dup_update_display=Err("storage error: UNIQUE constraint failed: dict_rules.name")`
- `missing_update_display=Err("invalid input: replace rule not found: missing-rule-id")`
- `save_ok_message=Some("已保存替换净化规则")` 后 `save_empty_message_still=Some("已保存替换净化规则")` 且 `save_empty_both_present=true`；`toggle_message=Some("已停用规则「正常规则」")` 后坏正则保存失败，旧成功消息仍在。
- `txt_bad_regex_saved=true`（TXT 坏章节正则 `(` 可保存）。

受限未执行：未跑全 workspace 全量（主机 A 4 GiB 资源遵循前序口径只跑定向回归）；Android NDK、私有 fixture 语料、托管 CI、真实外网词典源未执行；不声称这些通过。

## 4. 缺口（GAP）

> 编号续既有：上一片 VS-08 到 `GAP-024`、`OBS-020`。

| 编号 | 级别/类别 | 位置 | 问题与证据 | 修复方向 |
|---|---|---|---|---|
| **GAP-025** | P2 / B+D（存储+UI 错误文案） | `crates/xy-reader-store/src/database/stores/rule_store.rs` `save_dict_rule` UPDATE 分支 | 词典规则编辑重命名为已存在名称时，数据正确拒绝但返回 `storage error: UNIQUE constraint failed: dict_rules.name`；违反 `XY-IMPL-010 §1`「词典名称唯一、重复保存返回明确错误」。探针 `dict_dup_update_display` 实测；新增重名才有中文映射。 | UPDATE 分支同样捕获 `UNIQUE` 并映射为领域错误（建议「词典规则名称已存在，请更换名称」，不拼 SQL/表名）；保留错误日志仅进技术日志；补 E2E/集成测试覆盖新增重名与编辑重名两条路径。 |
| **GAP-026** | P2 / D+E（UI 错误呈现） | `features/rule/feature.rs` 各失败分支；`bindings/rule.rs` `on_delete_rule_confirmed` / `on_toggle_rule` | 规则页错误直出英文前缀、内部 ID、正则引擎多行解析报错与 SQLite 约束名：`invalid input: 规则名称不能为空`、`storage error: …`、`invalid input: replace rule not found: missing-rule-id`、`invalid input: 正则表达式无法编译: regex parse error: …`。`RuleFeature` 仍用 `error.user_message()`，Binder 删除/启停又在快照后覆盖为 `error.to_string()`；仓库已有 `shared::error_text::safe_error_text` 但规则 Feature/Binder 未接入。 | 统一经 `safe_error_text`/领域错误映射输出安全中文；校验失败给中文用户可读原因（正则错误可保留「正则表达式无法编译，请检查括号/转义」类可读信息，不直出英文栈/行号详情）；Binder 删除/启停失败不得用 `to_string()` 覆盖快照安全文案；错误技术细节进日志；补对应单元/集成测试。 |
| **GAP-027** | P2 / D+UI（交互） | `bindings/rule.rs` `on_cancel_rule_edit`；`app.slint` / `shell/window.rs` Esc / Alt+Left 路由 10 分支 | 宽屏规则列表+右栏编辑器中点「取消」、按 Esc 或 Alt+Left（编辑态无修改时）执行的是 `RuleNavAction::Close` 的整页关闭：从维护页进入会退回设置与维护页、从账户菜单进入会 `clear_to(Shelf)` 回书架；窄屏直接离开规则页，无法回到规则列表。与 `XY-IMPL-020 §10` 明确登记的「Esc 在规则/书源编辑右栏取消编辑」相反；与 `XY-DESIGN-005` 左列表+右表单的「取消编辑」直觉不符。旧构建辅助截图 `vs09_prescreen_after_cancel.png`：点取消后落回设置与维护页；当前源码路径未改。 | 将取消编辑与关闭规则页解耦：编辑态下「取消」/Esc/Alt+Left 仅退出编辑（宽屏清空编辑选择回到空态，窄屏回列表），保留规则页；仅在无编辑器打开时 Esc/返回才关闭规则页（dirty 仍走 `DiscardRule` 确认）；顶部返回/关闭图标保持整页关闭；补对应 Binder 行为测试或主机 B UI 复核。 |
| **GAP-028** | P2 / D+UI（对齐最新整合原型） | `RulePage.slint` 整页结构/标题/文案；`bindings/rule.rs` 表单动作 | 与最新整合原型 `ui-prototype-paper-ink-integrated-v1.html`（规则数据与编辑渲染脚本）存在结构性差异：① 标题/说明：原型「规则」+ `N 条规则 · 已启用 M`，现状「规则中心」+ 固定说明；② 列表：原型单列表按 `替换净化/字典规则/TXT 目录规则` 分组、组头显示条数/启用数、行右侧开关，现状三分类页签+卡片（编辑/停用/删除三按钮+状态文字），无分组合览；③ 编辑器：原型右栏有规则名称/规则类型/作用范围/匹配模式下拉、查找/替换多行文本、重置/保存；现状按分类页签直接进入对应表单，无「规则类型」选择，无「重置」，按钮为「保存规则/取消」（且取消误关闭见 GAP-027）；④ 术语「词典规则」（页签/维护入口）与原型/账户菜单「字典规则」不一致；⑤ 说明称「修改规则会立即保存并在后续阅读与解析中生效」，实际需显式点击保存，且 TXT 目录规则仅对新导入生效。`XY-IMPL-020 §7.3` 只记录当时 3 页签实现，`XY-PLAN-016 Phase 7` 页面清单虽含规则但未找到规则页专门对齐/验收记录。 | 作为后续 UI 对齐批次（须用户确认优先级）按最新整合原型重排规则页信息架构与文案；保留真实后端字段（词典 URL/显示规则、TXT 章节/卷名/示例、超时/排序等原型未细化的字段不得为对齐而删除，可用分组/二级表单/高级区承载）；同步修正说明文案；更新设计/实现记录；本轮只读不改。 |
| **GAP-029** | P2 / D+UI（表单可用性） | `RulePage.slint` `RuleEditorPanel` 字段与标签 | 编辑器多数输入框仅用 placeholder 充当标签：`LineEdit { placeholder: "规则名称" }`、`"分组（可选）"`、`"匹配模式"`（实为匹配模式/表达式输入，文字有歧义）、`"替换为"`、作用域输入；超时 `3000`、排序 `0` 两个预填字段**没有可见标签**，旧构建辅助截图 `vs09_prescreen_rules_new.png` 中只显示裸 `3000`/`0`，用户无法识别含义；正则/标题范围/正文范围/启用均只有「xxx：开/关」按钮，缺少字段级语义组织。 | 每个字段使用持久可见中文标签+单位（如「超时（毫秒）」「排序（越小越靠前）」）；表达式/替换支持多行文本域并避免「匹配模式」误称；按原型右栏分组排布并保留键盘可达；在 1280×800 与 720×520 真实 UI 复核无裁切/滚动问题。 |

## 5. 观察项（OBS）与边界（C）

- **OBS-021（行为观察，P3）**：`RuleFeature` 失败时只写 `last_error`、不清 `message`；同一次进入规则页内「先成功、后失败」会让 `snapshot.message` 与 `snapshot.error` 同时存在，界面绿色成功条与红色错误条并存（探针 `save_empty_both_present=true`、`bad_regex_message_still`；旧构建可复现路径为保存成功后新建规则留空保存）。切换分类/重新进入会清 `message`。修复 GAP-026 时建议失败动作清旧 `message`。
- **OBS-022（字段语义观察）**：`timeout_ms` 在模型/表单/校验/存储均存在且要求 > 0，但替换过滤执行 `ReplaceRuleTextFilter` 未接收该参数，Rust `regex` 本身线性时间；当前为「可编辑但不生效」字段。需产品/设计确认是移除展示、标注仅兼容 Legado，还是未来接执行器超时预算（非 VS-09 管理 CRUD 缺陷，先登记不扩改）。
- **OBS-023（校验一致性观察）**：TXT 目录规则章节/卷名正则保存时不做静态校验（探针 `txt_bad_regex_saved=true`），导入时非法规则被跳过并回退默认解析，不破坏导入但用户无保存期提示；原型提示有「保存时会静态校验」，建议后续确认是否补保存校验与中文提示。
- **C 边界**：三分类 CRUD/排序/启停/删除、备份往返、清缓存保留、不影响阅读由 `h_rules` 3/0 与探针覆盖确认，无 schema 变更；规则执行/下游切片（VS-10/VS-13/VS-21）按已有实现记录与定向回归确认真实接线即可，不把未覆盖的 Legado 导入导出/调试器/高亮/订阅纳入本片；`XY-DESIGN-004` 215 行「P0 不实现列表/编辑 UI」为历史阶段口径，当前实现已超出，不视为缺陷；`XY-IMPL-020` 记录的三页签为既有实现事实，不豁免与最新原型的差异（GAP-028）。

## 6. 旧构建辅助 UI 预观察（非正式复核）

- 运行对象：旧构建二进制 `/home/user/.cache/xy-slice-target/debug/xingyue-reader-slice`（2026-12-26 05:41），隔离数据目录 `/tmp/vs09-old-data`，Xvfb `DISPLAY=:99`；**早于 M5-6 壳改名与 UI 整合收口，不是当前基线正式证据**。
- 辅助截图已归档 `host-a/`：
  - `vs09_prescreen_rules_empty.png`：规则中心宽屏空态（标题「规则中心」、说明、三分类页签、左列表「规则列表 · 0 条」、右空态）。
  - `vs09_prescreen_rules_new.png`：新建替换净化规则编辑态；可直观看到超时 `3000`、排序 `0` 仅裸数字无标签，字段主要靠 placeholder。
  - `vs09_prescreen_save_error.png`：表单留空点保存，顶部错误条直出 `invalid input: 规则名称不能为空`（GAP-026 辅助实证）。
  - `vs09_prescreen_after_cancel.png`：点「取消」后退出规则页落回「设置与维护」页（GAP-027 辅助实证）。
- 与当前源码的关系：`git diff 413ba71 31c9407 -- apps/reader-slice/ui/pages/RulePage.slint apps/reader-slice/src/bindings/rule.rs` 显示改动集中在 PaperButton/PaperIconButton 控件替换、标题字体/高度与绑定导入路径，未改变上述路由、错误、取消与字段语义；结构/文案/行为结论同时由当前工作树源码与探针日志确认。最终以主机 B 当前基线构建 1280×800 / 720×520 真实 UI 复核为准。

## 7. 主机 B 可转发提示词（VS-09 只读复核）

> 状态：主机 B 当前不可用，恢复后转发以下提示词即可；不要修改业务代码/UI/schema/依赖。

```text
请基于主机 A 已推送的 `origin/task/vs09-audit-a` 新建独立工作树与分支 `task/vs09-audit-b`（若远端存在同名分支先确认，禁止 force push/改写历史/推 main）。这是 XY-PLAN-017 阶段 2 的 VS-09「规则管理」只读复核任务，禁止修改业务代码、UI、schema、迁移或依赖，只允许在 `docs/test/evidence/ui-backend-audit-20261227/` 下新增 `remote-vs09-b.md` 与 `remote-vs09-b*` 证据文件，并提交推送 `task/vs09-audit-b`。

请先读：`docs/test/evidence/ui-backend-audit-20261227/11_vs09_audit.md`（主机 A 初检报告）、`01_slice_audit_matrix.md`、`02_ui_delta_matrix.md`、`03_gap_register.md`、`04_evidence_index.md`、`docs/plan/XY-PLAN-017*`、`docs/engineering/XY-IMPL-010*`、`XY-IMPL-020*`、`docs/design/XY-DESIGN-004/005/006*` 与最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` 规则管理段落。

复核目标：
1. 静态核对三张表、`save_rule.rs`、`rule_store.rs`、`RuleFeature`、`bindings/rule.rs`、`RulePage.slint`，确认主机 A 的链路描述与行号/路径。
2. 在当前基线构建的桌面壳真实 UI（1280×800 宽屏与 720×520 窄屏）中复核：
   - 三类规则入口（维护页「替换净化/TXT 目录/词典」与账户菜单「规则」「字典规则」）是否可达；
   - GAP-025：新建词典规则「词典甲」「词典乙」后，把「词典乙」编辑改名「词典甲」并保存，界面实际错误文案（预期当前直出 `storage error: UNIQUE constraint failed: dict_rules.name`），确认数据库未被改写；
   - GAP-026：留空名称保存、非法正则 `(` 保存、更新不存在/删除失败等是否直出 `invalid input:` / `storage error:` / 正则多行英文解析或内部 ID；确认 Binder 删除/启停是否存在覆盖错误路径；
   - GAP-027：宽屏打开规则编辑后点「取消」/Esc/Alt+Left 是否直接退出规则中心回到设置与维护页或书架；窄屏取消是否未回列表；dirty 时是否仍弹「放弃修改？」；
   - GAP-028/029：对照最新整合原型检查三分类页签/卡片按钮 vs 单列表分组+开关、标题/说明文案、表单字段与「重置」缺失、超时/排序无可见标签、术语「词典/字典规则」；截图留证并判断级别/是否需修正；可能时 720×520 检查滚动/裁切；
   - OBS-021：同一规则页内成功后再失败，是否同时出现绿色成功条与红色错误条；OBS-022：timeout_ms 是否无执行效果；OBS-023：TXT 章节/卷名非法正则 `(` 是否可保存。
3. 复跑定向验证（4 GiB/单线程约束可用 `--offline -j 1`，记录真实数字）：`cargo test -p xy-reader-app --test h_rules --offline -j 1`、`--test i_rule_application --test t_vs21_dictionary --test u_p4_dictionary_feed_host --offline -j 1`、`cargo test -p xy-reader-app --lib --offline -j 1`、`python3 tools/ui_gate.py`、`python3 tools/engine_gate.py`、`cargo fmt --check`（必要时在桌面壳目录追加同命令）；受限未执行项如实写明，不得把旧构建截图当当前基线证据。
4. 若发现新问题按 GAP-030+ / OBS-024+ 续编号，并同步更新报告、01/02/03/04（仅新增/更新 VS-09 复核结论，不改写主机 A 证据）；交付 `remote-vs09-b.md` 含：环境与时间、构建/启动方式、测试真实结果表、每条 GAP/OBS 的验证结论（确认/否定/需补充）、真实 UI 截图清单与观察、新增问题、受限未执行项、提交哈希与推送分支。完成后把分支与证据路径回报给用户/主机 A。
```

## 8. 本轮文档同步

- 新增：`11_vs09_audit.md`、`host-a/vs09_probe.txt`、`vs09_h_rules.txt`、`vs09_related_integrations.txt`、`vs09_app_lib.txt`、`vs09_format_and_gates.txt`、`vs09_prescreen_{rules_empty,rules_new,save_error,after_cancel}.png`。
- 同步：`01_slice_audit_matrix.md`（VS-09 状态、§3.8）、`02_ui_delta_matrix.md`（§1.7、§13）、`03_gap_register.md`（GAP-025～029、OBS-021～023）、`04_evidence_index.md`（§18）、`docs/plan/XY-PLAN-017*`（切片表、§8.5、当前状态/基线/changelog）、`README.md`、`00-项目文档总索引.md`（v5.02）、`docs/guide/XY-OVERVIEW-001*`（补记 23）。
- 未改：生产代码、UI、迁移/schema、依赖、`Cargo.lock`。
## 9. 单轨轻量复核（2026-12-28，当前审计链 `task/stage3-audit-a @ d6c6ee8`）

- 背景：按 `XY-PLAN-017 §6` 单轨策略，不再等待 `task/vs09-audit-b` 双轨复核；在当前 4 GiB 主机于最新审计链做静态/源码/轻量自动化复核，真实 UI 与桌面壳/根全量进待大内存集中补证清单。
- 基线/范围：`task/stage3-audit-a @ d6c6ee8`；仅改审计文档/证据，不改业务代码/UI/schema/依赖。核对 `XY-IMPL-010`、`XY-IMPL-020 §7.3/§9/§10`、`XY-DESIGN-004/005/006`、`XY-ARCH-005/007/008/009/011` 与最新整合原型规则管理段落。
- 轻量自动化（日志 `host-a/vs09_single_tests.txt`）：`h_rules` **3/0**；`i_rule_application` **4/0**；`t_vs21_dictionary` **2/0**；`u_p4_dictionary_feed_host` **2/0**；`xy-reader-app --lib` **30/0**（均 0 failed / 0 ignored）。
- 门禁/静态（日志 `host-a/vs09_single_fmt_gates.txt`）：根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11（0001～0011，无 0012+）。
- 当前源码复核（日志 `host-a/vs09_single_source_checks.txt`）：
  - **GAP-025 仍存在**：`rule_store.rs` `save_dict_rule` UPDATE 分支仍 `map_err(db_err)?`，仅 INSERT 分支捕获 `UNIQUE` 并映射为「词典规则名称已存在」；编辑重名仍会走 `storage error: UNIQUE constraint failed: dict_rules.name`。
  - **GAP-026 仍存在**：`RuleFeature` 各失败分支仍 `error.user_message()`；`bindings/rule.rs:291`（删除确认）/`:403`（启停）仍 `error.to_string()` 覆盖快照；`rule_repository.rs:73` 仍将正则编译错误拼为 `invalid input: 正则表达式无法编译: {error}`（含英文多行解析）。
  - **GAP-027 仍存在**：`on_cancel_rule_edit`（`bindings/rule.rs:411-417`）仍调用 `apply_rule_nav_action(RuleNavAction::Close, false)`，编辑态取消/Esc/Alt+Left 仍直接关闭整个规则页而非仅退出编辑。
  - **GAP-028 仍存在**：`RulePage.slint` 仍为「规则中心」标题 + 三分类按钮 + 卡片三按钮列表；无分组单列表/行右侧开关/右栏规则类型与重置；「词典」术语与原型/账户菜单「字典规则」仍不一致；说明仍称“修改规则会立即保存”（实际显式保存）。
  - **GAP-029 仍部分存在**：`RulePage.slint` 字段仍主要依赖 `placeholder-text`；`timeout`/`order` 虽带说明性 placeholder（“正则超时（毫秒）”“排序（整数）”），但新建/编辑时预填 `3000`/`0`，placeholder 不显示，仍为无持久可见标签的裸数值；作用域开关/匹配模式/替换仍缺持久标签与多行输入。
  - **OBS-021 仍存在**：`RuleFeature` 失败分支只写 `last_error`、不清旧 `message`；`snapshot` 同时返回旧 `message` 与新 `error`。
  - **OBS-022 仍存在**：`timeout_ms` 仅模型/校验/存储/表单传递，`ReplaceRuleTextFilter` 未消费，仍为可编辑不生效字段。
  - **OBS-023 仍存在**：`normalize_txt` 与 `rule_repository` 对 `chapter_rule`/`volume_rule` 未做保存期正则编译校验，非法正则仍可保存。
- 结论：无新增 GAP/OBS，后续新编号仍自 **GAP-085 / OBS-052** 起；GAP-025～029 与 OBS-021～023 状态不变（待用户确认修复批次）；**VS-09 单轨轻量复核完成，暂不判 A**，真实 UI 待大内存集中补证。
- 待大内存补证清单（VS-09）：桌面壳构建/测试、根全量、Xvfb+openbox 1280×800/960×700/720×520 真实 UI——维护页三入口与账户菜单「规则/字典规则」可达性、新建/编辑/启停/删除、词典编辑重名错误文案、留空/坏正则/不存在 ID 错误文案、旧成功条与错误条并存、宽/窄屏取消与 Esc/Alt+Left 去向、表单字段标签/超时/排序裸值与滚动裁切、三分类结构/标题/术语与最新原型对照、TXT 坏正则保存、重启/备份恢复/清缓存保留与 DB 快照。
