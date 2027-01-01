Windows 真机测试夹具目录（WP3）
------------------------------
sources/   本地测试书源模板：fixture-source.json（单源）与 fixture-pause-sources.json（33 个慢源）
books/     1x1 PNG 封面夹具 cover.png
webview2/  本地 HTML/JS 页面，用于验证 browser-assist/WebView2 本地桥
fonts/     字体与 OFL 许可证夹具（仅本地 HTTP 端点）
expected/  场景/计数期望配置（scenarios.json）

所有夹具仅由 scripts/fixture-server.ps1 在 127.0.0.1 随机端口提供，不访问外网。
真实第三方书源 corpus 不放入本目录、不提交仓库，由 -ExternalCorpusDir 指定。
