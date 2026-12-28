# Windows 真机问题统一修复进展（2026-12-28 第一批+WIN-009+链路第二批）

参考方案：`docs/plan/XY-PLAN-022_Windows真机问题与网页到前端链路缺口统一修复方案_v1.0.md`。

## 本轮已实现（待 Windows 真机复核）

| 编号 | 状态 | 实现摘要 |
| --- | --- | --- |
| WIN-001 | 已实现·待真机复核 | `main.rs` 增加 `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`，release 启动不再弹出控制台。 |
| WIN-002 | 已实现·待真机复核 | 新增 `ui/components/PaperIcon.slint`（24×24 网格矢量 Path，按原 glyph 字符串映射）；替换 `PaperIconButton`、账户/书架/阅读/发现/书源/订阅/设置/搜索页等 Uni​​code 符号图标，中文单字徽标保留。 |
| WIN-003 | 已实现·待真机复核 | `ReaderPage` 顶栏返回改走独立 `reader-exit-to-shelf()`，直接绑定 `reader_back_to_shelf()`；系统返回/Esc 仍走 `reader_back()`。 |
| WIN-004 | 已实现·待真机复核 | `DiscoverSourcesPanel` 的 `ScrollView` 收敛为单一 `VerticalLayout`，循环内按 `compact-list` 切换紧凑行/手风琴卡片。 |
| WIN-005 | 已实现·待真机复核 | 新增 `composition/native_source/explore.rs`：`NativeExploreSource` + `CompositeExploreSource` 接入 `SyncSource::explore_categories/explore_books`；`fixture://` 走夹具，`http(s)` 走真实引擎，真实失败不回落夹具；`bootstrap.rs` 替换单夹具注入。 |
| WIN-006 | 已实现·待真机复核 | 书架搜索按钮与 Ctrl+F 统一触发 `SearchUi.open-search()` 进入全局搜索并递增聚焦脉冲；移除书架内联搜索行、本地过滤入口与 `query` 空态分支；`app.slint` 降至 758 行。 |
| WIN-007 | 已实现·待真机复核 | 导入弹窗增加「选择文件」并更新能力提示；新增 `xy-reader-platform::files`（`pick_text_file`/`read_text_limited`/`decode_text`，≤10 MiB，UTF-8/BOM、UTF-16 LE/BE BOM）；`bindings/source_import.rs` 支持粘贴 JSON、本地路径/`file://`、`http(s)` URL（`NetHttpFetcher` 15s、10 MiB、仅 http(s)），统一送既有 `parse_legado_json`。 |
| WIN-009 | 已实现·待真机复核 | 新增 `ui/components/SourceRuleForm.slint`：右栏六页签（基本/搜索/发现/详情/目录/正文），基本页固定 URL/书名/分组/注释/发现分类 + 登录项只读 `---` + 书籍URL正则/请求头/变量说明/并发率/jsLib；搜索/发现/目录/正文按 Legado JSON 键拆字段，JSON 用 `serde_json::Value` 合并并保留未知键/嵌套、空值删键、非法 JSON 页签只读保留原文；**详情页签全部字段可编辑并保存，新增「允许修改作者名」（`canReName`，写布尔值）**；`BookSourceRuleEdit` 增加 `rule_book_info_json`，`SourceStore::update_book_source_with_rules` 基础字段+规则列单事务更新；`bindings/source_rule_fields.rs` 增加 key 前缀（`rule_search./rule_explore./rule_book_info./rule_toc./rule_content.`）修复字段编辑不落库；`bindings/source_rules.rs` 草稿/合并/校验/回调（均 ≤400 行）；`SourcePanels.slint` 净减，`app.slint` 759 行 ≤760；草稿纳入未保存比较与重置/切源确认。 |
| WIN-008 | 已实现·待真机复核 | `SourceDetailPane` 顺序调整为标题/状态 → 基本设置 → 发现分类 → 重置/保存 → 规则校验（含重新校验与五枚状态胶囊）。 |
| WIN-010 | 已实现首版·待真机复核 | 平台新增内置 OFL 许可证文本兜底，在线许可证抓取失败不再阻断安装/不再只报未知原因；源宋体增加经实测可达的 jsDelivr 镜像；失败文案改为中文安全提示并将技术细节写日志；单源超时调为 60s。 |

## 链路缺口第二批（已实现·待真机复核）

| 编号 | 状态 | 实现摘要 |
| --- | --- | --- |
| CHAIN-01 | 已实现·待真机复核 | 新增 `xy-reader-net/src/feed/article.rs`：feed 自带全文优先，否则抓 `article.link`（20s/8MiB/2 次尝试，清理 script/style/nav/header/footer 等噪声，article→main→body 抽取，200k 字符上限）；失败统一 `ContentUnavailable("无法提取正文，请打开原文")`，不生成假段落；`ParsedArticle.has_full_content` 避免摘要冒充全文；新增 `CompositeArticleContent`（fixture 走夹具、真实失败不回落）；桌面订阅文章改后台任务打开并显示加载/失败态，`open_task.rs` 拆出结果映射。 |
| CHAIN-02 | 已实现·待真机复核 | `bindings/shelf_covers.rs` 支持 http(s) 封面后台下载（15s/2MiB/1 次尝试，状态码/content-type/魔数/截断校验，原子落盘 `covers/<sha256>.img`）、缓存命中回填、失败/加载中纸墨占位、关闭显示封面不请求；`CacheRepository::record_image_cache` + `CacheKind::Image` 统计清理；失败登记网络失败摘要。边界：仅书架有图片封面槽位，详情/发现/订阅暂未新增图片封面控件。 |
| CHAIN-04 | 第一优先项已实现·待真机复核 | `NetConfig.connect_timeout_ms=10_000`；`RequestOptions.proxy` 支持 http/https（socks5/5h/4 或非法地址标 Unsupported 并直连）；reqwest 启用 deflate（`Cargo.lock` 无变更）；`TransportFailure`/`NetErrorKind` 增加 `ConnectTimeout/Dns/Tls/Proxy` 与中文映射；诊断报告追加 `[最近网络失败摘要]`，维护页展示最近网络失败（最多 8 条缓冲、快照最近 3 条），订阅刷新/正文/封面失败记录源/阶段/类别/耗时。边界：zstd/multipart/WebView 挑战未实现（WebView 按 `XY-ARCH-009` 1.0 占位），socks 代理显式不支持。 |
| CHAIN-05 | 后置独立阶段 | 不纳入当前批次：涉及排版核心内容模型、分页/页帧/缓存键与渲染层，后续单独立项更新 `XY-SPEC-002/003`、`XY-DESIGN-006` 后再做。 |

## 本轮未完成（后续继续）

- CHAIN-03 完整文件工具（保存对话框/目录/多选/拖拽/Android SAF）、CHAIN-04 剩余网络兼容（WebView 挑战/zstd/multipart/socks 代理）、CHAIN-05 阅读页内嵌图片与资源规则均未纳入本轮。
- WIN-007 拖拽文件（标注“后续完善”）未接；文件读取/网络抓取当前在 Binder 回调同步执行，后续按 XY-ARCH-011 迁至后台任务并加忙态。

## 验证记录

- `cargo check --offline`（`apps/reader-desktop`）：通过，无 warning。
- `python3 tools/ui_gate.py`：`app.slint=758 行；errors=0 warnings=0`。
- `python3 tools/engine_gate.py`：`errors=0 warnings=0`（G5 迁移文件行数均未超基线）。
- `cargo fmt --check`（根与 `apps/reader-desktop`）：通过；`git diff --check`：通过；`Cargo.lock` 无变更；迁移止于 `0011`。
- WIN-009 追加验证：`cargo check --offline`（`apps/reader-desktop`，无 warning）与 `cargo check --tests --offline`（桌面单测编译校验）通过；`cargo test -p xy-reader-app --test w_source_rules --offline` 2/2 通过（规则字段保存/未知键与详情保留、请求头/并发率/标识校验）；`ui_gate.py`、`engine_gate.py` 通过；`source.rs` 710 行 ≤737、`SourcePanels.slint` 649 行（原 792/788 上限内净减）、`app.slint` 758 行。
- 未执行：Windows release 构建、Windows 真机复验、全量 `cargo test`；桌面单测二进制链接因本机内存受限未直接运行，已通过 `cargo check --tests` 校验编译，待 CI/真机或高内存主机复跑（标“待真机/待全量复核”，不关闭问题）。


## 链路第二批验证记录（2026-12-28）

- `cargo check --offline -p xy-reader-net -p xy-reader-app -p xy-reader-store -p xy-reader-model`：通过。
- `cargo check --offline --tests`（根 `xy-reader-net`/`xy-reader-app`/`xy-reader-store`/`xy-reader-model`）：通过。
- `apps/reader-desktop`：`cargo fmt --check`、`cargo check --offline`、`cargo check --offline --tests` 通过（桌面单测仅编译校验，链接因本机内存受限未运行）。
- `cargo test --offline -p xy-reader-net --test options --test challenge_retry --test feed_fetch --test feed_article`：20/20 通过；`xy-reader-net --lib` 2/2；`xy-reader-app --lib` 35/35。
- `cargo test --offline -p xy-reader-app --test q_cache_image_record --test q_cache_maintenance --test n_export_diagnostics --test w_source_rules --test d_subscription --test u_p4_dictionary_feed_host`：全部通过（含图片缓存登记/清理、诊断网络失败摘要、详情页签 `canReName` 保存与未知键保留）。
- 门禁：根与桌面 `cargo fmt --check` 通过；`python3 tools/ui_gate.py`（`app.slint=759 行，errors=0 warnings=0`）；`python3 tools/engine_gate.py`（v1.6 `errors=0 warnings=0`）；`git diff --check` 通过；`Cargo.lock` 无变更；schema 仍 v11（迁移止于 `0011`）。
- 行数拆分：`bindings/subscription/subscription_reader.rs` 从 `bindings/subscription.rs` 拆出阅读投影与后台打开任务，`composition/subscription_ports.rs` 从 `composition/bootstrap.rs` 拆出订阅端口装配，`test_support/article_content.rs` 从 `test_support/bootstrap.rs` 拆出路由装配，`tests/q_cache_image_record.rs` 从 `tests/q_cache_maintenance.rs` 拆出图片缓存测试，各存量文件回到门禁基线内。
- 未执行：Windows release 构建、Windows 真机复验、全量 `cargo test`；所有 WIN/CHAIN 项状态保持“已实现·待真机复核”，不宣称关闭。
