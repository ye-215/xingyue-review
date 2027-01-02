当前基线已冻结（2027-01-02，state=active）：来源为 build-win-wp4-reader-20270102a 的
Windows 10 真机默认 all 报告 report-0.1.0-20270102-165727.zip（shelf/discover/search/reader
× default/1050x660/720x520/520x480 共 16 张候选，125% 缩放）。

- 文件路径相对本目录，按 <page>/<page>-<size>.png 存放，并在 ../manifest.json 登记。
- 脚本启用基线比较，按 thresholds.pixel_diff_ratio=0.01、channel_delta=24 判断；
  超过阈值的候选图仍输出差异图与 diff-list，并记为 skip 步骤与人工确认项。
- 后续如界面有意改版，先更新候选图并重新登记 manifest，不要直接覆盖基线后宣称通过。
2027-01-02 基线更正：reader/reader-720x520.png 原冻结图截取自尺寸切换未完成重绘的旧尺寸拉伸帧
（字号与页数与相邻尺寸单调性矛盾）。截图脚本已补 500ms 重绘等待，并以
report-0.1.0-20270102-192737.zip 的 reader-720x520 候选图更正该 1 张基线；其余 15 张基线未改。
2027-01-02 520x480 口径评审结论：正式支持的最小窗口保持 720×520（app.slint
min-width:720px、min-height:520px）；520x480 低于声明的最小宽高，仅保留为强制窄屏布局
回归覆盖，不作为正式支持窗口证明；无法达到目标客户区时记 skip（min_window_clamped），不伪造截图。
