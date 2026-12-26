# 滚动模式与长章节压力测试证据（remote）

复现命令：`cargo run --release -p xy-render --example scroll_bench -- --runs 11`

```text
    Finished `release` profile [optimized] target(s) in 34.63s
     Running `target/release/examples/scroll_bench --runs 11`
scroll_bench runs=11 tile_h=512 dpr=1.25 viewport=720x900
layout chars=5000 lines=451 items=451 height=36826.8 max_scroll=35926.8 p50=1.765ms p90=1.794ms min=1.749 max=1.813
viewport_scene p50=0.0019ms p90=0.0021ms max=0.0030ms (min=0.0018)
anchor_lookup p50=0.00034ms p90=0.00037ms max=0.00040ms (min=0.0003)
layout chars=10000 lines=901 items=901 height=73236.8 max_scroll=72336.8 p50=3.492ms p90=3.514ms min=3.460 max=3.599
viewport_scene p50=0.0022ms p90=0.0025ms max=0.0027ms (min=0.0020)
anchor_lookup p50=0.00059ms p90=0.00061ms max=0.00061ms (min=0.0006)
tile_render_cold count=12 p50=1.257ms p90=1.349ms min=0.769 max=1.393
first_tile cold=1.139ms pixels=900x640 bytes=2304000
first_cache_hit per=0.00012ms cached=900x640 bytes_used=27648000
scroll_sim steps=4521 tile_misses=144 p50=0.013ms p90=0.015ms min=0.007 max=1.382 >16.7ms=0 cache_entries=21 cache_bytes=48384000
memory rss=104.9MiB hwm=104.9MiB cache_limit=48MiB
```

说明：原始编译输出含 502 重试与约 100 个 crate 的编译日志，已精简；以上为完整基准运行输出。
