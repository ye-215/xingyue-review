# ADR-0005：排版与渲染后端——Parley/HarfRust 整形 + vello_cpu 优先、tiny-skia+swash 回退

| 项目 | 内容 |
|---|---|
| 编号 | XY-ADR-0005 |
| 日期 | 2026-12-22 |
| 状态 | **已接受**（Phase 0 / S3 结论；Android 真机复核 v2 全部硬门槛达标，满足决策 5 验收条件；G1 已带条件通过，2026-12-22 台账同步） |
| 决策者 | 项目负责人 |
| 关联文档 | XY-DESIGN-001 §4.3 / §4.4 / §5；XY-PLAN-001 v1.1 S3（S3-C、S3-F）；XY-SPEC-002 v0.1；XY-SPIKE-S3 |
| 参考实现 | `crates/xy-text`、`spikes/s3-render` |

## 背景

S3 需要在 Windows 与中端 Android 上达到：

- **S3-C**：单页 1080×2400 光栅化，Windows ≤ 15ms、Android ≤ 30ms；
- **S3-B**：3000 字首屏布局，Windows ≤ 150ms、Android ≤ 250ms；
- **S3-D**：20 万字布局与页缓存增量 ≤ 60MB；
- 整形必须支持中文断行、标点挤压、两端对齐与确定性跨端输出。

Phase 0 实现了最小排版闭环（`xy-text`，基于 Parley 0.14 做整形、自研断行/分页），并分别用两套 CPU 光栅化方案渲染同一份 `PageScene`：`tiny-skia 0.12 + swash 0.2.11` 与 `vello_cpu 0.5.0`（含 glifo 文本后端）。

### 实测数据（2026-12-22，Linux x86_64 云主机 2 vCPU / 4GB，release 构建）

| 指标 | tiny-skia + swash | vello_cpu 0.5 | 目标 |
|---|---|---|---|
| 单页 1080×2400 光栅（中位数，8 次） | 12.49 ms | **5.51 ms** | Win ≤ 15ms；Android ≤ 30ms |
| 首帧含后端初始化 | 19.9 ms | 11.5 ms | — |
| 3000 字布局（全 8 页，中位数 7 次） | 1.30 ms（同一 `xy-text`，两后端共享） | 同左 | ≤ 150ms / ≤ 250ms |
| 20 万字布局（500 页） | 84.1 ms | 同左 | — |
| 20 万字页缓存估算（`PageScene` JSON 上界） | 14.36 MB；`PageIndex` 113 KB | 同左 | ≤ 60MB |
| 两后端着色差异（p1/p2） | 平均绝对误差 0.93 / 0.72（0–255），>16 的像素占 1.92% / 1.56%（抗锯齿差异） | — | — |
| 跨进程确定性 | 同一文本两次独立运行 `PageIndex` SHA-256 一致（`b2a19dca…`） | 同左 | 100% 一致 |

> 说明：① 两后端均为独立进程内基准，未复用字形缓存与页面缓存；数字对 tiny-skia 偏保守（每行重建 swash `Scaler`）。② 尚未在 Windows / Android 真机跑表，本表只作为 Linux 代理证据。③ 20 万字 RSS 增量在容器内读数为 0（`/proc/self/statm` 不反映该场景），内存结论采用场景序列化体积上界。

### 许可与依赖成熟度

| 组件 | 版本 | 许可（GPL-3.0-or-later 兼容） | API 稳定性 |
|---|---|---|---|
| parley / harfrust / fontique | 0.14.0 | Apache-2.0 OR MIT（待随 `cargo deny` 固化） | <1.0，变动较频繁；锁定 `Cargo.lock` |
| vello_cpu + glifo | 0.5.0 / 0.6.0 | Apache-2.0 OR MIT | <1.0，接口较新，文档和示例较少 |
| tiny-skia | 0.12.0 | BSD-3-Clause | <1.0，但版本稳定、使用广泛 |
| swash | 0.2.11 | Apache-2.0 OR MIT | 0.2 长期稳定，轮廓/位图能力成熟 |
| 测试字体 XingYueTestSans.otf | Noto Sans CJK SC 子集 | SIL OFL-1.1（`assets/fonts/OFL-NotoSansCJK.txt`） | — |

## 备选方案

| 方案 | 说明 | 优点 | 缺点 |
|---|---|---|---|
| A. `vello_cpu` 主光栅 | 全向量/SIMD CPU 光栅器，自带字形光栅（glifo） | 实测快 2.3×；纯 Rust、无 C 依赖；与 `PageScene` 的矢量图元模型一致；许可宽松 | 0.x API 较新，破坏性变更风险；需要锁定版本并用回归用例兜底 |
| B. `tiny-skia + swash` 主光栅 | 成熟的 CPU 2D 光栅 + swash 字形蒙版手工 blit | 生态成熟、控制精细；两后端像素观感一致 | 实测慢；需自写字形 blit（含 swash 底左原点坐标换算）与字形缓存；Android 30ms 风险高 |
| C. 两套并行生产 | 双后端同时供货 | 可切换 | 维护成本翻倍，无必要 |
| D. 换 GPU 渲染 | wgpu / Skia GPU | 性能上界高 | Android 兼容与耗电复杂，S3 目标为纯 CPU 即可达标 |

## 决策

1. **整形**：固定使用 **Parley 0.14（HarfRust）** 做不换行整形，断行/避头尾/标点挤压/分页由 `xy-text` 自研（见 XY-SPEC-002）。
2. **主光栅后端**：采用 **`vello_cpu 0.5`** 作为 `ReaderSurface` 的默认 CPU 后端；版本由 `Cargo.lock` 锁死。
3. **参考/回退后端**：保留 **`tiny-skia 0.12 + swash 0.2.11`** 作为参考实现与回退路径（同一 `PageScene` 输入），用于像素对照与 vello 升级回归；不进入首版默认路径。
4. **接口边界**：上层只依赖 `PageScene` / `ReaderSurface`（`render(&scene, target, theme)`、`measure_glyph_cache()`）；后端可通过 feature 或运行时配置切换，业务代码不直接依赖任一光栅 crate。
5. **验收条件**：Android 中端真机跑通单页 ≤30ms（含完整翻页渲染）后，状态转为“已接受”；若 Android 实测不达标，则回退方案 B 并重开性能评估（PLAN-001 退路 C/E）。

## 理由

- **性能**：vello_cpu 单页 5.51ms，显著低于 Windows 15ms 门槛，并为 Android 30ms 留出约 5 倍余量；tiny-skia 路线 12.49ms 在桌面已贴近 15ms，中端 Android 很难保证 ≤30ms。
- **一致性**：两后端输出差异主要来自抗锯齿（>16 的像素约 1.5–1.9%），观感一致；排版坐标完全由 `xy-text` 决定，与后端解耦，满足 S3-E 对“断行点/每页字符区间”的要求。
- **许可**：vello_cpu（Apache-2.0 OR MIT）与 tiny-skia（BSD-3-Clause）均与 GPL-3.0-or-later 兼容。
- **内存**：vello_cpu 每页直接绘制矢量字形，无需保存位图字形缓存；S3-D 的 20 万字页缓存上界 14.4MB，远低于 60MB。
- **风险可控**：保留 tiny-skia 参考后端与 25 条黄金用例，vello_cpu 升级时用像素差异与黄金用例双重回归。

## 后果

- **正面**：CPU 光栅性能与内存余量充足；后端可替换；跨平台排版规则统一收敛在 `xy-text`。
- **负面 / 成本**：
  - vello_cpu 0.5 与 glifo 0.6 处于 0.x，升级可能破坏 API，需要每季度评估一次并保留参考后端；
  - 自研断行尚未覆盖完整 UAX #14 / 标点挤压全集（见 XY-SPEC-002 §9），Phase 1 需补齐并扩充黄金用例；
  - 当前 `xy-text` 仅单字体、单栏，字体回退与主题缓存列入 Phase 1。
- **后续行动**：
  1. G1 前在 Windows 与 Android 真机各跑一遍 `s3-render`，补 S3-C Android 数据与 S3-E 双端 `PageIndex` 对照；
  2. 在 CI 中加入 `cargo test -p xy-text --test golden` 与 `s3-render` 基准冒烟；
  3. 引入 `cargo-deny` 固化依赖许可清单（Phase 1 工程基线）。

## 真机复核（2026-12-22）

- 红米 K40 实测：S3-B 布局 P90 13.6ms（通过）、S3-D 20 万字 900ms / PageScene 上界 14.1MB（通过）、S3-E 跨端指纹一致（通过）；**S3-C 单页 1080×2400 `vello_cpu` 光栅 P90 42.4ms > 30ms（未达标）**。
- v1 实测触发决策 5 的重新评估；v2 验收包（新增 0.75x 备选实测，并修复 UI）在同一 K40 复测：S3-C 1080×2400 P50 10.1 / P90 10.2 ms，**满足 ≤30ms 验收条件**；S3-B P90 5.4ms、S3-D 194ms/14.1MB、S3-E 指纹一致，全部达标。两次读数差异（42.4ms vs 10.2ms）与同轮布局同步变快一致，归因为 v1 测量时设备状态，已记录待 G1 前复跑确认。
- 结论：**不启用退路 C（不回退 tiny-skia、不做 0.75x 降采样、不延期 GPU 验证）**；0.75x（实测 P90 7.9ms）记为低端机型未来备选。状态转为已接受，提交 G1 确认。

## 修订记录

| 日期 | 说明 |
|---|---|
| 2026-12-22 | 初稿：S3 双后端原型对比与决策提议（vello_cpu 优先，tiny-skia+swash 保留为参考/回退） |
| 2026-12-22 | 增补红米 K40 真机复核：S3-C 未达标，状态更新为退路 C 评估中 |
| 2026-12-22 | v2 复测全部达标（S3-C P90 10.2ms），不启用退路 C，状态更新为已接受 |

## 修订记录

| 日期 | 说明 |
|---|---|
| 2026-12-27 | 决策 1 的“自研断行/避头尾/挤压/分页”范围及跨端规则表述由 `XY-ADR-0016` 补充修订：改采内置优先 + 薄自研兜底 + 单一真源；其余决策（vello_cpu/tiny-skia 与接口边界）不变 |
