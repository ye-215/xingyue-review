# s3-render

S3 CPU 光栅后端对比：`vello_cpu 0.5` vs `tiny-skia 0.12 + swash 0.2.11`，输入为
`xy-text` 生成的 `PageScene`，输出 PNG、基准 JSON 与 PageIndex JSON。

```bash
# 在仓库根目录执行
cargo run -p s3-render --release -- --out spikes/s3-render/out
```

产物（`out/`）：

- `s3-vello-p1.png` / `s3-vello-p2.png`：vello_cpu 渲染的 2 页（1080×2400）
- `s3-tiny-skia-p1.png` / `s3-tiny-skia-p2.png`：tiny-skia + swash 渲染的同 2 页
- `s3-bench.json`：布局、光栅、20 万字内存基准
- `page-index-sample.json`：跨端一致性比对用的 PageIndex 导出

选型结论见 `docs/adr/XY-ADR-0005_排版与渲染后端_Parley与vello_cpu优先_v1.0.md`。