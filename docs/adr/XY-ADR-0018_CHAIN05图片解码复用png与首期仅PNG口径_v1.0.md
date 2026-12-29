# ADR-0018：CHAIN-05 图片解码复用 `png` crate 与首期仅 PNG 口径

| 项目 | 内容 |
|---|---|
| 编号 | XY-ADR-0018 |
| 日期 | 2026-12-29 |
| 状态 | 已接受（实现口径记录，待用户复核） |
| 决策者 | 项目负责人 |
| 关联文档 | `XY-PLAN-024`、`XY-IMPL-066`、`XY-SPEC-002`、`XY-SPEC-003`、`XY-DESIGN-006` |
| 参考实现 | `crates/xy-reader-render/src/image_decode.rs`、`apps/reader-desktop/src/composition/image_assets.rs` |

## 背景

`XY-PLAN-024` 要求首期不新增第三方 crate 依赖（确需新增需单独获批并写 ADR），图片格式限 JPEG/PNG/WebP。实现阶段需要 PNG 解码能力；核查发现 `png 0.18.1` 早已由既有依赖 `vello_cpu` 锁定在根 `Cargo.lock` 与 `apps/reader-desktop/Cargo.lock`，本仓只是给 `xy-reader-render` 增加一条指向该已锁定版本的直接依赖边，未下载或引入新的 crate 包。

同时当前仓库内没有可用于 JPEG/WebP 的现成解码入口（既有内嵌解码能力未暴露为渲染层可用 API），完整多格式支持会引入新的解码依赖或较大桥接改造。

## 决策

1. `xy-reader-render` 直接依赖已锁定的 `png = "0.18"`（实际锁定 `png 0.18.1`），仅用于 PNG 解码；根 `Cargo.lock` 与 `apps/reader-desktop/Cargo.lock` 各只增加 `xy-reader-render -> png` 一条依赖边，不增加新包。
2. 首期实际仅解码 PNG（含灰度/RGB/RGBA/灰度+Alpha，不支持索引色）；JPEG/WebP 或其他格式在下载/解码阶段返回 `UnsupportedFormat`，阅读页保留纸墨占位并显示中文提示，不伪造图片、不阻塞正文与翻页。
3. 解码限额按实现固定：文件 ≤1.5 MiB（data URL ≤2 MiB）、边长 ≤8192、像素总数 ≤16,000,000；超限统一 `TooLarge`/解码错误中文提示。
4. 该口径对 `XY-PLAN-024` “格式仅 JPEG/PNG/WebP、8 MiB/4096²”的差异显式记录在 `XY-IMPL-066` 与证据文件；后续补齐 JPEG/WebP 需再评估依赖并更新 ADR。

## 后果

- 正面：不引入新 crate 包即可让 PNG 正文图片端到端显示；缓存键含内容哈希，失败不阻塞。
- 负面/成本：常见 JPEG/WebP 站点正文图首期仍显示占位，用户体验弱于计划目标；如用户要求完整三格式需新增解码依赖/桥接方案并重新确认。
- 后续：按用户反馈决定是否引入 JPEG/WebP 解码；真机图片渲染与滚动模式需在 Windows 实机复核。

## 修订记录

| 日期 | 说明 |
|---|---|
| 2026-12-29 | 新建：记录复用已锁定 `png` crate、首期仅 PNG 与限额差异 |
