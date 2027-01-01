Windows 真机测试夹具目录（WP1 结构占位；WP2/WP3 填充）
--------------------------------------------------------
sources/   本地测试书源（固定 ID/URL，指向本地 127.0.0.1 夹具服务；不提交真实书源）
books/     小体积示例书、封面和字体夹具
webview2/  本地 HTML/JS 页面，用于验证 browser-assist/WebView2 本地桥
expected/  场景/计数期望配置

真实第三方书源 corpus 不放入本目录、不提交仓库，由 -ExternalCorpusDir 指定。
