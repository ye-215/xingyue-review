# VS-04 找书加书架缺口 GAP-008～011 修复 · 主机 B 复核报告

- 日期：2026-12-27
- 被复核提交：`origin/task/vs04-gap-fix-a` @ `b269e103b7806ac3320662b9a52f50065b079e64`（`fix(vs04): 修复找书加书架GAP-008至011并记录主机A验证`，父提交 `aaf36809e1144192bc7e6cab62d079b1b8516de9`，`main` 基线 `aaf3680`）
- 复核分支：`task/vs04-gap-fix-b`（独立干净工作树 `/workspace/xy-vs04-gapfix-b`，基于 `b269e10` 新建，仅新增 `docs/test/evidence/vs04-gap-fix-20261227/remote-b*`）
- 范围与约束：只读复核，未改业务代码/UI/schema/依赖/迁移；未修复任何缺口；未触碰 GAP-012（移交 VS-16）、OBS-005/006/007 与暂停项 OBS-003/OBS-004②/GAP-004；未推送 main、未 force push/改写历史。
- 结论摘要：按 `XY-PLAN-019 §5.4` 复核，**GAP-008、GAP-009、GAP-010、GAP-011 与 OBS-008 的行为修复均确认真实生效**（非法分组零写入、详情成功不残留加载文案、空词统一提示且不发起搜索、错误态与空结果占位分离、错误文案统一中文）；自动化全绿（桌面壳 34 passed / 2 ignored；根 workspace 412 passed / 1 failed 既有 root 权限项，`nobody` 同二进制 7/7，有效 413/0；fmt 与两门禁 0/0）。**新发现 1 项 UI 布局回归（N1，P2）**：搜索错误态隐藏空结果占位后，消息条与「重试」被推到页面底部（宽 1280×800 与窄 720×520 均复现）；另有 N2（宽屏发现页空源态提示致布局下坠，P3）、N3（纯空格输入未归一化输入框，P3）。建议：功能修复通过；N1 建议本批顺手修复或明确登记后再判 A。

## 1. 环境与范围核对

| 项 | 实测 |
|---|---|
| 主机 | 5 vCPU / 8.2 GiB（8363 MiB）/ Swap 0 / 可用约 6.9 GiB（`remote-b-environment.txt`） |
| 工具 | Xvfb、openbox、xdotool、xclip、ImageMagick `import`、xwininfo 可用；无 `sqlite3` CLI，改用 Python `sqlite3` 只读 URI；无 Android NDK/`aarch64-linux-android` 目标 |
| Rust | rustc 1.99.1 / cargo 1.99.1；全部 `--offline -j 1` 串行；复用 `/workspace/xy-vs04-b/target` 构建缓存（`CARGO_TARGET_DIR` 显式指定） |
| 仓库 | 复核基线 `task/vs04-gap-fix-a b269e10`；`main aaf3680`；被复核工作树干净 |
| 真实 UI | Xvfb `:99` 1360x900x24 + openbox；窗口 `0x400003` 1280×800（绝对偏移 40,58），后缩至 720×520 复核窄屏；独立临时数据目录 `/tmp/vs04-gapfix-b-data`（`XINGYUE_DESKTOP_DATA_DIR`）；仅本地夹具与 `.test` 假域名书源，无外网依赖 |
| 文档依据 | 已阅读 `XY-PLAN-019`（含 §5.4）、`host-a-validation.md`、`03_gap_register.md` 中 VS-04 条目、`06_vs04_audit.md` 与上轮 `remote-vs04-b.md` |

## 2. 自动化检查（实际输出与退出码）

| 命令 | 实际结果 | 日志 |
|---|---|---|
| `cargo test --manifest-path apps/reader-desktop/Cargo.toml --offline -j 1` | **34 passed / 0 failed / 2 ignored**，EXIT=0（较上轮 28 增加 6：`detail_message` 3、`bindings::search` 2、`explore_projection` 1；2 ignored 为既有 live 字体/性能基准） | `remote-b-desktop-test.txt` |
| `cargo build --manifest-path apps/reader-desktop/Cargo.toml --offline -j 1` | EXIT=0（仅既有 Slint 未使用组件告警） | `remote-b-desktop-build.txt` |
| `cargo test --workspace --no-fail-fast --offline -j 1` | **412 passed / 1 failed / 0 ignored**（91 个 test result 分组），EXIT=101；唯一失败为既有 root 权限项 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails`（`e_basic_maintenance.rs:356`，root 忽略 `chmod 0o555`） | `remote-b-workspace-test.txt` |
| 同一失败二进制 `e_basic_maintenance-05f8f0588f6fcacd --test-threads=1` 以 `nobody` 复跑 | **7 passed / 0 failed**，EXIT=0 | `remote-b-workspace-nonroot.txt` |
| 根全量有效计数 | 以 `nobody` 7/7 替换既有 root 权限项后 **413 passed / 0 failed**（不宣称 root 全绿） | 同上 |
| `cargo test -p xy-reader-app --test vs04_gap_fixes --offline -j 1` | **3 passed / 0 failed / 0 ignored**，EXIT=0（GAP-008 非法保留名/超长零写入+合法 trim、GAP-009/011 `BookNotFound` 中文与前置提示、OBS-008 `open_search` trim/空词） | `remote-b-vs04_gap_fixes.txt` |
| `cargo test -p xy-reader-app --test b_find_and_add_book --test u_p3_real_source_host --test o_explore --offline -j 1` | `b_find_and_add_book` **1/0**；`o_explore` **6/0**；`u_p3_real_source_host` **2/0**；EXIT=0 | `remote-b-regression.txt` |
| `cargo test -p xy-reader-app --lib --offline -j 1` | **30 passed / 0 failed / 0 ignored**，EXIT=0（含 `shared::error_text` 4 项与 `features::search` 新增安全文案断言） | `remote-b-app-tests.txt` |
| `cargo test -p xy-doctor --offline -j 1` | **7 passed / 0 failed / 0 ignored**，EXIT=0（doc-tests 0） | 同上 |
| `cargo fmt --all -- --check`（根） | EXIT=0 | `remote-b-fmt-gates.txt` |
| `cargo fmt --manifest-path apps/reader-desktop/Cargo.toml -- --check` | EXIT=0 | 同上 |
| `python3 tools/ui_gate.py` | `ui_gate: app.slint=742 行；errors=0 warnings=0`，EXIT=0 | 同上 |
| `python3 tools/engine_gate.py` | `[engine_gate] v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor']`，errors=0 warnings=0，EXIT=0 | 同上 |

### 2.1 行数、范围与结构核对（与 `XY-PLAN-019` §2/§4 对照）

| 项 | 实测 | 结论 |
|---|---|---|
| `apps/reader-desktop/src/bindings/explore.rs` | 779 行（棘轮 795） | 通过（净减 16） |
| `crates/xy-reader-app/src/features/explore/feature.rs` | 478 行（棘轮 478） | 通过（未增长） |
| `apps/reader-desktop/ui/app.slint` | 742 行（≤760） | 通过（`ui_gate` 0/0） |
| 新文件行数 | `detail_message.rs` 104、`explore_projection.rs` 57、`error_text.rs` 161、`features/explore/error_text.rs` 6、`tests/vs04_gap_fixes.rs` 98 | 均 ≤400 |
| 其他相关文件 | `book_detail.rs` 344、`search.rs` 294、`add_book_to_shelf.rs` 127、`features/search/mod.rs` 223、`features/book_detail/mod.rs` 180、`SearchPage.slint` 152、`DiscoverPage.slint` 260、`DiscoverPanels.slint` 654 | 通过 |
| schema/迁移 | `0001`～`0011` 共 11 个迁移，`LATEST_SCHEMA_VERSION = 11`，无 `0012+` | 通过 |
| 未改文件 | `git diff aaf3680..b269e10` 对 `crates/xy-reader-store`、`Cargo.toml`/`Cargo.lock`、`BookDetailPage.slint`、`features/explore/state.rs` 无改动；`explore/feature.rs` 差异不涉及 `select_source`/`load_categories_for` | 通过（GAP-012 未被顺手修改） |

### 2.2 环境受限项（不冒充通过）

| 项 | 实际结果 | 日志 |
|---|---|---|
| Android `aarch64-linux-android` check | 仅装 `x86_64-unknown-linux-gnu`，`ANDROID_NDK_HOME` 未设置；`cargo check --target aarch64-linux-android --offline` → `failed to download android-activity v0.6.2`，**EXIT=101** | `remote-b-limited.txt` |
| fixture 200 源检查 | `python3 tools/engine_fixture.py --check` → 缺少 `corpus/private/unique.json`，**EXIT=2** | 同上 |
| 托管 CI | 本地 Gitee 仓库，无托管 CI 实跑 | — |
| 真实外网书源 | 未使用真实外网源；真实源路径用 `.test` 假域名验证 | — |

## 3. 真实 UI 复核（Xvfb + openbox，37 张截图；截图为 1280×800/720×520 窗口原图）

干净数据目录 `/tmp/vs04-gapfix-b-data` 启动（DB 基线见 `remote-b-db-before.txt`：`books` 1 本《星阅示例书》、`chapters` 3、`book_groups` 0、`book_sources` 0、`read_progress` 0、schema max 11）；截图见 `remote-b-screenshots/`，DB 快照见 `remote-b-db-*.txt`。夹具：`remote-b-fixture-explore.json`（`星阅示例源` `fixture://vs04-good` + `fixture://vs04-explore`；`VS04坏发现源` `exploreUrl` 指向 `https://vs04-bad.test/explore`）与 `remote-b-fixture-online.json`（`VS04在线测试源` `https://vs04-online.test`，测后停用）。

### 3.1 GAP-008（非法分组零写入）——**修复确认**

| 步骤 | 操作与结果 | 截图/DB |
|---|---|---|
| 非法「全部」 | 搜索 `苍穹` → 打开《苍穹剑录》详情（宽屏右栏）→ 分组输入 `全部` → 点击「加入书架」：消息条 **`操作失败：「全部」「默认」为内置分组名，不能使用`**（无 `invalid input:`），按钮仍为未加入状态；`books` 仍 1、`chapters` 仍 3、`book_groups` 0、`book_group_members` 0 | `06`,`07`,`remote-b-db-after-invalid-all.txt` |
| 13 字分组名 | 改为 `一二三四五六七八九十甲乙丙` 再点「加入书架」：消息条 **`操作失败：分组名称不能超过 12 个字`**；DB 四表仍零新增；切回书架仅《星阅示例书》 | `08`,`09`,`remote-b-db-after-invalid-13.txt` |
| 合法「玄幻」 | 再次从发现搜索进入新详情，输入 `玄幻` 点击加入：提示 **`已加入书架 · 已写入 4 章`**，按钮变为「已加入书架」；DB `books` 2（《苍穹剑录》4 章）、`chapters` 7、`book_groups` 新增 `玄幻`、`book_group_members` 1 | `11`,`remote-b-db-after-valid-group.txt` |
| 已存在书重复加入（非法） | 再次搜索打开《苍穹剑录》新详情（未 Added 态，按钮可用），输入 `全部` 点击加入：提示 `操作失败：「全部」「默认」为内置分组名，不能使用`；前后 DB 完整快照 **逐字节一致**（原书/目录/分组/阅读进度均保持） | `39`,`remote-b-db-before-existing-invalid.txt`、`remote-b-db-after-existing-invalid.txt` |
| 成功后再点加入 | 已加入状态按钮不可再点（点击无效果、原提示保持），故“同一详情重复加入”不构成修改入口；已存在书的非法分组以重新打开详情路径验证（上一行） | `12` |
| 后续主链路 | 更新目录提示 `目录已更新，共 4 章`；点「开始阅读」进入第 1 章正文；返回书架显示两本书与 chips「全部2 / 默认1 / 玄幻1」，点「玄幻」仅显示《苍穹剑录》；重启后仍保持（DB 最终 `read_progress` 1 行） | `13`～`16`,`30`,`remote-b-db-final.txt` |

### 3.2 GAP-009（详情成功不残留「正在加载详情…」）——**修复确认（失败/重试 UI 未自然触发）**

- 宽屏 1280×800：在线（夹具）详情加载成功显示书名/作者/简介/目录，底部消息条为空（`05`）；随后加入书架/更新目录的动作消息正常显示且不被 Ready 清理覆盖（`11`、`13`）。
- 窄屏 720×520：单列详情路由（返回标签「← 搜索」）加载后及滚动到底部均无「正在加载详情…」残留（`34`、`35`）。
- 失败态与重试：离线环境无法自然触发详情加载失败（夹具详情恒成功；`.test` 真实源搜索无结果可点；书架/详情本地加载恒成功），未伪造；由 `detail_message.rs` 单测（`Loading` 保留、`Error` 生成 `加载详情失败：…`）与 `vs04_gap_fixes` 集成测试（`load_for_book("missing-book")` → `书籍或书源不存在，请刷新后重试`）覆盖，代码审阅确认 `apply_detail_state` 统一走 `detail_message_for`。

### 3.3 GAP-010 + OBS-008（空关键词与错误态占位）——**修复确认（附 N1/N3）**

| 场景 | 操作与结果 | 截图 |
|---|---|---|
| 发现页空回车 | 发现页搜索框空内容按回车：停留发现页，搜索框下方显示红色 **`请输入搜索关键词`**（宽/窄均生效） | `03`,`32` |
| 发现页纯空格/空回车后非空提交 | 输入 `苍穹` 回车：提示清除并进入搜索页，结果 2 条（`04`） | `04` |
| 搜索页空关键词（夹具） | 详情加载后清空搜索词回车：消息条 `请输入搜索关键词`（无重试按钮），结果清空（不显示「找到 3 条结果」），右侧详情清空为「从左侧搜索结果选择一本书」，占位标题 `输入书名或作者开始搜索` | `24` |
| 搜索页纯空格 | 输入 3 个空格回车：同样提示 `请输入搜索关键词`、不发起搜索；但输入框仍保留空格（见 N3） | `25` |
| 搜索页空关键词（真实源启用） | 启用 `VS04在线测试源` 后空词回车：提示 `请输入搜索关键词`，**不出现「全部源失败」**、不返回任何结果 | `29` |
| 真实源全失败 | 搜索 `测试`：错误横幅 `全部源失败：VS04在线测试源：网络连接失败` + 「重试」；**不再并存**「换个关键词再试试」占位与示例源说明（OBS-008 修复确认）；窄屏同样隐藏占位（见 N1 位置问题） | `28`,`38` |
| 正常空结果 | 夹具路径搜索 `不存在的书`：横幅 `没有找到匹配的书籍`、重试按钮显示、占位标题 `换个关键词再试试` | `26` |

### 3.4 GAP-011（安全中文错误文案）——**修复确认**

| 场景 | 实际可见文案 | 截图 |
|---|---|---|
| 非法分组（保留名/超长） | `操作失败：「全部」「默认」为内置分组名，不能使用`；`操作失败：分组名称不能超过 12 个字`（均无 `invalid input:`） | `07`,`08`,`39` |
| 坏发现源 | 右栏 `加载分类失败：发现源适配器尚未接入`；左栏错误横幅 `发现源适配器尚未接入`（无 `chapter content unavailable:`） | `20` |
| 真实源网络失败 | `全部源失败：VS04在线测试源：网络连接失败`（`SourceFailed` 中文保持） | `28` |
| 禁用源详情 / 空目录更新 / `BookNotFound`·`Storage` 回落 | 离线 UI 未自然触发（无可用真实规则结果源；空目录需可返回空 TOC 的源；书架详情本地加载），**未伪造**；由 `shared/error_text.rs` 4 项单测（`Storage`/`InvalidInput` 英文/URL/控制符/超长回落动作级中文、`BookNotFound` 固定中文、`ContentUnavailable` 安全中文保留）、`features/search` 安全文案单测与 `vs04_gap_fixes` 集成测试覆盖；代码审阅确认搜索/详情/发现 Feature 与 `save_explore_editor`/置顶失败/打开阅读失败均走 `safe_error_text` 或固定中文 | — |
| 技术日志与 UI 泄漏 | 本次 UI 未触发“技术细节回落”分支（无可达技术错误），应用 stderr 仅有既有 `xdg desktop settings` 告警；`error_text.rs` 单测断言返回值不含 `SQLITE`/`invalid input:`/URL，且 `eprintln!` 仅输出原始错误到 stderr，不进入 UI 文案 | `remote-b-app-log.txt`、`remote-b-app-restart-log.txt` |

### 3.5 回归、GAP-012 边界与重启

- 主链路（搜索→详情→加入书架→更新目录→开始阅读→书架分组筛选→重启保持）全部通过（`04`～`16`、`30`）；重启后 `books` 2、`chapters` 7、`book_groups` 1（玄幻）、成员 1、`book_sources` 3（在线测试源停用、两夹具启用）、`read_progress` 1 行、schema max 11（`remote-b-db-final.txt`）。
- **GAP-012 未被顺手修改（符合移交 VS-16）**：选坏发现源报错后切到 `星阅示例源`，右栏分类已 Ready，左栏仍残留旧错误横幅 `发现源适配器尚未接入`（`21`，文案已随 GAP-011 变中文）；点选「热门推荐」加载书单后横幅清除（`22`）。
- 窄屏：720×520 发现/搜索/详情/返回均正常；详情返回搜索保留查询 `苍穹` 与 2 条结果（`33`、`36`）；窄屏搜索空词占位正常（`37`）。
- 未触碰暂停项 OBS-003/OBS-004②/GAP-004 与 OBS-005/006/007。

## 4. 新发现问题与观察（不改代码）

1. **N1（P2，UI 布局回归，新发现）——搜索错误态消息条与「重试」被推到页面底部**：搜索失败（`state == "error"`）时 `SearchPage.slint` 隐藏了 `results.length == 0` 的空结果占位（OBS-008 修复），该占位原本承担 `vertical-stretch: 1` 支撑；隐藏后消息条成为竖向布局末尾元素，被拉伸到窗口底部：宽屏 1280×800 横幅落在左下角 y≈635（`28`，与搜索框/说明间约 350px 空白），窄屏 720×520 横幅落在 y≈483（`38`，约 260px 空白），与修复前横幅紧跟说明（上轮截图 `remote-vs04-b-25`）明显不同。功能与文案正确，但错误态可发现性/视觉一致性回退。建议：错误态保留一个 `vertical-stretch: 1` 的空占位（或为消息条包裹 stretch 容器），保持横幅位置稳定，仅隐藏空占位文案。
2. **N2（P3，UI 布局观察，仅宽屏发现页空源态）——空词提示出现后分组 chips 与空态下坠**：宽屏发现页在**尚未导入任何书源**的空态下输入空回车显示提示后，「全部/默认/示例」chips 下移到面板中部（`03`，与提示间约 150px 空白）；导入书源后同样提示布局正常（`40`），窄屏空态正常（`32`）。不影响功能，建议后续从空态布局稳定角度评估。
3. **N3（P3，细节偏差）——纯空格搜索输入未归一化输入框**：输入纯空格回车后提示与不搜索行为正确（`25`），但输入框仍保留空格，未按 `XY-PLAN-019 §3.3`「空词时归一化为空串/提示」清空；不构成行为阻断。
4. 说明：工具栏/控制台无新增异常；本轮未观察到其他 D/E 级问题；GAP-012 残留行为与移交状态一致。

## 5. 证据索引

- 报告：`remote-b.md`
- 自动化/环境/受限：`remote-b-environment.txt`、`remote-b-desktop-test.txt`、`remote-b-desktop-build.txt`、`remote-b-workspace-test.txt`、`remote-b-workspace-nonroot.txt`、`remote-b-vs04_gap_fixes.txt`、`remote-b-regression.txt`、`remote-b-app-tests.txt`、`remote-b-fmt-gates.txt`、`remote-b-limited.txt`
- 应用日志：`remote-b-app-log.txt`、`remote-b-app-restart-log.txt`
- DB 快照：`remote-b-db-before.txt`、`remote-b-db-after-invalid-all.txt`、`remote-b-db-after-invalid-13.txt`、`remote-b-db-after-valid-group.txt`、`remote-b-db-before-existing-invalid.txt`、`remote-b-db-after-existing-invalid.txt`、`remote-b-db-before-restart.txt`、`remote-b-db-final.txt`
- 夹具：`remote-b-fixture-explore.json`、`remote-b-fixture-online.json`
- 截图（37 张，`remote-b-screenshots/`；文件编号沿用操作顺序，10/17/23 为空号）：
  - `01` 初始书架；`02` 发现空态；`03` 发现空回车提示（宽，N2）；`04` 宽屏搜索结果；`05` 宽屏详情无加载残留；`06` 输入「全部」；`07` 全部失败中文提示且零写入；`08` 13 字失败提示；`09` 失败后书架仅示例书；`11` 合法「玄幻」加入成功；`12` 已加入后按钮不可再点；`13` 更新目录成功；`14` 阅读页；`15` 返回书架两本；`16` 玄幻分组筛选；`18` 导入两夹具源；`19` 发现源列表；`20` 坏源中文错误；`21` 切好源后 GAP-012 旧横幅仍在（移交 VS-16）；`22` 加载书单后旧横幅清除；`24` 搜索空词提示（宽）；`25` 纯空格提示（输入框保留空格，N3）；`26` 正常空结果；`27` 导入在线源；`28` 真实源失败错误横幅（无空占位，位置底部 N1，宽）；`29` 真实源空词提示；`30` 重启后书架保持；`31` 窄屏发现；`32` 窄屏发现空词提示；`33` 窄屏搜索 2 条；`34` 窄屏详情无加载文案；`35` 窄屏详情滚动后无消息；`36` 窄屏返回搜索保留；`37` 窄屏搜索空词提示；`38` 窄屏错误横幅位置底部（N1）；`39` 已存在书非法分组失败且 DB 不变；`40` 宽屏发现提示在有书源时布局正常。

## 6. 复核结论与回传

- 自动化：桌面壳 **34 passed / 0 failed / 2 ignored**（EXIT=0）、构建 EXIT=0、`vs04_gap_fixes` 3/0、回归三套 9/0、`xy-reader-app --lib` 30/0、`xy-doctor` 7/0、fmt 双处 EXIT=0、`ui_gate` 742 行 0/0、`engine_gate` 0/0；根 workspace **412 passed / 1 failed / 0 ignored**（EXIT=101，唯一失败为既有 root 权限项），`nobody` 同二进制 **7/7**，有效 **413/0**（未宣称 root 全绿）。行数与范围核对全部通过（schema 仍 v11，无 0012+，未改依赖/`BookDetailPage.slint`，GAP-012 未被改动）。
- 真实 UI：**GAP-008、GAP-009、GAP-010、GAP-011 与 OBS-008 全部确认修复生效**（非法分组四表零写入且重启/书架不变、已存在书非法分组 DB 逐字节不变；宽/窄详情无加载残留；空词统一提示且不发起搜索；错误态不再并存「换个关键词再试试」；错误文案均中文无英文前缀）。
- 新发现 **N1（P2 UI 布局回归）**：搜索错误态消息条与重试按钮被推到页面底部（宽/窄屏均复现，`28`、`38`），建议本批修复（保留 stretch 占位）或明确登记后由主机 A 决定是否不影响合入；**N2/N3（P3）** 为宽屏发现空源态布局下坠与纯空格输入框未清空，可登记后续处理。
- 建议：修复逻辑本身与门禁均通过，已具备合入条件；若要求 VS-04 判 A，建议先处理 N1（并确认 N2/N3 是否纳入），其余受限项（Android/fixture 200/托管 CI/外网源）如实保留。
- 本分支 `task/vs04-gap-fix-b` 仅新增上述报告、日志、DB 快照、夹具与 37 张截图，未改业务代码；仅推送该分支。
