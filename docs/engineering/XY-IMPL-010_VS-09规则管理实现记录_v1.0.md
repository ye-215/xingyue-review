# XY-IMPL-010：VS-09「规则管理」实现记录 v1.0

> 依据：`XY-SPEC-006` v1.0 §`replace_rules` / `txt_toc_rules` / `dict_rules`、`XY-SPEC-007` v2.0 §2.2 / §6 / §7 / §8、`XY-ARCH-005` v1.1 §2.6 / §4.1 / §8.1、`XY-ARCH-007` v1.1、`XY-ENG-001` v1.0、`XY-DESIGN-004` v1.1 §7。
> 范围：新基线 `crates/xy-reader-*` 与 `apps/reader-slice`；不触碰旧 `apps/android`、旧 `xy-storage`。

## 1. 本切片范围

VS-09 只做规则数据与管理界面，不执行规则（规则应用归 VS-10）：

- 新增三张用户权威规则表 `replace_rules`、`txt_toc_rules`、`dict_rules` 及迁移 `0008_create_rules`；
- 规则中心页支持分类切换（替换净化 / TXT 目录 / 词典）、列表、新增、编辑、启停、删除；
- 替换净化维护名称、分组、匹配模式、替换文本、正则开关、标题/正文作用范围、包含/排除范围、超时、启用、排序；
- TXT 目录规则维护名称、章节规则、卷名规则、示例、启用、排序；
- 词典规则维护名称、查词 URL、显示规则、启用、排序；
- E2 设置维护页的「替换净化」「TXT 目录规则」「词典规则」入口接入规则中心对应分类；
- 规则纳入本地备份/恢复；清章节缓存不删除规则；不预置任何伪造规则。

不做：替换执行、TXT 目录解析、词典查词、Legado 规则导入导出、规则调试、正则测试器、高亮标签规则、规则订阅。

## 2. 分层落位

| 层 | 新增/修改 |
|---|---|
| Core | `source/rule.rs`（`RuleKind`、`ReplaceRule`、`TxtTocRule`、`DictRule`、`Rule`、三类输入与 `RuleSaveRequest`）；`source/ports/rule_repository.rs`；`source/usecases/` 新增 `list_rules`、`save_rule`、`delete_rule`、`set_rule_enabled`。 |
| Data | `source/source/rule_store.rs`（`RuleStore`）；`source/repository/rule_repository.rs`（`DefaultRuleRepository` 实现 `RuleRepository`）。 |
| Platform | 迁移 `0008_create_rules.sql`；`database/stores/rule_store.rs` 实现三类规则列表、保存、删除、启停；`backup_store.rs` 纳入 `replace_rules`、`txt_toc_rules`、`dict_rules`；迁移版本升至 8。 |
| Feature | 新增 `rule/{state,feature}.rs`（`RuleState` / `RuleFeature`），维护当前分类、列表、编辑态、提示与错误。 |
| Host | 组装 `DefaultRuleRepository`、`ListRules`、`SaveRule`、`DeleteRule`、`SetRuleEnabled`、`RuleFeature`，提供 `rules()` / `rules_mut()`。 |
| UI | `app.slint` 新增规则中心页与同页编辑器；E2 三个规则入口分别打开对应分类；`bindings/rule.rs` 统一映射列表与表单快照。 |

## 3. 数据与不变量

- 三张表字段与 `XY-SPEC-006` 一致；替换净化索引 `idx_replace_rules_enabled_order (is_enabled, sort_order)`；
- 列表排序：替换净化/TXT 按 `sort_order ASC, updated_at DESC, name ASC`，词典按 `sort_order ASC, name ASC`；
- 保存校验：名称非空；替换净化匹配模式非空、标题/正文至少勾选一个、超时 > 0；TXT 至少填写章节规则或卷名规则；词典 URL 非空；校验失败不落库；
- 词典规则名称唯一，重复保存返回明确错误；
- 更新不存在的规则返回错误，不静默插入；
- 三张表均为用户权威数据，可备份、清缓存不删除；备份恢复包含三张规则表。

## 4. 校验结果

- `cargo test -p xy-reader-core -p xy-reader-platform -p xy-reader-host`：Core 10 + Platform 6 + Host 27（A 1 / B 1 / C 11 / D 1 / E2 4 / P1 3 / VS-08 3 / VS-09 3）= **43 passed**；
- 新增 `crates/xy-reader-host/tests/h_rules.rs` 覆盖：三类规则 CRUD/排序/启停、非法输入拒绝、清缓存保留规则、备份往返、规则存在不影响阅读主路径；
- 迁移版本升至 8，相关 schema_version 断言同步更新；
- `cargo build --manifest-path apps/reader-slice/Cargo.toml`：构建通过。

## 5. 边界与后续

- 本切片不读取规则参与正文/目录/查词，`ReaderFeature` 与加载链路未接入规则引擎；
- 下一步 VS-10 规则应用：替换净化接入标题/正文加载，TXT 目录规则接入本地 TXT 目录解析，词典规则接入查词入口；
- 后续仍按顺序推进：VS-11 换源 → VS-12 书架管理 → VS-13 本地导入与添加 URL → VS-14 首页补全。
