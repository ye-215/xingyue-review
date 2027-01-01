星阅 Windows 真机测试包（WP1 最小闭环）
========================================

适用：Windows 10/11 x64；不需要管理员权限、Python 或 Node。
当前版本是 WP1 最小测试包，只自动执行 startup 场景（隔离数据目录启动、等待主窗口、
正常关闭、收集日志、运行 xy-doctor、生成报告 zip）。reader / discover-shelf /
search-switch / import-source-cover / webview2 / low-memory 等场景将在 WP2/WP3 接入。

使用步骤
--------
1. 将整个压缩包解压到本地目录（不要只解压 run-win-test.cmd）。
2. 确认当前没有正在运行的星阅桌面进程（全局单实例会阻止测试启动）。
3. 双击 run-win-test.cmd，等待窗口自动关闭并出现结果摘要。
   也可在 PowerShell/CMD 中运行：
     run-win-test.cmd -Scenario startup
     run-win-test.cmd -Scenario all -Perf -Repeat 5
     run-win-test.cmd -Scenario startup -KeepData -SkipHashCheck
4. 将脚本最后打印的 report-<版本>-<时间>.zip 上传/回传即可。

默认位置与隔离
--------------
- 测试根目录：%TEMP%\xingyue-win-test-<时间戳>\
- 应用数据目录：%TEMP%\xingyue-win-test-<时间戳>\data\
  仅通过 XINGYUE_DATA_DIR 指向该目录，不读写默认 %APPDATA%\XingYueReader。
- 报告目录：%TEMP%\xingyue-win-test-<时间戳>\report\
- 结果压缩包：%TEMP%\xingyue-win-test-<时间戳>\report-<版本>-<时间>.zip
- 默认测试完成后删除 data 目录；加 -KeepData 可保留现场数据。

参数
----
-Scenario startup|all      WP1 仅支持 startup（all 当前等价于 startup）
-KeepData                  保留隔离数据目录
-NoScreenshots             保留参数（WP3 截图接入后生效）
-TimeoutSeconds <N>        等待主窗口/关闭超时，默认 60 秒
-SkipHashCheck             跳过 SHA256.txt 校验（不建议）
-Perf                      启用 startup_to_window 指标采样（1 次预热 + N 次采样）
-Repeat <N>                -Perf 时采样次数，默认 5
-ExternalCorpusDir <dir>   保留参数（WP3 外部冒烟使用，不打包真实书源）
-DurationSeconds <N>       保留参数（WP3 外部压力使用）
-Concurrency <N>           保留参数（WP3 外部压力使用）

报告内容
--------
report.json、summary.txt、system.txt、logs/xingyue.log、doctor/*.txt、versions/VERSION.txt。
报告与日志不包含书源 URL、规则正文、凭据或完整用户目录；xy-doctor 输出中的绝对路径
已替换为 <test-root>/<test-pack> 等占位符。

故障排查
--------
- 提示已有星阅进程：先手动关闭星阅，再重新运行；脚本不会结束用户已有进程。
- 哈希校验失败：重新完整解压测试包；不要修改包内文件。
- 启动失败/未出现主窗口：查看 summary.txt 与 report.json 的错误分类，再查看 logs/xingyue.log。
- 需要诊断数据：加 -KeepData 后检查隔离 data 目录；不要上传含个人路径的原始文件。
- 退出码：0 通过；1 测试失败；2 参数/场景未启用或用法错误。
