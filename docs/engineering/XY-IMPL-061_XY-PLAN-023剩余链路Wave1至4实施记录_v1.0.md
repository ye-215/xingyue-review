# XY-IMPL-061：XY-PLAN-023 剩余链路 Wave 1–4 实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-061 |
| 日期 | 2026-12-29 |
| 关联方案 | `XY-PLAN-023` §6.1–§6.4、§7–§10、§13 |
| 状态 | Wave 1–4 已实现·待真机复核（历史记录）；Wave 5 与 CHAIN-05 后续已实现，当前状态见 `XY-IMPL-062`～`066` |
| 后续状态 | 本记录冻结于 Wave 1–4 完成时；“未实施”中的 Wave 5B/5C/5D 与 CHAIN-05 已由后续提交落地（`XY-IMPL-062/063/064/065/066`、`XY-ADR-0017/0018`），均标“已实现·待真机复核”；本记录历史结论保留不改写 |
| 证据 | `docs/test/evidence/remaining-chains-20261229/verification.md`；`docs/plan/spike-reports/S-DnD-07.md`；`S-WV-01.md`；`docs/design/XY-ARCH-012_平台文件端口与Android_SAF契约_v1.0.md` |

## 1. 交付范围

- **Wave 1（WIN-007）**：书源导入后台读取/抓取/解析写入、忙态/取消/独立 `source_import` 代次；新增 `SourceImportDialog.slint`；本地 TXT 导入页接平台选择器；拖拽本轮不实现并注记。
- **Wave 2（CHAIN-02）**：新增共享 `CoverArt.slint` 与 `bindings/cover_surface.rs`；书架/发现书单/详情/订阅列表网格详情舞台接入图片封面与纸墨占位；清理图片缓存同步失效内存封面，内存缓存上限 128 且保留磁盘缓存。
- **Wave 3（CHAIN-03）**：`xy-reader-platform::files` 完整端口（多选/单选/保存/目录/受限二进制/原子写）与桌面平台对话框实现；Android SAF 仅返回显式 Unsupported 并落契约文档；3 项 `files_tests`。
- **Wave 4（CHAIN-04）**：`NetworkSettings/ProxyMode` 模型与 `network.settings` 持久化；App 层 Load/Save usecase 与 `NetworkSettingsFeature`；`xy-reader-net::ProxyHandle/ProxyPolicy` 共享代理及按代次切换；桌面壳所有生产 fetcher 注入同一 handle；维护页 `NetworkSettingsCard.slint` 与绑定。
- **未实施**：Wave 5A multipart、5B zstd、5C socks、5D WebView 挑战（未改 `Cargo.lock`/未新增依赖，维持显式 Unsupported/降级）；CHAIN-05 阅读页内嵌图片与资源规则（独立阶段）。

## 2. 关键边界与文件

- 新增 UI：`ui/components/{SourceImportDialog,CoverArt,NetworkSettingsCard,CacheKindRow}.slint`；`app.slint` 保持 759 行。
- 新增绑定/装配：`bindings/{source_import,explore_cover,cover_surface,network_settings}.rs`、`composition/network_bootstrap.rs`。
- 新增模型/存储/网络/平台：`xy-reader-model/src/settings/network_settings.rs`、`xy-reader-net/src/proxy.rs` + `tests/proxy_settings.rs`、`xy-reader-platform/src/files_dialogs.rs` + `files/files_tests.rs`、`xy-reader-app/src/settings/usecases/{load,save}_network_settings.rs`、`features/settings/network.rs`。
- 约束：不新增依赖/不改 `Cargo.lock`；schema v11 不变（迁移止于 0011）；新 `.rs` 文件 ≤400 行；存量迁移文件行数不增长（`bootstrap.rs=748` 基线、`source_import.rs=394`）；`app.slint=759≤760`；bindings 不使用 `let _ =`；UI 无硬编码颜色/字号。

## 3. 验证结论
- `cargo check -p xy-reader-net -p xy-reader-store -p xy-reader-app --offline --tests` 通过。
- `cargo test -p xy-reader-net -p xy-reader-platform --offline` 全通过；`network_settings` 模型 3/3、商店 1/1；`proxy_settings` 4/4；`files_tests` 3/3。
- 桌面壳 `cargo fmt --check` + `cargo check --offline --tests` 通过（仅既有测试 unused 警告）。
- `ui_gate.py` 0/0；`engine_gate.py` v1.6 0/0；`git diff --check` 通过；`Cargo.lock` 无 diff。
- 未执行：Windows release 构建/真机复验、桌面可执行单测链接、全量 `cargo test`。

## 4. 待用户确认
- Wave 5 依赖范围（zstd/socks/WebView 与 `Cargo.lock` 变更）逐项批准。
- 备份/诊断“另存为”入口是否接入（可选）。
