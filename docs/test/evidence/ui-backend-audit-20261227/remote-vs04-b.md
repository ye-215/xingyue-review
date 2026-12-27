# VS-04 找书加书架 · 主机 B 复核报告（阶段 2）

- 日期：2026-12-27
- 被复核基线：`origin/task/vs04-audit-a` @ `7dc118d8f2f940a9db5adac3082c14c8b5656ae7`（父 `main 797b3e8282e19428d1a62c3c3ec9ee5eb5632397`）
- 复核分支：`task/vs04-audit-b`（独立干净工作树 `/workspace/xy-vs04-b`，基于上述提交新建）
- 范围与约束：只读复核，未改业务代码/UI/schema/依赖/迁移，未修复任何缺口；仅新增 `docs/test/evidence/ui-backend-audit-20261227/remote-vs04-*`（含 37 张截图、日志、DB 快照与本地 `.test` 夹具）；未推送 main、未 force push、未改写已有提交；不触碰已暂停的 GAP-004/OBS-003/OBS-004②。
- 结论摘要：主链路（搜索/发现→详情→加入书架→更新目录→开始阅读→书架搜索与分组筛选→重启保持）真实 UI 可用，自动化通过（root 全量 410 passed / 1 failed 既有权限项，`nobody` 同二进制 7/7 复验有效 411/0；桌面壳 28 passed / 2 ignored）；**GAP-008、GAP-009、GAP-010、GAP-011、GAP-012 均经真实 UI 确认**，未发现 GAP-008～012 之外的 D 级新缺口；补充若干观察事实。VS-04 初检结果按原判定维持，待用户确认修复批次。

## 1. 环境与范围核对

| 项 | 实测 |
|---|---|
| 主机 | 5 vCPU / 8.2 GiB / Swap 0 / 根分区 55G 可用（`remote-vs04-b-environment.txt`） |
| 工具 | Xvfb、openbox、xdotool、xclip、ImageMagick `import`、xwininfo 可用；无 `sqlite3` CLI（改用 Python `sqlite3` 只读 URI）；无 Android NDK/`aarch64-linux-android` 目标；无 `cargo-ndk` |
| Rust | rustc 1.99.1 / cargo 1.99.1，全离线 `--offline -j 1` 串行构建 |
| 仓库 | 基线 `main 797b3e8`；`task/vs04-audit-a 7dc118d`；`task/vs04-audit-b` 基于 `7dc118d` |
| schema | 仍 v11：`0001`～`0011` 共 11 个迁移，`LATEST_SCHEMA_VERSION = 11`，无 `0012+`；未改迁移/依赖/UI/代码 |
| 真实 UI | Xvfb `:99` 1360x900x24 + openbox；独立临时数据目录 `/tmp/vs04-ui-data`（`XINGYUE_DESKTOP_DATA_DIR`），不触碰用户数据；默认窗口 1280×800，窄屏复核 720×520；断网前提下仅使用本地夹具与 `.test` 假域名书源 |
| 文档依据 | 已阅读 `XY-PLAN-017`、`06_vs04_audit.md`（含 §6 清单）、`03_gap_register.md`、`01_slice_audit_matrix.md`、`02_ui_delta_matrix.md`、`XY-ARCH-005 v1.2 §7.B`、`XY-ARCH-007/008/009`、`XY-DESIGN-004/005/006`、`XY-SPEC-003 v1.5 §2.13`、整合原型 `ui-prototype-paper-ink-integrated-v1.html` |

## 2. 自动化检查（实际输出与退出码）

完整日志为 `remote-vs04-b-*.txt`；未套用旧数字。

| 命令 | 实际结果 | 日志 |
|---|---|---|
| `cargo test --manifest-path apps/reader-desktop/Cargo.toml --offline -j 1` | **28 passed / 0 failed / 2 ignored**，EXIT=0（比原 27 增加 1，新增 `bindings::source_selection::tests::finds_stable_id_after_reorder_or_removal` 通过；2 ignored 为既有 live 字体下载/性能基准） | `remote-vs04-b-desktop-test.txt` |
| `cargo test --workspace --no-fail-fast --offline -j 1` | **410 passed / 1 failed / 0 ignored**（90 个 test result 分组），EXIT=101；唯一失败为既有 root 权限项 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`（root 忽略 chmod 0o555 失败，`e_basic_maintenance.rs:356`） | `remote-vs04-b-workspace-test.txt` |
| 同一失败二进制 `e_basic_maintenance-05f8f0588f6fcacd --test-threads=1` 以 `nobody` 复跑 | **7 passed / 0 failed**，EXIT=0 | `remote-vs04-b-workspace-nonroot.txt` |
| 根全量有效计数 | 替换既有权限项后 **411 passed / 0 failed**（不宣称 root 全绿） | 同上 |
| `cargo test -p xy-reader-app --test b_find_and_add_book --offline -j 1` | **1 passed / 0 failed / 0 ignored**，EXIT=0（`b_path_search_detail_add_and_update_catalog_preserve_progress`） | `remote-vs04-b-b_find_and_add_book.txt` |
| `cargo test -p xy-reader-app --test u_p3_real_source_host --offline -j 1` | **2 passed / 0 failed / 0 ignored**，EXIT=0（部分/全部失败不回退夹具、真实源端到端与切源保旧） | `remote-vs04-b-u_p3_real_source_host.txt` |
| `cargo fmt --all -- --check`（根） | EXIT=0 | `remote-vs04-b-fmt-gates.txt` |
| `cargo fmt --manifest-path apps/reader-desktop/Cargo.toml --check` | EXIT=0 | 同上 |
| `python3 tools/ui_gate.py` | `ui_gate: app.slint=741 行；errors=0 warnings=0`，EXIT=0 | 同上 |
| `python3 tools/engine_gate.py` | `[engine_gate] v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']`，errors=0 warnings=0，EXIT=0 | 同上 |
| `cargo build --manifest-path apps/reader-desktop/Cargo.toml --offline -j 1` | EXIT=0（仅既有未使用组件 `ReaderPage.slint:49 ReaderAction` 等告警） | `remote-vs04-b-desktop-build.txt` |

### 环境受限项（实际尝试记录，不冒充通过）

| 项 | 实际结果 | 日志 |
|---|---|---|
| Android `aarch64-linux-android` check | 无 NDK/目标，离线尝试 `cargo check --manifest-path apps/reader-desktop/Cargo.toml --target aarch64-linux-android --offline -j 1` → `failed to download android-activity v0.6.2`，EXIT=101；未执行 | `remote-vs04-b-limited.txt` |
| fixture 200 源检查 | `python3 tools/engine_fixture.py --check` → 缺少 `corpus/private/unique.json`，EXIT=2；未执行 | 同上 |
| 托管 CI | 本地 Gitee 仓库，无托管 CI 实跑记录，不作为 CI 已通过 | 同上 |
| 真实外网书源 | 按要求未使用真实外网书源/凭据；真实源路径使用 `.test` 假域名书源验证失败/空词/启停路径 | — |

## 3. 真实 UI 复核（Xvfb + openbox，37 张截图）

所有操作均在 `/tmp/vs04-ui-data` 新库进行，截图在 `remote-vs04-b-screenshots/remote-vs04-b-*.png`，DB 快照见 `remote-vs04-b-db-*.txt`。使用夹具：先以本地发现夹具导入 `远程-vs04-b-fixture-explore.json`（`星阅示例源` exploreUrl `fixture://vs04-explore`、`VS04坏发现源` exploreUrl `https://vs04-bad.test/explore`，源 URL 均为 `fixture://` 不触发真实搜索），稍后导入并启用 `VS04在线测试源`（`https://vs04-online.test`，仅假域名）验证真实源空词/失败路径，测后已禁用。

### A. 主链路（通过）

| 步骤 | 操作与结果 | 截图/证据 |
|---|---|---|
| 初始与入口 | 全新数据目录启动：书架仅预置 `星阅示例书`（3 章）；顶部搜索图标展开的是书架本地搜索框（截图 02），发现入口在左侧栏；发现页初始无发现源时显示「还没有可用的发现源 / 到书源管理中启用带发现规则的书籍源。」并提供「管理书源」 | `01`, `03`, `30` |
| 发现搜索→搜索页 | 在发现页搜索框输入 `苍穹` 回车（从发现进入搜索）：进入搜索页，结果 2 条（两个 `苍穹剑录`：星阅示例源、星阅备用源），查询保留；搜索页顶部/列表/说明与整合口径一致 | `05`, `31` |
| 结果→详情（宽屏右栏） | 点击结果，右侧详情加载成功：书名「苍穹剑录」、副标题「青衫客 · 星阅示例源 · text」、简介、目录「共 4 章 · 首章：第一章 山雨欲来」；**底部消息条残留「正在加载详情…」（GAP-009，见 C 节）** | `07` |
| 加入书架（合法分组「玄幻」） | 输入分组 `玄幻` 点击「加入书架」，提示「书籍已在书架，已刷新目录 · 已写入 4 章」（因前一步非法分组已半写入书籍，见 B 节）、按钮变为「已加入书架」、更新目录/开始阅读可用；DB：`books` 新增 `苍穹剑录`（4 章）、`chapters` 4 条、`book_groups` 新增 `玄幻`、`book_group_members` 关联 | `12`, `db-after-valid-group` |
| 更新目录 | 点击「更新目录」后台完成，消息条「目录已更新，共 4 章」，无英文前缀 | `13` |
| 开始阅读 | 点击「开始阅读」成功进入阅读页并显示《苍穹剑录》第 1 章正文（第一章 山雨欲来）；退出后书架可见；阅读进度写入 `read_progress`（chapter_index=0, chapter_offset=561） | `14`, `db-final` |
| 书架搜索与分组筛选 | 书架分组 chips「全部2 / 默认1 / 玄幻1」；点「玄幻」仅显示《苍穹剑录》；在玄幻组内搜索 `烟海` 显示空态（无错误横幅），搜索 `剑` 命中《苍穹剑录》；搜索清空恢复 | `15`, `16`, `17`, `18` |
| 重启保持 | 完全退出应用后以同一数据目录重启：书架仍显示《星阅示例书》与《苍穹剑录》，chips 仍为「全部2 / 默认1 / 玄幻1」；DB `books` 2、`chapters` 7、`book_groups` `玄幻`、成员关系与 `read_progress` 保留；schema v11 | `36`, `db-before-restart`, `db-final`, `app-restart-log` |

### B. GAP-008（分组名校验后置导致失败半写入）——**确认**

| 子步骤 | 操作 | 实际结果 | 截图/DB |
|---|---|---|---|
| 输入保留名「全部」 | 详情页分组输入 `全部` 点击「加入书架」 | 提示条：**`操作失败：invalid input: 「全部」「默认」为内置分组名，不能使用`**（同时暴露 GAP-011 英文前缀）；页面「加入书架」仍可点、「开始阅读/更新目录」禁用（未 Added）。但 DB `books` 已新增 `苍穹剑录`（4 章）、`chapters` 4 条、`book_groups` 为空、`book_group_members` 为空；切回书架已出现《苍穹剑录》卡片。 | `08`, `09`, `10`, `db-after-invalid-group` |
| 输入 13 字分组名 | 分组输入 `一二三四五六七八九十甲乙丙`（13 字）点击加入 | 提示条：**`操作失败：invalid input: 分组名称不能超过 12 个字`**；不创建分组（DB `book_groups` 仍空）；因上一步已半写入，书籍已存在 | `11` |
| 再输入合法分组「玄幻」 | 输入 `玄幻` 点击加入 | 成功，但因前一步半写入导致用例返回已有书刷新目录，提示「书籍已在书架，已刷新目录 · 已写入 4 章」；新建分组 `玄幻` 并关联；书架/分组筛选正常；重启保持 | `12`, `13`, `16`, `db-after-valid-group`, `db-final` |

补充事实：非法分组失败后即使 UI 按钮被禁用阻止继续操作，权威表 `books`/`chapters` 已被写入且书架展示该书，页面状态与真实书架不一致；错误文案同时带 `invalid input:` 前缀（GAP-011）。

### C. GAP-009（详情加载成功后残留「正在加载详情…」）——**确认**

- 宽屏右栏详情内容已显示书名/简介/目录（4 章）后，底部消息条仍显示 **`正在加载详情…`**（录入 `07`）；后续点击更新目录等动作才被覆盖。
- 窄屏（720×520）单列详情路由（返回标签「← 搜索」）下拉/滚动后同样显示该残留消息条（`33`）。
- 静态代码确认：`load_detail_key` 设置 `正在加载详情…`（`bindings/book_detail.rs:36`），`apply_detail_state` Ready 分支未清空 `detail_message`（仅写 title/subtitle/intro/chapters），全仓 `set_detail_message` 成功分支无清空（`:6/:36/:128/:135/:150/:153/:283/:296/:335/:345`）。

### D. GAP-010（空关键词未校验）——**确认（附补充事实）**

| 场景 | 操作 | 实际结果 | 截图 |
|---|---|---|---|
| 发现页搜索框空回车 | 发现页搜索框清空后按回车 | **无任何反应/提示/路由变化**，仍停留发现页 | `04` |
| 搜索页空关键词（夹具路径） | 搜索页清空输入框后回车 | 未提示输入校验；夹具搜索返回 **全部 3 条示例书**（两个《苍穹剑录》+《烟海行舟》），消息条「找到 3 条结果」 | `06` |
| 搜索页空关键词（真实源路径） | 启用 `VS04在线测试源`（`.test`）后搜索页清空回车 | 返回错误条「全部源失败：VS04在线测试源：书源规则未匹配」（对应 `SourceFailure::user_message` 对 `Rule` 类错误的固定文案，具体原因「搜索词为空」被遮蔽），不是输入校验提示；同源非空关键词 `测试` 返回「全部源失败：VS04在线测试源：网络连接失败」（`25`），可证明真实源路径与规则编译已生效 | `26`, `25` |

补充事实：初检记录称真实源路径报「搜索词为空」；真实 UI 上该底层原因经 `SourceFailure::user_message()` 映射为「书源规则未匹配」，用户看不到「搜索词为空」，但其性质仍是搜索失败错误而非输入校验提示，GAP-010 结论不变。修复建议仍为 Binder/Feature 统一 trim 校验并提示「请输入搜索关键词」，不发起搜索。

### E. GAP-011（错误文案直出英文前缀/内部细节）——**确认**

| 场景 | 实际可见文案 | 截图 | 备注 |
|---|---|---|---|
| 分组保留名/超长错误 | `操作失败：invalid input: 「全部」「默认」为内置分组名，不能使用`；`操作失败：invalid input: 分组名称不能超过 12 个字` | `09`, `11` | 确认暴露 `invalid input:` 前缀 |
| 发现页坏源错误 | 右栏：`加载分类失败：chapter content unavailable: 发现源适配器尚未接入`；左栏错误横幅同样截断显示 `chapter content unavailable: ...` | `21` | 确认暴露 `chapter content unavailable:`；窄屏折叠卡片显示通用「加载分类失败，请重试」 | `30` |
| 真实源搜索失败（SourceFailed 路径） | `全部源失败：VS04在线测试源：网络连接失败` | `25` | `SourceFailed` 经 `SourceFailure::user_message()` 输出中文，无英文前缀/底层响应内容；空词为「书源规则未匹配」（`26`） |
| 禁用源详情 / 坏源详情 / 空目录更新 | 未能在离线真实 UI 自然触发（无可用真实规则源结果；禁用源旧详情与空目录更新需特定状态/可连通源） | — | 静态核对：`BookDetailFeature::apply_load_result`/`add_to_shelf_in_group`/`apply_update_catalog_result` 与 Binder「加载详情失败：」「操作失败：」均直接拼 `error.user_message()`，`ReadingError::user_message()` 对 `BookNotFound`/`InvalidInput`/`Storage` 等返回英文 Display 前缀（如 `book not found:`、`invalid input: 目录为空，已保留现有目录`、`storage error:`）；与 host-a `vs04_probe.txt` 记录一致，风险确认，待修复批次统一安全中文映射 |

**结论**：GAP-011 在普通可复现路径（非法分组/坏发现源）真实 UI 确认；错误条均技术前缀直出，与 GAP-006 已确立的安全中文口径不一致；`SourceFailed` 搜索失败路径文案已本地化，可作为修复参考。

### F. GAP-012（发现页切源后旧错误未清除）——**确认**

- 选择坏发现源 `VS04坏发现源`：右栏加载分类失败显示 `加载分类失败：chapter content unavailable: 发现源适配器尚未接入`，左栏顶部出现错误横幅（21）。
- 切到正常夹具源 `星阅示例源`：右栏分类已 Ready 并列出「热门推荐 / 最新上架 / 完结精选」，**左栏顶部错误横幅仍残留 `chapter content unavailable: 发现源适配器尚未接入`**（22）。
- 进一步点选「热门推荐」分类加载 3 本书单成功后，旧错误横幅才清除（23）——说明仅在分类书单加载成功后被动清除，切源/分类 Ready 阶段仍残留。
- 静态依据：`ExploreFeature::select_source`（`features/explore/feature.rs:104-123`）不清 `state.error`，`load_categories_for` 成功分支（`:347` 附近）只清 `state.error` 的分支属其它路径；`bindings/explore.rs:106` 将共享 `snapshot.error` 直接投影为 `entries_error`。
- 窄屏 720×520 发现页（30、35）：坏源卡片内显示「加载分类失败，请重试」，切到好源后好源分类 Ready 显示、未见顶部错误横幅残留（与宽屏 `entries-error` 表现不同），已记录供修复时统一按源归属错误。

### G. 窄屏（720×520）搜索/详情/返回与异步状态

| 步骤 | 实际结果 | 截图 |
|---|---|---|
| 发现→搜索→结果 | 720×520（Medium，左图标侧栏）发现页单列；搜索 `苍穹` 进入搜索页，单列显示 2 条结果，搜索框保留「苍穹」 | `30`, `31` |
| 点击结果→详情路由 | 进入 `Route::BookDetail` 单列详情，返回按钮标签「← 搜索」，右上更新目录禁用（未加入），分组输入与加入书架正常；下拉可见 GAP-009 残留消息「正在加载详情…」 | `32`, `33` |
| 返回搜索 | 点击「← 搜索」回到搜索页，搜索框仍为「苍穹」、结果仍 2 条（列表与查询保留，无过期结果/状态错乱） | `34` |
| 返回发现 | 搜索页返回箭头回到发现页，发现搜索框仍保留「苍穹」；坏源卡片仍显示失败提示，好源分类正常；无崩溃/白屏 | `35` |
| 异步状态 | 搜索/详情/目录均走后台任务 + 代次（`generations.search/detail_load/detail_catalog`），本轮窄屏切换/返回未见过期结果写入当前页；**OBS-007 静态仍成立**：`bindings/book_detail.rs:180-203` 窄屏 `close_detail` 未递增 `detail_load`/`detail_catalog` 代次、未清 `detail_key`（本轮未自然触发旧任务回写可见错乱，维持低风险观察项） | 静态核对 |
| OBS-006 | `bindings/mod.rs:75` 仍投影 `ExploreUi.search-back-label`，`SearchPage.slint` 未消费（窄屏搜索返回使用固定图标按钮，无断链），维持卫生项 | 静态核对 |

## 4. 新发现问题与观察（不改代码）

- 未发现 GAP-008～012 之外的新 D 级后端缺口；主链路与持久化行为符合 `XY-IMPL-004` 成功路径。
- 新观察 1（P2/文案，归入 GAP-010/011 修复范围）：真实源搜索错误/空词时，搜索页仍展示空结果占位标题「换个关键词再试试」+ 说明「搜索需要已启用的在线书源；当前示例书源仅用于本地阅读验证。」，与实际「全部源失败」错误横幅并列，提示略误导；可随搜索错误态一起优化。
- 新观察 2（事实更正）：`SourceFailure::user_message()` 将 `Rule` 类失败统一显示「书源规则未匹配」，真实 UI 无法呈现「搜索词为空」底层原因；修复 GAP-010 时应由输入校验层给「请输入搜索关键词」而非依赖底层 Rule 文案。
- GAP-012 范围补充：切源后错误残留在分类 Ready 阶段确认；点选分类加载书单成功后错误横幅会清除，窄屏为源卡片内文案；建议按源归属错误或在 `select_source`/分类成功时清错，并统一宽窄屏表现。
- OBS-005/OBS-003/OBS-004② 按用户三项暂停决定未纳入本轮核对与改动。
- 观察：书架预置示例书「星阅示例书」为初始种子数据，正常出现在 DB/书架，不属缺陷。

## 5. 真实 UI 证据索引

- 截图（37 张，`remote-vs04-b-screenshots/`）：`01` 初始书架、`02` 书架搜索、`03` 发现空态、`04` 发现空回车、`05` 搜索宽屏结果、`06` 搜索空词夹具 3 条、`07` 详情宽屏（GAP-009）、`08` 输入全部、`09` 全部失败半写入、`10` 书架已出现（GAP-008）、`11` 13 字分组错误、`12` 合法玄幻加入、`13` 更新目录、`14` 阅读页、`15` 返回书架、`16` 玄幻筛选、`17` 分组内搜索空态、`18` 分组内搜索命中、`19` 导入发现源、`20` 发现源列表、`21` 坏源错误（GAP-011）、`22` 切好源旧错残留（GAP-012）、`23` 加载书单后旧错清除、`24` 导入在线测试源、`25` 真实源搜索失败、`26` 真实源空词错误（GAP-010）、`27` 再导入更新规则、`28` 禁用在线源、`29` 窄屏书源页、`30` 窄屏发现、`31` 窄屏搜索结果、`32` 窄屏详情路由、`33` 窄屏详情消息（GAP-009）、`34` 窄屏返回保留查询、`35` 窄屏返回发现、`36` 重启后书架保持、`37` 最终停用在线源。
- 日志/证据：`remote-vs04-b-environment.txt`、`remote-vs04-b-fmt-gates.txt`、`remote-vs04-b-desktop-test.txt`、`remote-vs04-b-workspace-test.txt`、`remote-vs04-b-workspace-nonroot.txt`、`remote-vs04-b-b_find_and_add_book.txt`、`remote-vs04-b-u_p3_real_source_host.txt`、`remote-vs04-b-desktop-build.txt`、`remote-vs04-b-limited.txt`、`remote-vs04-b-db-before-mainflow.txt`、`remote-vs04-b-db-after-invalid-group.txt`、`remote-vs04-b-db-after-valid-group.txt`、`remote-vs04-b-db-before-restart.txt`、`remote-vs04-b-db-final.txt`、`remote-vs04-b-app-log.txt`、`remote-vs04-b-app-restart-log.txt`、夹具 `remote-vs04-b-fixture-explore.json` / `remote-vs04-b-fixture-online.json`。

## 6. 回传与合并建议

- 仅新增审计报告/日志/DB 快照/夹具/37 张截图，提交并仅推送分支 `task/vs04-audit-b`；未改业务代码/UI/schema/依赖。
- 建议：VS-04 初检的 GAP-008（P1）与 GAP-009～012（P2）经本轮真实 UI 全部确认（详见上表补充事实）；**不建议在修复前将 VS-04 判 A**；可维持初检判定并由用户确认修复范围与优先级（GAP-008 半写入优先，GAP-011 文案前缀与 GAP-009/010/012 一并整改）。
- 受限项：Android 交叉 check、fixture 200 源、托管 CI、真实外网源均未执行（已如实登记）；禁用源详情/空目录更新错误未能离线 UI 自然触发，以静态代码 + host-a probe 记录。
