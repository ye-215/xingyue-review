星阅 Windows 真机测试包（WP2 应用自测入口）
==========================================

适用：Windows 10/11 x64；不需要管理员权限、Python 或 Node。
WP2 起脚本逐场景调用桌面程序内置自测入口：
  xingyue-reader-desktop.exe --self-test <scenario> --report-dir <dir> --data-dir <dir> [--perf]
每个场景使用独立数据目录与独立报告子目录；脚本以应用 report.json 为主、logs/xingyue.log
检查点为辅，二者不一致按失败处理。默认 all 顺序执行：
startup → reader → discover-shelf → search-switch → import-source-cover → webview2 → low-memory。
其中 webview2 在 WP2 仅保留跳过占位（本地页面夹具在 WP3 接入），其余场景已可无人值守运行。
search-switch 在 WP2 仅验证无在线书源下的搜索收敛与换源候选空态；真实本地 HTTP 夹具搜索/换源
及首结果/换源轮次耗时在 WP3 接入（-Perf 时对应指标记 N/A，不伪造）。

使用步骤
--------
1. 将整个压缩包解压到本地目录（不要只解压 run-win-test.cmd）。
2. 确认当前没有正在运行的星阅桌面进程（全局单实例会阻止测试启动）。
3. 双击 run-win-test.cmd，等待各场景自动完成并出现结果摘要。
   也可在 PowerShell/CMD 中运行：
     run-win-test.cmd -Scenario startup
     run-win-test.cmd -Scenario all
     run-win-test.cmd -Scenario all -Perf -Repeat 5
     run-win-test.cmd -Scenario reader -KeepData -SkipHashCheck
4. 将脚本最后打印的 report-<版本>-<时间>.zip 上传/回传即可。
   startup 场景会短暂显示主窗口后自动关闭；其余场景可不显示窗口，属正常现象。

默认位置与隔离
--------------
- 测试根目录：%TEMP%\xingyue-win-test-<时间戳>\
- 应用数据目录：%TEMP%\xingyue-win-test-<时间戳>\data\<scenario>\
  通过 --data-dir 与 XINGYUE_DATA_DIR 指向隔离目录，不读写默认 %APPDATA%\XingYueReader。
- 报告目录：%TEMP%\xingyue-win-test-<时间戳>\report\
  场景原始报告：report\scenarios\<scenario>\report.json 与 logs\xingyue.log
- 结果压缩包：%TEMP%\xingyue-win-test-<时间戳>\report-<版本>-<时间>.zip
- 默认测试完成后删除隔离 data 目录；加 -KeepData 可保留现场数据。

参数
----
-Scenario all|startup|reader|discover-shelf|search-switch|import-source-cover|webview2|low-memory
                           默认 all；external-* 暂未启用
-KeepData                  保留隔离数据目录
-NoScreenshots             保留参数（WP3 截图接入后生效）
-TimeoutSeconds <N>        单个场景进程超时，默认 60 秒
-SkipHashCheck             跳过 SHA256.txt 校验（不建议）
-Perf                      每个场景 1 次预热 + N 次采样，汇总 metrics 的 samples/P50/P95
-Repeat <N>                -Perf 时每场景采样次数，默认 5
-ExternalCorpusDir <dir>   保留参数（WP3 外部冒烟使用，不打包真实书源）
-DurationSeconds <N>       保留参数（WP3 外部压力使用）
-Concurrency <N>           保留参数（WP3 外部压力使用）

应用退出码（自测模式）
----------------------
0 通过；1 场景/启动失败或报告写入失败；2 自测参数错误（未知场景、缺少 --report-dir 等）。
skip 场景（如 WP2 webview2 占位）不使整体失败。

报告内容
--------
report.json、summary.txt、system.txt、scenarios/<scenario>/report.json、
scenarios/<scenario>/logs/xingyue.log、doctor/*.txt、versions/VERSION.txt。
报告与日志不包含书源 URL、规则正文、凭据或完整用户目录；路径已替换为
<test-root>/<data-dir>/<report-dir>/<test-pack> 等占位符。

故障排查
--------
- 提示已有星阅进程：先手动关闭星阅，再重新运行；脚本不会结束用户已有进程。
- 哈希校验失败：重新完整解压测试包；不要修改包内文件。
- 场景失败：查看 report.json 的 failure_category、各 scenario 的 report.json 与 logs/xingyue.log
  中的 [test] scenario=... step=... result=... 检查点；需要现场可加 -KeepData。
- 退出码：0 通过/跳过；1 测试失败；2 参数/场景未启用或用法错误。
