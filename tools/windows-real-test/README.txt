星阅 Windows 真机测试包（XY-PLAN-038 WP2–WP4）
================================================

适用：Windows 10/11 x64；不需要管理员权限、Python 或 Node。
脚本逐场景调用桌面程序内置自测入口：
  xingyue-reader-desktop.exe --self-test <scenario> --report-dir <dir> --data-dir <dir> [--perf]
每个场景使用独立数据目录与独立报告子目录；脚本以应用 report.json 为主、logs/xingyue.log
检查点为辅，二者不一致按失败处理。默认 all 顺序执行：
startup → reader → discover-shelf → search-switch → import-source-cover → webview2 → low-memory。

WP3 起本包内置本地 HTTP 夹具（PowerShell 内置 TcpListener，仅监听 127.0.0.1 随机端口，
不依赖 Python/Node/管理员权限）：
- search-switch：导入本地测试书源，执行搜索、换源候选/确认，以及暂停/继续/停止路径；
  -Perf 时采集 search_first_result / switch_round（单样本由脚本汇总 P50/P95）。
- import-source-cover：导入本地测试书源，下载本地 1x1 PNG 封面并登记图片缓存。
- webview2：加载本地 HTML/JS 页面并通过 browser-assist sidecar 校验 JS 回传；
  WebView2 Runtime 缺失时明确 skip，不伪造结果。
- external-smoke / external-stress：不在默认 all 中，必须显式指定 -ExternalCorpusDir；
  真实 corpus 不打进本包、不提交仓库，报告中的 corpus 路径脱敏为 <external-corpus>。
  失败只按类别记录为 skip 步骤，不因站点/网络失败阻断本地验收，也不宣称阈值达标。
- 截图：默认在本地可执行图形桌面采集窗口截图候选（report/screenshots/），记录窗口尺寸、
  主题与字号缩放；包内已冻结 16 张基线图（shelf/discover/search/reader × 4 尺寸，state=active），
  按 baseline/manifest.json 的 pixel_diff_ratio=0.01、channel_delta=24 自动比较并输出 diff-list。
  -NoScreenshots 可关闭；无桌面/最小化/无法达到目标尺寸/截图失败只记 skip。
  正式支持的最小窗口为 720×520（app.slint min-width:720px、min-height:520px）；
  520x480 低于声明的最小宽高，仅保留为强制窄屏布局回归覆盖，不作为正式支持窗口证明；
  125% DPI 感知下实测可采到 520x480 客户区，无法达到目标尺寸时记 min_window_clamped skip，不伪造截图。
- reader 窗口补验：启用截图采集且场景为 all 或 reader 时，以内部参数
  --self-test reader --window 打开示例书进入阅读页，采集 reader 候选图，并在报告中记录
  reader-ui/window_created、reader_window_open、reader_chrome_restore（隐藏/恢复页眉页脚）、
  reader_viewport_720x520、reader_viewport_640x480 与 process_exit 步骤；任一步失败则整体失败。
  -NoScreenshots 时不执行该窗口补验（此时 reader 场景仍按原 headless 路径运行）。
- discover-shelf 窗口补验：启用截图采集且场景为 all 或 discover-shelf 时，截图阶段先以内部参数
  --self-test discover-shelf --window 在独立数据/报告目录运行可见窗口交互驱动：经既有 UI 回调选择
  示例夹具源并加载 3 本书，验证发现页书单列表→卡片→列表与书架卡片→列表→卡片的视图状态、列数、
  行模型重分行、书籍数量与路由；步骤以 discover-shelf-ui/*（含 process_exit）汇总到 report.json，
  任一步失败则整体失败。该独立进程不改变 discover 页面基线候选截图的采集状态。
  -NoScreenshots 时不执行该窗口补验（此时 discover-shelf 仍按原 headless 场景运行）。
- 搜索页结果窗口补验：启用截图采集且场景为 all 或 search-switch 时，截图阶段在原页面候选之后
  以内部参数 --self-test search-results --window 在独立数据/报告目录运行可见窗口：导入本地 HTTP
  夹具书源并经既有 SearchUi 回调搜索“星阅”，等待结果收敛后断言搜索路由/查询词、结果状态与首条
  夹具结果，并读取运行时 Theme.search-result-row-height（78px）校验 ListView 固定行高；步骤以
  search-results-ui/*（含 process_exit）汇总到 report.json，任一步失败则整体失败。通过后采集一张
  带真实搜索结果的专属候选图 screenshots/candidates/search-results/search-results-default.png；
  该新页面不在冻结基线清单内，diff-list 记为 baseline_missing，不修改既有 16 张 active 基线，
  原 search 页面壳 4 张候选仍按原方式采集并比较。
  -NoScreenshots 时不执行搜索窗口补验，也不采集搜索结果专属候选图。

使用步骤
--------
1. 将整个压缩包解压到本地目录（不要只解压 run-win-test.cmd）。
2. 确认当前没有正在运行的星阅桌面进程（全局单实例会阻止测试启动）。
3. 双击 run-win-test.cmd，等待各场景自动完成并出现结果摘要。
   也可在 PowerShell/CMD 中运行：
     run-win-test.cmd -Scenario startup
     run-win-test.cmd -Scenario all
     run-win-test.cmd -Scenario all -Perf -Repeat 5
     run-win-test.cmd -Scenario webview2
     run-win-test.cmd -Scenario reader -KeepData -SkipHashCheck
     run-win-test.cmd -Scenario external-smoke -ExternalCorpusDir D:\my-corpus
     run-win-test.cmd -Scenario external-stress -ExternalCorpusDir D:\my-corpus -DurationSeconds 30 -Concurrency 4
4. 将脚本最后打印的 report-<版本>-<时间>.zip 上传/回传即可。
   startup 与截图采集（含 reader/discover-shelf/search-results 窗口补验）会短暂显示主窗口并自动关闭；其余场景可不显示窗口，属正常现象。

默认位置与隔离
--------------
- 测试根目录：%TEMP%\xingyue-win-test-<时间戳>\
- 应用数据目录：%TEMP%\xingyue-win-test-<时间戳>\data\<scenario>\
  通过 --data-dir 与 XINGYUE_DATA_DIR 指向隔离目录，不读写默认 %APPDATA%\XingYueReader。
- 报告目录：%TEMP%\xingyue-win-test-<时间戳>\report\
  场景原始报告：report\scenarios\<scenario>\report.json 与 logs\xingyue.log
  夹具信息：report\fixture.txt；截图：report\screenshots\manifest.json、diff-list.json、
  candidates\<page>\*.png 与差异图 diffs\<page>\*.diff.png（基线比较已启用）
- 结果压缩包：%TEMP%\xingyue-win-test-<时间戳>\report-<版本>-<时间>.zip
- 默认测试完成后删除隔离 data 与 screenshot-data 目录；加 -KeepData 可保留数据现场。

参数
----
-Scenario all|startup|reader|discover-shelf|search-switch|import-source-cover|webview2|low-memory|external-smoke|external-stress
                           默认 all（不含 external-*）
-KeepData                  保留隔离数据目录
-NoScreenshots             关闭窗口截图采集（报告记录 skipped_by_flag）
-TimeoutSeconds <N>        单个场景进程超时，默认 60 秒（external-smoke 最少 120 秒；
                           external-stress 最少 DurationSeconds+90 秒）
-SkipHashCheck             跳过 SHA256.txt 校验（不建议）
-Perf                      每个场景 1 次预热 + N 次采样，汇总 metrics 的 samples/P50/P95
-Repeat <N>                -Perf 时每场景采样次数，默认 5
-ExternalCorpusDir <dir>   external-* 必填：本地真实书源 corpus 目录（不打包、不提交）
-DurationSeconds <N>       external-stress 持续秒数，默认 30，范围 1..3600
-Concurrency <N>           external-stress 导入源数量上限，默认 4，范围 1..64
                           （实际网络并发仍受引擎每 host 并发限制）

应用退出码（自测模式）
----------------------
0 通过；1 场景/启动失败或报告写入失败；2 参数错误（未知场景、缺少 --report-dir、
external-* 缺少有效 -ExternalCorpusDir 等）。
skip 场景或步骤不使整体失败；全部场景 skip 时整体为 skip（退出码 0）。

报告内容
--------
report.json、summary.txt、system.txt、fixture.txt、scenarios/<scenario>/report.json、
scenarios/<scenario>/logs/xingyue.log、doctor/*.txt、versions/VERSION.txt；
启用截图时包含 screenshots/manifest.json、screenshots/diff-list.json 与候选/差异图。
report.json 顶层包含 fixture_port、external_parameters（脱敏）、screenshots 摘要。
报告与日志不包含书源 URL、规则正文、凭据或完整用户目录；路径已替换为
<test-root>/<data-dir>/<report-dir>/<test-pack> 等占位符。

已知边界（WP3/WP4 后续）
-----------------------
- reader 窗口补验依赖截图采集阶段；使用 -NoScreenshots 时不会执行 reader 窗口断言与 reader 候选图采集。
- discover-shelf 窗口补验同样依赖截图采集阶段；使用 -NoScreenshots 时不会执行其可见窗口交互断言（仍执行 headless discover-shelf 场景）。
- 搜索页结果窗口补验（search-results-ui/* 与专属候选图）同样依赖截图采集阶段；使用 -NoScreenshots 时不执行，search 页面壳基线候选仍按原方式采集。
- 520x480 口径评审结论：正式支持的最小窗口保持 720×520（app.slint min-width:720px、min-height:520px）；520x480 仅作强制窄屏布局回归覆盖，不作为正式支持窗口证明；无法达到目标客户区时记 skip（min_window_clamped），不伪造截图。
- 高 DPI 125%/150% 视觉、系统字体回退观感、超阈值差异图人工确认与真实外网登录/验证码列在 manual_items。

故障排查
--------
- 提示已有星阅进程：先手动关闭星阅，再重新运行；脚本不会结束用户已有进程。
- 哈希校验失败：重新完整解压测试包；不要修改包内文件。
- 场景失败：查看 report.json 的 failure_category、各 scenario 的 report.json 与 logs/xingyue.log
  中的 [test] scenario=... step=... result=... 检查点；需要现场可加 -KeepData。
- 退出码：0 通过/跳过；1 测试失败；2 参数/用法错误。
