WP3 本地测试书源夹具：
- fixture-source.json：单源模板，含 {{BASE_URL}} 占位；书源搜索/详情/目录/正文均指向本地 HTTP 夹具；
- fixture-pause-sources.json：33 个慢源（/pause-search 延迟返回），用于暂停/继续/停止路径。
固定 URL 仅指向 127.0.0.1 随机端口，禁止放入真实书源正文。
