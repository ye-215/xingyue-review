# VS-05「订阅阅读」阶段 2 主机 B 只读复核报告（remote-vs05-b）

- 分支：`task/vs05-audit-b`（基于 `origin/task/vs05-audit-a` @ `5fa9943`，独立工作树 `/workspace/xy-vs05-b`）
- 性质：**只读复核，只回传证据，不修代码**；未改业务代码/UI/schema/依赖/迁移，未碰 OBS-003/OBS-004②/GAP-004 暂停项与已移交 VS-16 的 GAP-012，未 force push、未推 `main`
- 环境：5 vCPU / 8.2 GiB 无 swap；`CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target`（符号链接复用 `/workspace/xy-vs04-b/target` 既有编译缓存，见 `remote-vs05-b-environment.txt`）；`cargo` 全部 `--offline -j 1`
- 真实 UI：Xvfb `:99` + openbox，宽 1280×800 / 窄 720×520，隔离数据目录 `/tmp/vs05-ui-data`，`XINGYUE_DESKTOP_SEED_SUBSCRIPTION_DEMO=1`；仅本地夹具与 `127.0.0.1:18089` 回环，不访问外网
- 截图：**53 张**（`remote-vs05-b-screenshots/`）；DB 快照：`remote-vs05-b-db-winter-notes-before-markread.txt`、`remote-vs05-b-db-gap013-evidence.txt`、`remote-vs05-b-db-final.txt`

## 1. 自动化真实结果（全部 `--offline -j 1`）

| 命令 | 结果 | 日志 |
| --- | --- | --- |
| `cargo build --manifest-path apps/reader-desktop/Cargo.toml --offline -j 1` | **EXIT=0** | `remote-vs05-b-desktop-build.txt` |
| `cd apps/reader-desktop && cargo test --offline -j 1` | **34 passed / 0 failed / 2 ignored**，EXIT=0 | `remote-vs05-b-desktop-test.txt` |
| `cargo test --workspace --no-fail-fast --offline -j 1` | **418 passed / 1 failed**，EXIT=101；唯一失败为既有 root 权限项 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails` | `remote-vs05-b-workspace-test.txt` |
| 同一二进制 `nobody` 复验（7/0） | **7 passed / 0 failed**，EXIT=0 → 有效 **419/0**（如实登记，不宣称 root 全绿） | `remote-vs05-b-workspace-nonroot.txt` |
| `cargo test -p xy-reader-app --test d_subscription --offline -j 1` | **1 passed / 0 failed**，EXIT=0 | `remote-vs05-b-d_subscription.txt` |
| `cargo test -p xy-reader-app --test u_p4_dictionary_feed_host --offline -j 1` | **2 passed / 0 failed**，EXIT=0 | `remote-vs05-b-u_p4_dictionary_feed_host.txt` |
| `cargo test -p xy-reader-net --test feed_fetch --offline -j 1` | **4 passed / 0 failed**，EXIT=0 | `remote-vs05-b-feed_fetch.txt` |
| `cargo test -p xy-reader-app --lib --offline -j 1` | **30 passed / 0 failed**，EXIT=0 | `remote-vs05-b-app-lib.txt` |
| `cargo test -p xy-doctor --offline -j 1` | **7 passed / 0 failed**（其余目标 0），EXIT=0 | `remote-vs05-b-xy-doctor.txt` |
| `cargo fmt --all -- --check` / 桌面壳 `--manifest-path apps/reader-desktop/Cargo.toml -- --check` | 均 **EXIT=0** | `remote-vs05-b-fmt-gates.txt` |
| `python3 tools/ui_gate.py` | `app.slint=742 行；errors=0 warnings=0`，EXIT=0 | 同上 |
| `python3 tools/engine_gate.py` | `members=15 target_crates=11/11`；`errors=0 warnings=0`，EXIT=0 | 同上 |
| schema 核对 | 迁移止于 `0011_normalize_book_groups.sql`，`LATEST_SCHEMA_VERSION = 11`，**无 0012+** | 同上 |

## 2. VS-05 主链路与宽/窄屏、重启恢复

- **宽屏双栏**（`02`）：`全部 3 / 未读 —（禁用）/ 失败 1`；默认选中「晨读电台」，右栏 4 条 +「加载更多」；「失效订阅」失败徽标。
- **源筛选与分类**（`03`、`04`、`05`、`31`）：失败筛选仅剩「失效订阅」、右栏空态；点未读 chip 无响应（禁用）；动态分类全部/推荐/视频/播客/漫画生效；切分类重置为 4 条，`加载更多 4→8→9` 后按钮变「已全部加载」（`23`～`25`、`33`、`34`）；列表/网格切换及返回保留分类/视图/limit（`26`、`27`）。
- **五类资源详情与舞台**：文章（`14`～`22`、`57`～`60`）、音频（`39`～`41`）、视频（`42`、`43`）、漫画（`44`～`46`）、图片（`47`、`48`、`50`）均见真实标题/分类/类型/来源·时间/摘要/主按钮与占位说明；音频进度 25→50→100% 并标记已读（DB `is_read=1, progress=100`）、视频进度 25%、漫画翻页至 4 并已读、图片翻页至 4 并已读（`41`、`46`、`50`）。
- **逐级返回与重启**：返回逐级回退并保留筛选/分类/视图/limit（`23`、`27`）；完全重启应用后重进订阅页，`全部 7 / 未读 5（禁用）/ 失败 2`，7 源、已读 5 与进度均保持（`49`、`63`、`remote-vs05-b-db-final.txt`）。会话内页面路由重启后回到订阅首页（设计边界，非缺陷）。
- **窄屏 720×520**（`51`～`54`）：源列表→推荐资源列表→详情→舞台→逐级返回完整可用，顶栏「添加订阅」、弹窗输入框与按钮完整未裁切；但**消息条出现时舞台底部操作按钮被推出视口**（见新增问题 N1，`51`）。

## 3. GAP-013 / 014 / 015 复核结论（均确认复现）

- **GAP-013 确认（D-P1）**：
  - 单页文章「冬日读书笔记」舞台初始 `第 1 / 1 页 · 字符偏移 0`（`15`）；点击「标记已读」→ 提示「已标记已读」，但状态行无「已读」，DB `is_read=0`（`16`、`db-winter-notes-before-markread.txt`）；返回重进仍提示/仍 `is_read=0`（`19`）；点「下一页」提示「已经是最后一页」，`is_read=0`（`20`）；滚动后再次点「标记已读」仍虚假成功（`21`、`22`、`db-gap013-evidence.txt`）。
  - 本地回环真实 RSS 多页长文（`1536` 字符，`第 1 / 2 页`，`57`）同样手动「标记已读」虚假成功且 DB `is_read=0`（`58`）；翻到末页后**自动已读生效**，`第 2 / 2 页 · 字符偏移 937 · 已读`，DB `is_read=1, read_progress=937`（`59`、`db-gap013-evidence.txt`）；点「上一页」再「保存进度」后 `is_read` 保持 1、`read_progress` 被写回 0（`60`，见新增问题 N2）。
  - 媒体（音频/漫画/图片）「标记已读」**正常生效**（`41`、`46`、`50`），故 GAP-013 仅限文章路径。
- **GAP-014 确认（D/E-P2）**：
  - 空 URL 添加显示 `添加失败：invalid input: 订阅地址不能为空`（`29`）；「失效订阅」刷新显示 `刷新失败（已保留上次条目）：chapter content unavailable: 模拟订阅抓取失败: fixture://subscription-demo/fail`，旧条目保留，DB `last_update_error` 持久化该英文原始串（`37`、`db-final.txt`）。
  - 对比：本地回环 `http://127.0.0.1:18089/500` 真实 HTTP 500 刷新显示纯中文安全文案 `刷新失败（已保留上次条目）：http://127.0.0.1:18089/500：网络连接失败`，DB `last_update_error` 同串（`62`），说明前缀污染来自夹具/领域错误直出路径，真实网络适配层已是中文。
- **GAP-015 确认（D/UI-P2）**：
  - 添加 `fixture://feed/audit.xml` 成功（`订阅源已添加`），弹窗**不关闭**、表单仅清空、**未选中新源**，当前选中仍为「晨读电台」（`30`）。
  - 在真正的「失败 1」筛选下（`31`）添加 `fixture://feed/audit2.xml` 后，新源**在失败筛选下不可见**，弹窗仍打开，提示条与主页面残留（`32`）。
  - 同 URL 再次添加显示「订阅源已更新」，DB 源数不变（幂等，`33`）。

## 4. OBS-009 / 010 / 011 复核结论（均确认）

- **OBS-009 确认**：弹窗写「留空则使用站点标题」「支持 RSS / Atom / 媒体页」（`28`、`54`），实际空名回落为完整 URL（如 `fixture://feed/audit.xml`、`http://127.0.0.1:18089/rss.xml`；`34`、`55`）。
- **OBS-010 确认**：从长文舞台逐级返回至订阅首页后连按两次 `Alt+Right`，截图逐字节无变化（`98`→`99`→`100`，`61` 归档前置态），无法前进恢复资源/舞台；正常返回与重启恢复不受影响。
- **OBS-011 确认**：「失效订阅」刷新失败提示条在切页/重进订阅页后消失，源行仅剩「失败」徽标，屏幕不可见 `last_update_error`（读屏 `accessible-label` 可读；`38`、`49`、`63`）。

## 5. 新增问题（现象 / 截图 / 复现 / 根因初判，编号由主机 A 汇总）

- **N1（D/UI，P2）消息条出现后舞台底部操作按钮被推出视口**：
  - 现象：点击「标记已读」「下一页」「保存进度」等产生消息条后，舞台卡片下移，四个按钮（上一页/下一页/保存进度/标记已读）落到视口之外，需手动滚轮/拖动才可见；窄屏同样出现。
  - 截图：`16`、`17`、`21`、`79`、`80`、`82`、`51`（窄屏 `51_narrow_image_stage_buttons_below_fold.png`）。
  - 复现：任意五类舞台 → 点「标记已读」或「保存进度」→ 观察按钮是否仍在视口内。
  - 根因初判：消息条占用垂直布局高度，舞台父容器未为消息条预留空间或自动滚动到底部；与消息条 push 后顶部按钮（刷新/添加）下移约 46px 属同一布局推挤问题。
- **N2（E/P2）文章「保存进度」可把已读文章的进度覆盖回 0**：
  - 现象：多页文章翻到末页自动已读（`is_read=1, read_progress=937`）→ 点「上一页」→ 点「保存进度」→ `read_progress` 变为 0，`is_read` 保持 1；重进舞台回到第 1 页而非末页。
  - 截图：`59`、`60`；DB `remote-vs05-b-db-gap013-evidence.txt`。
  - 根因初判：`SaveArticleProgress` 直接写当前页字符偏移，未像 `is_read` 一样保留已读文章的最大进度（`CASE WHEN is_read=1 THEN 1 ELSE ?3 END` 只保护已读标志，未保护进度）。

## 6. 本地回环真实抓取（不访问外网）

- 127.0.0.1:18089 临时 HTTP 服务提供 RSS 2.0（含 1536 字符长文 + 短文）、Atom、500、坏 XML；添加 `http://127.0.0.1:18089/rss.xml` 后刷新：源状态 `ok`，解析出 2 条真实文章（`56`、`db-final.txt`）；长文分页/末页自动已读见 §3。
- 添加 `http://127.0.0.1:18089/500` 刷新：源状态 `error`、旧条目保留、中文安全提示与 DB `last_update_error` 见 §3（`62`）。Atom 与坏 XML 的解析/错误保护由 `u_p4_dictionary_feed_host` 2/0、`xy-reader-net feed_fetch` 4/0 覆盖，未在 UI 逐个重复添加。

## 7. 受限未执行项（如实登记，不宣称通过）

- Android NDK / 移动端构建：环境无 NDK，未执行。
- fixture 200 源私有语料：本地无该私有语料，未执行。
- 托管 CI：无托管 CI 环境，未执行。
- 真实外网订阅源：按约束不访问外网，仅以 127.0.0.1 回环与本地夹具替代。
- 订阅刷新失败原因的读屏可访问性仅静态核对 `accessible-label`，未做真实屏幕阅读器验证。

## 8. 结论

VS-05 订阅阅读**主链路、宽/窄屏、真实回环抓取与重启恢复均可用**；主机 A 初检登记的 **GAP-013、GAP-014、GAP-015 与 OBS-009/010/011 全部确认复现**，另新增 N1（消息条推挤舞台按钮出视口）、N2（保存进度覆盖已读文章进度）。**初检阶段只回传证据，不判 A**，待用户确认修复批次后再做修复与复核。
