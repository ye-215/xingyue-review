# XY-IMPL-003：VS-03「A 书源就绪」实现记录 v1.0

> **历史路径/当前映射注记（2026-12-28，GAP-004/OBS-005 恢复修复）**：本记录写于旧壳阶段，以下旧名称仅作历史变更说明，不改写当时的验收结论与测试数字：
> - `apps/reader-slice` → `apps/reader-desktop`；
> - `xy-reader-core`（剩余用例）+ `xy-reader-feature` + `xy-reader-host` → `xy-reader-app`；
> - `xy-reader-data` → `xy-reader-store`；`xy-reader-platform` 保留，但具体实现由壳层组合根注入；
> - 环境变量 `XINGYUE_SLICE_SEED_SOURCES_DEMO` → `XINGYUE_DESKTOP_SEED_SOURCES_DEMO`；
> - 旧测试命令中的 `xy-reader-core/feature/host` 对应 `cargo test -p xy-reader-app`，`xy-reader-data` 对应 `cargo test -p xy-reader-store`，`reader-slice` 工作目录对应 `apps/reader-desktop`；schema 仍为 v11。


> 性质：垂直切片实现记录（对应主路径 A）
> 依据：`XY-DESIGN-004 v1.1`、`XY-ARCH-005 v1.1`、`XY-SPEC-007 v2.0`、`XY-ENG-001 v1.0`、`XY-IMPL-002 v1.0`
> 切片：A「书源就绪」（P0）
> 日期：2026-12-24
> 基线：延续 VS-01/VS-02 新基线，不改旧 `apps/android`

---

## 0. 本轮结论

VS-03 在新分层上完成 A 主路径「书源就绪」的端到端闭环：

```text
书架 → 书源管理 → 粘贴 Legado JSON → 解析校验/去重
→ 书源列表 → 基础编辑（名称/URL/备注/启停/探索/分组）→ SQLite 持久化
```

覆盖：Legado 书源 JSON 导入、按 `source_url` 幂等 upsert、非法条目拦截、批量部分成功与问题摘要、书源列表/启停/探索开关/基础编辑/分组、重启保留。

---

## 1. 分层落地

| 层 | 位置 | 本轮内容 |
|---|---|---|
| Core | `crates/xy-reader-core` | 新增 `source` 模块：`BookSource`、`BookSourceDraft`、`BookSourceListItem`、`BookSourceEdit`、`BookSourceType`、导入摘要/问题模型；新增 `BookSourceRepository`、`BookSourceImportPort` 端口；新增 `ListBookSources`、`ImportBookSources`、`UpdateBookSource` 用例 |
| Data | `crates/xy-reader-data` | 新增 `BookSourceRepositoryImpl`；新增 `LegadoBookSourceImport` Adapter，负责 Legado JSON 字段映射与合法性校验；`ReaderStore` 增加书源读写方法 |
| Platform | `crates/xy-reader-platform` | SQLite 追加迁移 `0003_create_source_management`；实现书源列表/按 URL upsert/基础编辑/分组读取与替换；导入更新保留用户状态 |
| Feature | `crates/xy-reader-feature` | 新增 `BookSourceFeature` 状态机与 `BookSourceUiState`，统一导入、列表刷新、编辑保存与错误/摘要展示 |
| App Host | `crates/xy-reader-host` | 装配书源仓库与 Legado 导入 Adapter；暴露 `sources()` / `sources_mut()` |
| UI | `apps/reader-slice` | 书架新增「书源管理」入口；书源页支持粘贴 JSON 导入、导入摘要、书源列表、编辑面板（名称/URL/备注/分组/启停/探索）与保存 |

依赖方向不变：`Host → Feature/Platform/Data → Core`；Legado 字段只出现在 `Data/source_import.rs`，不进入 Core/UI。

---

## 2. 数据与迁移

新增迁移：`0003_create_source_management`，迁移后 `schema_migrations` 最新版本为 `3`；v1/v2 旧库自动升级，重复打开幂等。

新增/变更：

- `book_source_groups`：`id TEXT PK`、`name TEXT UNIQUE`、`sort_order`、`is_enabled`、`created_at`、`updated_at`；
- `book_source_group_members`：复合 PK `(source_id, group_id)`，FK 均 `ON DELETE CASCADE`；
- `book_sources` 追加：`rule_review_json`、`login_url`、`login_ui`、`login_check_js`、`cover_decode_js`；
- 原有 `uq_book_sources_source_url` 继续作为导入幂等唯一键；
- 索引 `idx_book_source_group_members_group`。

---

## 3. 关键行为

### 3.1 Legado JSON 解析与校验

Adapter 支持：

- 顶层数组、单个对象、`{ "bookSources": [...] }`；
- 必填校验：`bookSourceUrl` 非空、`bookSourceName` 非空、至少一个非空规则字段（`ruleSearch` / `ruleExplore` / `ruleBookInfo` / `ruleToc` / `ruleContent` / `ruleReview`）；
- 字段映射：`bookSourceGroup`、`enabled`、`enabledExplore`、`bookSourceType`、`customOrder`、`weight`、`respondTime`、`lastUpdateTime`、`bookUrlPattern`、`exploreUrl`、`searchUrl`、规则 JSON、`header`、`extra`、`jsLib`、`enabledCookieJar`、`concurrentRate`、`bookSourceComment`、`variableComment`；
- 同一批内重复 URL 以第一次出现为准；跨批次重复走 upsert。

批量策略：

- 解析先于写库；非法条目不产生半条书源；
- 合法条目逐条写入，单条原子；
- 返回摘要：新增数、更新数、失败数与问题明细；全部失败且无写入时返回错误，不写脏数据。

### 3.2 幂等导入与用户状态保留

按 `source_url` upsert：

- 新书源：写入规则与基础字段，并写入导入时携带的分组；
- 已有书源：更新名称、规则、URL 模式、备注等规则荷载，**保留本地** `is_enabled`、`is_explore_enabled`、`manual_order` 与分组关系；`manual_order` 当前不随导入改写。

### 3.3 基础编辑与分组

可编辑字段：名称、URL、备注、启用/停用、探索启用/停用、分组。

- 名称/URL 不能为空；
- 分组输入支持英文/中文逗号分隔，自动 trim、去重；保存时替换成员关系并创建缺失分组；
- 编辑只更新基础字段，不改写规则 JSON 主体。

### 3.4 UI 流程

- 书架 →「书源管理」；
- 粘贴 Legado JSON →「导入书源」→ 展示摘要/错误与列表；
- 点击书源卡片 → 展开编辑面板 → 修改字段/切换启停与探索 →「保存书源」；
- 列表状态展示：类型、URL、启停、探索开关、分组；
- 返回书架不影响阅读与设置状态。

---

## 4. 验证证据

### 4.1 自动化测试

命令：

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host
```

结果：**28 passed, 0 failed**（Core 10、Platform 6、Host 12；Data/Feature 由集成测试覆盖）。

新增覆盖：

- 合法 Legado JSON 批量导入（含分组、启停、探索开关、类型映射）；
- 导入后列表可见；
- 基础编辑（改名、备注、停用/启用、探索开关、分组替换）并保留规则 JSON；
- 同 URL 再次导入幂等更新，且保留用户启停/探索/分组；
- 非法 JSON、无规则书源失败且不写脏数据；
- 批量混合导入：合法条目写入、非法条目返回失败明细，不产生半条记录；
- 迁移版本到 v3。

### 4.2 UI 构建与冒烟

- `apps/reader-slice`：`cargo check`、`cargo build` 通过；
- `cargo check --workspace` 通过（仅旧 `s3-render` 有既有 unused import 警告）；
- Xvfb 实际点击验证：
  - 书架进入「书源管理」；
  - 粘贴 JSON 点击导入，界面显示「导入完成：新增 1，更新 0，失败 0」；
  - 数据库 `book_sources` 写入 `TestSource`，`book_source_groups` 写入 `G1`/`G2`，成员关系 2 条；
  - 点击书源卡片打开编辑面板，点击停用后保存，数据库 `is_enabled` 变为 `0`。

---

## 5. 边界与后续

本次属于 A P0 范围，不包含：

- WebDAV 订阅、远程同步；
- 规则调试、书源测试、规则解析执行（只保存规则 JSON，不执行抓取）；
- 源登录/扫码/源变量/高级批量规则；
- 独立书源分组管理页、拖拽排序、导出来源；
- 书源与搜索/发现/正文抓取的联动，属于后续 B/C 切片。

下一步按切片顺序进入 **VS-04 B「找书加书架」**。