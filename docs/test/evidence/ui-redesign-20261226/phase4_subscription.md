# Phase 4 订阅完整流程实测证据（2026-12-26）

- 环境：`vm`，Xvfb `:101` 1920×1080，窗口 1280×800/880×640/720×520，fixture 数据目录 `/home/user/ui-p4-final-data`，`XINGYUE_SLICE_SEED_SUBSCRIPTION_DEMO=1`。
- 主流程（已通过既有构建与首轮截图验证）：
  - 1280×800 订阅双栏初始（全部 3/未读 8/失败 1）→ 加载更多 4→8 条，右侧滚动条出现、源名/分类/视图切换固定。
  - 视频详情 → 视频舞台（760px 上限，底部按钮完整）；音频详情 → 歌曲舞台；漫画详情 → 漫画舞台（第三分镜不超宽）；图片详情 → 图片查看舞台。
  - 逐级返回列表保留 limit（8 条）与源筛选/分类；文章资源详情与文章舞台分页/已读（此前构建截图 `/tmp/ui-p4-shots/stage-article.png`，已归档到 `phase4-subscription/`）。
  - 880×640：双栏并回；舞台不溢出。
  - 720×520：路由 6 资源列表 → 返回路由 5 源列表；失败源空态显示「这个分类下暂无资源 / 切换其他分类，或稍后刷新订阅。」。
- 归档截图：`phase4-subscription/`（sub-1280x800-initial.png、sub-1280x800-loaded.png、sub-1280x800-all-loaded.png、resource-detail-video.png、stage-video.png、resource-detail-audio.png、stage-audio.png、stage-comic.png、resource-detail-image.png、stage-image.png、stage-image-880x640.png、sub-880x640.png、resources-720x520.png、sources-720x520.png）。
- 最终复编复验：`taskset -c 0 cargo build -j 1` 成功（3m03s）；`ui_gate` 通过（`app.slint=720`）；`cargo test` 23 passed / 0 failed / 2 ignored。已补 `refresh-failed-1280x800.png`、`refresh-failed-720x520.png`（提示条 34px 单行省略不拉伸）、`resource-detail-article.png`、`stage-article.png`；证据目录共 18 张。
- 门禁/测试记录：`ui_gate.py`：`app.slint=720 行；errors=0 warnings=0`；上一次完整构建对应 `cargo test --manifest-path apps/reader-slice/Cargo.toml` 23 passed / 0 failed / 2 ignored。
