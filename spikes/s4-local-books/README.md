# S4 本地书解析原型（spike）

- 样本生成：`python3 spikes/s4-local-books/scripts/gen_samples.py`（生成 `assets/testdata/` 下 TXT 20 个、EPUB 10 个 + 3 个安全样本与 `manifest.json`；100MB 大文件不入库，由脚本重建）
- 运行验证：`cargo run -p s4-local-books --release -- .`（输出摘要并写 `spikes/s4-local-books/out/s4-report.json`，全部达标退出码 0）
- 调试单本 EPUB：`cargo run -p s4-local-books --release --bin dump -- <path.epub>`
- ebook-rs 对照：`cd spikes/s4-ebookrs-eval && cargo run --release -- ../..`（独立工程，默认特性关闭，输出 `out.json`）
