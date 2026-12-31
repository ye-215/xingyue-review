# build-linux-018（26f48a3）XY-PLAN-033 Part B WebView W1 核心 Linux GUI 证据

- 构建：`build-linux-018`，commit `26f48a3a5f3b8fdd233c8a3876f3cf31ef5494c9`，built_at_utc `2026-12-31T16:36:31Z`（见 `VERSION.txt`）；下载包与解压二进制 SHA-256 见 `SHA256.txt`。
- 环境：Xvfb `:99` + openbox，`XINGYUE_DATA_DIR=/tmp/xy20data`（隔离数据目录）；本地 HTTP 夹具 `127.0.0.1:8767`，启用源 2 条：`local-normal`（普通 HTTP 搜索）、`local-webview`（`search_url` 带 `webView:true`）。
- 结果：普通源检索成功 1 条并展示；`webView:true` 源在 Linux（未注入 WebView 页面执行端口）显式失败，页面提示“部分源失败：本地WebView源: 暂不支持该类型”，HTTP 夹具日志仅有 `/s?q=test`、无 `/w` 请求（未静默回退 HTTP）。
- 设置卡片：设置与维护页展示“浏览器页面辅助（WebView2）”，副标题“仅 Windows 可选组件，默认关闭……”；Linux 显示“组件未安装 / 已关闭”。点击“安装组件…”弹出红色提示“无法打开文件选择器，请稍后重试”（Linux 无系统文件选择器；记为观察项）。
- 截图：`01_build018_start_bookshelf.png`、`02_build018_search_empty.png`、`03_build018_search_webview_explicit_fail.png`、`04_build018_settings_webview_card.png`、`05_build018_settings_install_filepicker_error.png`。
