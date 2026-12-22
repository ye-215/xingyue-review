# ADR-0006：EPUB 解析路线——自研受控最小解析器（zip + roxmltree），不引入 ebook-rs

| 项目 | 内容 |
|---|---|
| 编号 | XY-ADR-0006 |
| 日期 | 2026-12-22 |
| 状态 | 已接受（Phase 0 / S4 结论；G1 已带条件通过，2026-12-22 台账同步） |
| 决策者 | 项目负责人 |
| 关联文档 | XY-PLAN-001 v1.1 S4；XY-SPIKE-S4；XY-ADR-0005（排版与渲染后端）；XY-DESIGN-001 §4 |

## 背景

S4 需要验证本地 TXT/EPUB 解析可行性，并对 `ebook-rs` 是否引入给出结论。样本集：TXT 20 个（UTF-8/UTF-8 BOM/UTF-16LE/BE/GB18030/Big5/无章节/100MB 大文件）、EPUB 10 个（EPUB2/3、NCX/Nav、纯文字/图文/实体/CSS、1 个非法包）、安全样本 3 个（zip 炸弹、路径穿越、XXE）。

## 备选方案

| 方案 | 优点 | 缺点 / 实测 |
|---|---|---|
| A. 引入 `ebook-rs 0.23.1` 作为 EPUB/TXT 主解析 | 纯 Rust、MIT 兼容 GPL；EPUB2/3 结构与文本 10/10；多格式覆盖广 | 同集实测：**GB18030/Big5 TXT 不可读**；TXT 只有 1 个 section、无中文章节切分；**路径穿越与 XXE 安全样本未被拦截**；rust-version 1.92 / edition 2024；覆盖 20+ 格式并带 server/mcp/FFI/CFI/LCP 等大量模块，依赖面远超 MVP |
| B. 自研受控最小解析器（`zip` + `roxmltree` + 正则分章） | 依赖小、行为可控、安全限制前置；TXT 19/19 编码与 69/69 分章全对；EPUB 9/9 + 非法 1/1 + 安全 3/3；100MB 流式索引 235.7ms | 需要自己维护 XHTML 文本抽取与兼容边界；复杂 HTML/CSS 不覆盖（本阶段不做） |
| C. 引入 `html5ever` 等完整 HTML 解析器做 XHTML 抽取 | 对非良构 HTML 更宽容 | 依赖与编译体积更大；本阶段样本用 roxmltree + 正则兜底已 9/9，不必先引入 |

## 决策

1. **不将 `ebook-rs` 作为 Phase 0/1 的主解析依赖**；保留 `spikes/s4-ebookrs-eval` 作为对照与未来多格式（MOBI/AZW3 等）评估参考。
2. **采用方案 B**：TXT 用 `encoding_rs` + 自研分章/流式索引；EPUB 用 `zip` + `roxmltree` 的最小解析器，安全限制（条目数/大小/压缩比/路径穿越/实体禁用）在解压前校验。
3. `zip` 仅启用 `deflate-miniz`（关闭默认的 bzip2/zstd/aes 等大特性集）；`roxmltree` 默认 `allow_dtd=false`，只在已拒绝 `<!ENTITY` 后对普通 DOCTYPE 放行。
4. **S4-A Android 耗时**（100MB 打开到目录 ≤3s）仍需在红米 K40 上补测；按统一验收包原则并入后续 Phase0 APK 版本，不单独发测试包。

## 理由

- **合规/安全优先**：ebook-rs 在安全样本上接受路径穿越与 XXE 包，直接依赖会把风险带入阅读器；自研限制在解压前拦截全部 3/3 样本。
- **需求匹配**：MVP 只需要 TXT（编码/分章/大文件）+ 基础 EPUB（元数据/目录/spine/正文），不需要 MOBI/CFI/LCP/语音/MCP 等重模块；ebook-rs 的 TXT 能力反而缺 GB18030/Big5 与中文章节切分。
- **可维护性与依赖面**：最小解析器代码量小、依赖少；功能边界与 S4 验收项一一对应，后续可逐步增强。

## 后果

- **正面**：依赖与供应链更可控；安全测试可回归；TXT 与 EPUB 行为按样本 manifest 自动验证（`OVERALL: PASS`）。
- **负面 / 成本**：
  - 自研部分需要长期维护兼容性边界（非良构 XHTML、冷门编码、章节正则）；
  - 不支持 DRM/LCP、字体混淆、MOBI/AZW3/FB2/PDF 等格式（本阶段不做）；
  - 大文件流式解码暂仅 UTF-8，GB18030/Big5 大文件需后续优化。
- **后续行动**：
  1. 将 S4 的 100MB TXT 索引耗时补测并入 Phase 0 真机验收包（K40，一次测完）；
  2. S5 基线中纳入 TXT/EPUB 内存与打开耗时；
  3. Phase 1 扩充章节规则、流式多编码解码与非良构 XHTML 处理，并评估 `html5ever`。

## 修订记录

| 日期 | 说明 |
|---|---|
| 2026-12-22 | 初稿并接受：基于 S4 同集实测，不引入 ebook-rs，采用自研受控最小解析器 |
