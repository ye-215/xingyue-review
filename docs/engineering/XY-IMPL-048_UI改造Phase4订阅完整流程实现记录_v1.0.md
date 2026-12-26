# XY-IMPL-048：UI 改造 Phase 4 订阅完整流程实现记录 v1.0

- **日期**：2026-12-26
- **状态**：已完成（Phase 4；下一步 Phase 5 书源管理双栏）
- **依据**：`XY-PLAN-016 v1.0（补充 7）`、`XY-ARCH-008`、`XY-DESIGN-005`、`XY-DESIGN-006`、`XY-SPEC-003`（VS-22）、整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`
- **证据**：`docs/test/evidence/ui-redesign-20261226/phase4_subscription.md`、`docs/test/evidence/ui-redesign-20261226/phase4-subscription/`

## 1. 目标与范围

完成订阅页「双栏源列表 + 动态分类 + 资源列表/网格 + 分批加载」到「资源详情」再到「文章/视频/漫画/图片/音频舞台」的完整闭环，并覆盖宽/窄屏路由、逐级返回状态保留与恢复。

只改 UI/Slint、平台路由、Binder 投影与最小导航装配；不改 Core/Data/Feature 业务语义与 schema，不写死原型样例数据，缺字段诚实空态，媒体舞台仍为现有能力的占位呈现。

## 2. 路由与数据契约

- 平台路由新增 `Route::SubscriptionResource`（code 16，页面 ID `S7a`，资源详情）与 `Route::SubscriptionStage`（code 17，页面 ID `S7b`，内容舞台），均归属顶部 `Subscriptions` 目的地且不进入共享层；已先登记 `XY-ARCH-008` §11.1 与 `XY-SPEC-003` VS-22。
- 宽屏路由 5 为双栏：左 `SubscriptionSourcePane`，右 `SubscriptionDetailPane`；点击资源 `push` 16 → 主按钮 `push` 17 → 返回逐级回退并保留源筛选/分类/视图/limit。
- 窄屏路由 5 仅源列表，选源 `push` 路由 6（`SubscriptionArticlesPage`，复用 `SubscriptionDetailPane`），再进 16/17；旧路由 7 保留历史恢复兼容。
- `SubscriptionUi` 扩展资源/分类/详情/舞台投影与 10 个回调，均从现有 `SubscriptionSource`/`SubscriptionArticle` 与 Feature 读取结果推导，不新增业务接口。
- `restore.rs` 对 16/17 按保存的 `sub_source_id`/`sub_article_id` 校验后恢复到资源详情或舞台；源/资源失效回订阅列表。

## 3. 变更文件

| 类型 | 文件 | 说明 |
|---|---|---|
| 新增 | `apps/reader-slice/ui/components/SubscriptionPanels.slint` | 订阅源项/分类项/资源项模型与 chips、源列表、资源行/网格卡、详情面板（含固定头部、动态分类、阴影分隔线、视图切换、仅资源区滚动、加载更多/已全部加载） |
| 新增 | `apps/reader-slice/ui/pages/SubscriptionResourcePage.slint` | 资源详情：大封面/首字、标题、内容分类与资源类型 pill、来源/时间、简介、按类型主按钮 |
| 新增 | `apps/reader-slice/ui/pages/SubscriptionStagePage.slint` | 内容舞台：文章分页阅读、视频占位播放、音频/歌曲占位、漫画分镜占位、图片单页占位；进度条/步进/保存进度/标记已读 |
| 新增 | `apps/reader-slice/ui/routes/SubscriptionRoutes.slint` | 资源详情/内容舞台路由包装 |
| 重写 | `apps/reader-slice/ui/routes/SubscriptionWorkspace.slint` | 宽屏订阅双栏（源列表固定宽度公式 + 右侧自适应）与窄屏源列表宿主、添加订阅弹窗 |
| 重写 | `apps/reader-slice/ui/pages/SubscriptionSourcesPage.slint` | 窄屏路由 5 源列表页：页头/添加订阅/源筛选 chips/源列表；消息条固定 34px 不参与纵向拉伸 |
| 重写 | `apps/reader-slice/ui/pages/SubscriptionArticlesPage.slint` | 窄屏路由 6 资源列表整页，复用 `SubscriptionDetailPane`；消息条固定高度单行省略 |
| 修改 | `apps/reader-slice/ui/theme.slint` | 新增内容舞台与漫画占位色 token |
| 修改 | `apps/reader-slice/ui/page_ui.slint` | `SubscriptionUi` 扩展投影属性与回调 |
| 修改 | `apps/reader-slice/ui/app.slint` | 挂载 16/17 route 与标题「资源详情」「内容播放」；保持 720 行（≤760 门禁） |
| 修改 | `apps/reader-slice/src/bindings/subscription.rs` | 重写投影与 10 个回调、旧路由 7 兼容、源徽标/未读/分类/详情/舞台字段填充 |
| 修改 | `apps/reader-slice/src/bindings/restore.rs` | 16/17 路由恢复分支 |
| 修改 | `apps/reader-slice/src/shell/window.rs` | 返回栈与前进分支支持 5/6/16/17；保存路由包含 16/17 |
| 修改 | `apps/reader-slice/src/navigation.rs` | 新增 16/17、页面 ID、返回父级与断点不归一断言；测试循环 0..=17 |
| 修改 | `apps/reader-slice/src/ui_model.rs` | 移除旧 `subscription_articles` getter/setter |
| 修改 | `apps/reader-slice/src/app_state.rs`、`src/main.rs` | 新增 `sub_source_filter`/`sub_active_category`/`sub_grid_view`/`sub_resource_limit=4` 会话状态 |
| 修改 | `apps/reader-slice/src/composition/bootstrap.rs` | 新增仅 `XINGYUE_SLICE_SEED_SUBSCRIPTION_DEMO=1` 启用的演示 seed（生产默认不注入），含失败订阅源 `fixture://subscription-demo/fail` |
| 修改 | `docs/design/XY-ARCH-008_多平台UI架构规范_v1.0.md` | §11.1 路由 16/17 与说明 |
| 修改 | `docs/spec/XY-SPEC-003_内部接口契约_v1.5.md` | VS-22：新增路由、投影字段、10 个回调整齐 |

## 4. 实现要点

### 4.1 订阅双栏与动态分类

- 左栏固定头部「订阅源」+ 更多提示；chips「全部 N / 未读 / 失败 N」按真实源状态与当前已加载源未读数投影；跨源未读总数取不到时显示「未读 —」并禁用未读筛选，不伪造计数。
- 源徽标：失败显「失败/红」，停用显「停用」，当前选中源显示已加载真实未读数，其他源按 `last_update_status` 显示「正常/待刷新」。
- 右栏固定源名、刷新/更多、动态分类胶囊（当前源已加载 `group_name` 去重 + 始终含「全部」）、阴影分隔线和视图切换；仅资源区使用 `ScrollView`，滚动时头部固定。
- 分类支持自动换行并显式计算行高；资源列表行显示首字/封面色块、标题、来源·分类、右侧类型标签与时间；网格卡 3:4 封面 + 标题/meta；默认列表，每批 4 条，「加载更多」→「已全部加载」。
- `SubscriptionResourceItem` 增加 `cover_text` 等字段用于无封面时首字占位；详情封面同源。

### 4.2 资源详情与内容舞台

- 资源详情封面/标题/两个 pill（`内容分类` 与 `资源类型` 分列真实值）/来源·时间/摘要/主按钮（播放视频、阅读漫画、播放歌曲、阅读文章、查看图片）；宽度约束右栏不坍缩。
- 舞台按真实 `content_type` 分发：文章复用分页正文和进度保存；视频为 760px 上限舞台占位，底部按钮不裁切；音频为唱片占位与进度；漫画为 2+1 分镜占位（宽度 `parent.width - 48px` 不超右缘）；图片为单页占位。
- 舞台消息条统一中性色 `surface-soft`/`ink-secondary`，不再误用错误/成功色区分。
- 舞台返回详情、详情返回资源列表；返回后重新加载当前源并保留筛选/分类/视图/limit。

### 4.3 最小演示 seed（仅显式开关）

- `seed_subscription_demo_if_enabled` 通过 `XINGYUE_SLICE_SEED_SUBSCRIPTION_DEMO=1` 启用，写 `bootstrap.subscription_demo_seeded` 防重；生成「晨读电台」（9 条，覆盖文章/视频/音频/漫画/图片，分类推荐/视频/播客/漫画，其中一条已读）、「城市漫游」（3 条，含文章+图片）、「失效订阅」（失败状态，URL 含 `fail` 以便真实刷新路径返回失败）；生产默认不注入。

## 5. 验证与证据

- `python3 tools/ui_gate.py`：通过，`app.slint=720 行；errors=0 warnings=0`。
- `cargo build --manifest-path apps/reader-slice/Cargo.toml`：通过（`taskset -c 0 cargo build -j 1`，3m03s；仅既有 `ReaderPage.slint ReaderAction` 未使用警告）。
- `cargo test --manifest-path apps/reader-slice/Cargo.toml`：`23 passed; 0 failed; 2 ignored`（导航测试覆盖 16/17 与断点不归一）。
- Xvfb 实测（fixture 数据目录 `/home/user/ui-p4-final-data`，`XINGYUE_SLICE_SEED_SUBSCRIPTION_DEMO=1`）：
  - 1280×800：订阅双栏初始（全部 3/未读 8/失败 1）→ 加载更多 4→8 条出现滚动条、头部固定 → 视频/音频/漫画/图片资源详情与对应舞台 → 返回列表保留 limit 与筛选；文章详情/文章舞台分页与已读状态；失败订阅源刷新失败提示条（34px、单行省略）不拉伸，已复截 `refresh-failed-1280x800.png`；文章详情/文章舞台已复截 `resource-detail-article.png`、`stage-article.png`。
  - 880×640：双栏并回、舞台与图片舞台不溢出。
  - 720×520：源列表 → 资源列表（路由 6）→ 资源详情 → 舞台 → 逐级返回；失败源空态与刷新失败提示不拉伸（`refresh-failed-720x520.png`），内容区可纵向滚动。
  - 截图与步骤详见 `phase4_subscription.md` 与 `phase4-subscription/`（截图均为隔离临时数据目录生成的真实投影，不写死 UI 数据）。

## 6. 取舍与已知边界

- 跨源未读总数受现有 Feature 能力限制，未读 chip 仅展示当前源已加载真实未读数或「—」，未读筛选禁用；不新增计数接口。
- 媒体舞台为占位与进度保存，不伪装解码播放；真实媒体/图片资源加载留待后续能力接入。
- 文档文案中的旧路由 7 仅作历史恢复兼容，不再作为正常订阅入口。
- 添加订阅弹窗复用既有 `SubscriptionAddDialog`，未修改其业务逻辑；弹窗交互仅在既有组件路径上验证打开/关闭。
- 本轮发现并修复：详情右栏宽度坍缩、漫画/图片占位超宽、视频舞台底部按钮被挤出、舞台消息条误用错误色、订阅三处消息条被纵向拉伸、演示失败源 URL 未命中失败夹具（改为 `fail`）。

## 6.1 最终复编复验（2026-12-26）

- 采用单核单任务构建（`taskset -c 0 cargo build -j 1`）避开并行 codegen 峰值内存，编译 3m03s 成功；`ui_gate` 通过（`app.slint=720`）；`cargo test` 23 passed / 0 failed / 2 ignored。
- 复测确认三处消息条已固定 34px、不参与纵向拉伸且单行省略；补齐 1280/720 失败刷新截图与文章详情/舞台截图，证据目录共 18 张。
- 说明：本机物理内存 4GB，最终链接/代码生成阶段按默认并行度可能触发 OOM；构建时建议先停掉测试实例，并用 `taskset -c 0 cargo build -j 1` 或 `CARGO_BUILD_JOBS=1` 串行执行。

## 7. 后续

下一步 **Phase 5：书源管理双栏、配置校验与导入弹窗**（任务 #74）。