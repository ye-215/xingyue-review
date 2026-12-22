# S2 选源预检报告（S2-A 准备）

| 项目 | 内容 |
|---|---|
| 生成时间 | 2026-12-22T16:29:19+08:00 |
| 预检工具 | `spikes/s2-js-host/precheck/precheck.py`（Python 3.12，requests + bs4） |
| 输入 | 快照 `20261222-200`（manifest）+ `corpus/work/classified.json` + `corpus/private/unique.json` |
| 搜索词 | `剑来` |
| 候选池 | 179 源（排除 `no_search_and_explore`；优先 `bookSourceType=0` 与较新 `lastUpdateTime`） |
| 主选方式 | 预检结果（OK > HOME_ONLY、文本源优先）+ 人工复核剔除成人向名站与无关站点；WEBVIEW 仅剩 2 个可用源（含 1 个 type 2），全部保留并标注 |
| 耗时 | 本次运行 0.0 s（并发 6，单主机间隔 ≥0.6s，超时 8.0s） |

> 口径：本预检只验证「书源首页 / searchUrl 静态模板 / exploreUrl 首个栏目」能否返回**非挑战页的 HTTP 响应**；**不执行 JS、不登录、不绕过验证码或风控**；不验证规则求值是否正确（那是 S2 harness 的工作）。`searchUrl` 含 `@js:`/`<js>` 时记 `skip:needs_js`，改为尝试 `exploreUrl` 的静态栏目。

## 1. 预检结果总览（按分层）

| 分层 | 需求 | 候选池 | OK（search/explore 可用） | HOME_ONLY | BLOCKED | DEAD | 主选锁定 | 缺口 |
|---|---|---|---|---|---|---|---|---|
| STATIC | 5 | 61 | 17 | 9 | 19 | 16 | 5 | 0 |
| JS | 8 | 60 | 14 | 5 | 25 | 16 | 8 | 0 |
| JSON | 3 | 7 | 3 | 1 | 2 | 1 | 3 | 0 |
| ENCODING | 1 | 32 | 5 | 6 | 9 | 12 | 1 | 0 |
| WEBVIEW | 2 | 7 | 1 | 1 | 5 | 0 | 2 | 0 |
| LOGIN | 1 | 12 | 6 | 3 | 1 | 2 | 1 | 0 |

合计：OK 46 / HOME_ONLY 25 / BLOCKED 61 / DEAD 47。

## 2. 锁定候选（主选）

| # | ID | 分层 | 书源名 | bookSourceUrl | 预检结果 | 通道 |
|---|---|---|---|---|---|---|
| 1 | SRC-0272 | STATIC | 📚 古龙武侠网 | http://m.gulongbbs.com | OK | search |
| 2 | SRC-0553 | STATIC | 123言情网 | http://www.123yqw.com/ | OK | search |
| 3 | SRC-0607 | STATIC | 三九阅读 | http://www.39yd.com | OK | search |
| 4 | SRC-2325 | STATIC | 书海阁③ | https://m.shuhaige.net/ | OK | search |
| 5 | SRC-3850 | STATIC | 格格党④[rdq] | https://www.rdqsdy.net/ | OK | explore |
| 6 | SRC-0009 | JS | QB女生 | DragonQuestQBkd1 | OK | search |
| 7 | SRC-0118 | JS | 中文万维 | http://cread.com | OK | search |
| 8 | SRC-0840 | JS | 👍 八一中文⑪[仅发现] | http://www.blxs.la | OK | search |
| 9 | SRC-0966 | JS | ♜飞速小说 #破冰1101 | http://www.feisuwx.org/#pb1101 | OK | search |
| 10 | SRC-1146 | JS | 🌐 读书阁网 | http://www.lianjianxsw.com/ | OK | explore |
| 11 | SRC-1301 | JS | 群小说网 | http://www.qunxs.com | OK | explore |
| 12 | SRC-1462 | JS | 女生文学 a | http://www.wenxuem.com#yc1101 | OK | explore |
| 13 | SRC-1760 | JS | 米读小说 | https://api.midukanshu.com/ | OK | search |
| 14 | SRC-0236 | JSON | 笔书阁❶ | http://m.damaoli.com/ | OK | search |
| 15 | SRC-0327 | JSON | 文趣阁 | http://m.nshkedu.com/ | OK | search |
| 16 | SRC-2584 | JSON | 小说大全 | https://sou.jiaston.com | OK | search |
| 17 | SRC-3164 | ENCODING | 笔仙阁 | https://www.bixiange.top/ | OK | search |
| 18 | SRC-1946 | WEBVIEW | 123读书 | https://m.123du.vip# | HOME_ONLY | — |
| 19 | SRC-1274 | WEBVIEW | 奇米动漫 | http://www.qimiqimi.net/ | OK | search |
| 20 | SRC-2651 | LOGIN | 咪咕阅读 | https://wap.cmread.com/ | OK | search |

## 3. 候补（按分层）

| ID | 分层 | 书源名 | 结果 | 通道 |
|---|---|---|---|---|
| SRC-0516 | STATIC | 🚬 神书网 | OK | explore |
| SRC-1360 | STATIC | 🚬 书书屋 | OK | search |
| SRC-1545 | STATIC | 🎉 奇书网 | OK | search |
| SRC-1870 | STATIC | 🎉 疯读小说 | OK | search |
| SRC-2339 | STATIC | 🍺 搜小说 | OK | search |
| SRC-2711 | STATIC | 💰爱奇艺文学 | OK | search |
| SRC-3055 | STATIC | 🔞 白马楼小说④ | OK | search |
| SRC-3373 | STATIC | 肉文屋3 | OK | search |
| SRC-3834 | STATIC | 👍 去读读 | OK | explore |
| SRC-3889 | STATIC | 🎉 手机小说 | OK | explore |
| SRC-3973 | STATIC | 天籁小说网 | OK | search |
| SRC-2148 | STATIC | 🎨 韩漫吧 | OK | search |
| SRC-0228 | STATIC | 笔尖小说[m] | HOME_ONLY | — |
| SRC-1023 | STATIC | 🎉 黑道小说 | HOME_ONLY | — |
| SRC-1143 | STATIC | 🎉 零点中文[lgaa] | HOME_ONLY | — |
| SRC-1411 | STATIC | 🎉天天中文网 | HOME_ONLY | — |
| SRC-1424 | STATIC | 🔖多多书院① | HOME_ONLY | — |
| SRC-1952 | STATIC | 笔趣阁1-1 | HOME_ONLY | — |
| SRC-3702 | STATIC | 泡泡小说 | HOME_ONLY | — |
| SRC-4177 | STATIC | ♛笔趣阁③ | HOME_ONLY | — |
| SRC-4372 | STATIC | 新ak小说网 | HOME_ONLY | — |
| SRC-0162 | STATIC | 💊 115文学 | DEAD | — |
| SRC-0216 | STATIC | 布咕阅读 | DEAD | — |
| SRC-0467 | STATIC | 美酷小说 | BLOCKED | — |
| SRC-0508 | STATIC | 天籁小说 | DEAD | — |
| SRC-0524 | STATIC | 望书阁网 | BLOCKED | — |
| SRC-0564 | STATIC | 🎉 一六文学网 | BLOCKED | — |
| SRC-0596 | STATIC | 🎉31小说网～b | DEAD | — |
| SRC-0702 | STATIC | 🎉 八二文学网 | DEAD | — |
| SRC-0760 | STATIC | 🎉 零点看书 | DEAD | — |
| SRC-0792 | STATIC | 笔趣阁⑤ | BLOCKED | — |
| SRC-0935 | STATIC | 🚬 都市言情dsyq.org | BLOCKED | — |
| SRC-1005 | STATIC | 中文圣经在线 | BLOCKED | — |
| SRC-1342 | STATIC | 💬双语小说 | DEAD | — |
| SRC-1528 | STATIC | 🚬 羞涩小说 | BLOCKED | — |
| SRC-1724 | STATIC | 🚬 疯情阅读③ | BLOCKED | — |
| SRC-1824 | STATIC | bookset | DEAD | — |
| SRC-1961 | STATIC | ⚡ 天籁小说 | DEAD | — |
| SRC-2072 | STATIC | 笔趣阁网 | DEAD | — |
| SRC-2152 | STATIC | 皇帝之家 | BLOCKED | — |
| SRC-2154 | STATIC | 爱笔楼/笔趣阁 | BLOCKED | — |
| SRC-2273 | STATIC | 🚬 情豆书坊 | BLOCKED | — |
| SRC-2288 | STATIC | 笔趣阁quge9 | DEAD | — |
| SRC-2600 | STATIC | ⚠️ハーメルン(R18) | BLOCKED | — |
| SRC-2673 | STATIC | ☘️顶点小说☘️ | DEAD | — |
| SRC-2675 | STATIC | 🎉 梦远书城③ | DEAD | — |
| SRC-2995 | STATIC | 🚬 八叉书库 | BLOCKED | — |
| SRC-3043 | STATIC | 🍺 爱心9999 | DEAD | — |
| SRC-3068 | STATIC | 笔趣阁⑤ | DEAD | — |
| SRC-3282 | STATIC | 🎉东流小说 | BLOCKED | — |
| SRC-3654 | STATIC | 免费小说阅读网 | BLOCKED | — |
| SRC-4042 | STATIC | 无限小说 | BLOCKED | — |
| SRC-4065 | STATIC | 🎉 无错小说 | BLOCKED | — |
| SRC-4070 | STATIC | 💯4020电子书 | BLOCKED | — |
| SRC-4422 | STATIC | 👍 新笔趣阁 | DEAD | — |
| SRC-2582 | STATIC | 🎶 听蛙 | BLOCKED | — |
| SRC-0006 | JS | 📚A P I-2 | OK | search |
| SRC-0371 | JS | 🌐 英语资源技巧 | OK | search |
| SRC-0737 | JS | 🚬 疯情书库 | OK | search |
| SRC-1911 | JS | 🔎百度图片 | OK | search |
| SRC-3147 | JS | 🍺 笔趣阁⑪⑥ | OK | search |
| SRC-3942 | JS | 小刀阅读#💎 搜小说 | OK | search |
| SRC-0640 | JS | 无限小说 | HOME_ONLY | — |
| SRC-1179 | JS | 🔞 绿竹小说 | HOME_ONLY | — |
| SRC-2926 | JS | 🎉六零文学② | HOME_ONLY | — |
| SRC-3518 | JS | 📥鸠摩搜书 | HOME_ONLY | — |
| SRC-4314 | JS | 🍑 镇魂小说[仅发现] | HOME_ONLY | — |
| SRC-0005 | JS | 笔趣阁API | DEAD | — |
| SRC-0058 | JS | 🎨亲亲漫画 #Haxc🔞 | BLOCKED | — |
| SRC-0069 | JS | 快读全本小说②™墨 | DEAD | — |
| SRC-0136 | JS | 读一读[duyidu] | DEAD | — |
| SRC-0678 | JS | ✐   七七读书 | BLOCKED | — |
| SRC-0755 | JS | 顶点小说 | BLOCKED | — |
| SRC-0821 | JS | 🎉 笔趣库 | BLOCKED | — |
| SRC-0944 | JS | 🐑读万卷书 | BLOCKED | — |
| SRC-1359 | JS | 思路客① | BLOCKED | — |
| SRC-1437 | JS | 武道文学 | DEAD | — |
| SRC-1521 | JS | 笔趣阁㉒ | BLOCKED | — |
| SRC-1522 | JS | 笔趣阁A19 | BLOCKED | — |
| SRC-1552 | JS | 🌸 小说楼 | BLOCKED | — |
| SRC-1674 | JS | ✾♜ 八一中文② #一程  正文为空时刷新 | DEAD | — |
| SRC-1757 | JS | 📚 猴子阅读 | DEAD | — |
| SRC-1765 | JS | 📓UAA·小说 | DEAD | — |
| SRC-1944 | JS | ⚡一读小说 | DEAD | — |
| SRC-2166 | JS | 4020电子书② | BLOCKED | — |
| SRC-2207 | JS | ☘️灵域小说☘️ | BLOCKED | — |
| SRC-2268 | JS | 👔 佩蒲斐榕 | BLOCKED | — |
| SRC-2340 | JS | 随心看 | DEAD | — |
| SRC-2589 | JS | 🌾色彩夏书 | DEAD | — |
| SRC-2634 | JS | 🍺 2K中文 | DEAD | — |
| SRC-2804 | JS | 顶点小说 | BLOCKED | — |
| SRC-2911 | JS | 五六书库 | BLOCKED | — |
| SRC-2969 | JS | 奇快中文[7kwx] | BLOCKED | — |
| SRC-3019 | JS | 轮回小说网 | BLOCKED | — |
| SRC-3052 | JS | ㊕ 白马楼 #一程 | BLOCKED | — |
| SRC-3126 | JS | biqugeabc | BLOCKED | — |
| SRC-3137 | JS | 🍁笔趣阁⑮③ | DEAD | — |
| SRC-3145 | JS | 🍁 笔趣阁⑨③ #破冰1101 | BLOCKED | — |
| SRC-3301 | JS | 🐑独步书阁 | DEAD | — |
| SRC-3631 | JS | 蚂蚁文学2 | BLOCKED | — |
| SRC-3795 | JS | 奇书②[ta] | DEAD | — |
| SRC-3808 | JS | 顶点小说36 | BLOCKED | — |
| SRC-3884 | JS | 深夜看书 | BLOCKED | — |
| SRC-4022 | JS | 🔰 U A A | BLOCKED | — |
| SRC-4038 | JS | 🌸 文学34 | BLOCKED | — |
| SRC-4040 | JS | 文学吧 | BLOCKED | — |
| SRC-4172 | JS | 🎉七四小说 | DEAD | — |
| SRC-4343 | JS | 天域小说网 | DEAD | — |
| SRC-0480 | JSON | 小说大全 | HOME_ONLY | — |
| SRC-4387 | JSON | 🚬 肉肉阅读 | BLOCKED | — |
| SRC-0095 | JSON | 🐳有兔听书 | DEAD | — |
| SRC-1758 | JSON | 动漫之家₁-M | BLOCKED | — |
| SRC-0479 | ENCODING | 3Q读书 | OK | explore |
| SRC-0608 | ENCODING | 🚬 第3 | OK | search |
| SRC-0948 | ENCODING | 🚬 第一版主⑥[仅发现] | OK | search |
| SRC-1282 | ENCODING | 🎉 棋子小说网[仅发现] | OK | search |
| SRC-2973 | ENCODING | 🎉800文学网① | HOME_ONLY | — |
| SRC-3717 | ENCODING | 品文吧 | HOME_ONLY | — |
| SRC-3824 | ENCODING | 🎉全本小说⑨ | HOME_ONLY | — |
| SRC-4140 | ENCODING | 🎉 心情小说② | HOME_ONLY | — |
| SRC-4202 | ENCODING | 🎉星月书吧② | HOME_ONLY | — |
| SRC-4259 | ENCODING | 💦柚子小说 | HOME_ONLY | — |
| SRC-0274 | ENCODING | 🎉 好书网 | DEAD | — |
| SRC-0342 | ENCODING | 燃文小说网.ranwen-me | DEAD | — |
| SRC-0411 | ENCODING | 🔥耽美小说 | DEAD | — |
| SRC-0525 | ENCODING | 🔖万书屋 | BLOCKED | — |
| SRC-0758 | ENCODING | 爱尚小说 | DEAD | — |
| SRC-0985 | ENCODING | 芙蓉小说 | DEAD | — |
| SRC-1064 | ENCODING | 爱小说网 | BLOCKED | — |
| SRC-1281 | ENCODING | 🎉秋语阁 | DEAD | — |
| SRC-1308 | ENCODING | 🚬 肉电子书-δ | DEAD | — |
| SRC-1601 | ENCODING | 🎋 夜天连看 | BLOCKED | — |
| SRC-1875 | ENCODING | 狂人小说网 | BLOCKED | — |
| SRC-2124 | ENCODING | 飞速中文 | BLOCKED | — |
| SRC-2293 | ENCODING | 燃文小说网 | BLOCKED | — |
| SRC-2917 | ENCODING | 58看书 | DEAD | — |
| SRC-2955 | ENCODING | 🌸 麒麟中文 | DEAD | — |
| SRC-3413 | ENCODING | #有意思书院~heihei66.com | BLOCKED | — |
| SRC-3422 | ENCODING | 红甘泉26 | BLOCKED | — |
| SRC-3543 | ENCODING | 🍁笔趣阁⑪⑥ | DEAD | — |
| SRC-3859 | ENCODING | 🚬 肉书屋 | BLOCKED | — |
| SRC-4315 | ENCODING | 🍑 指尖豆蔻文学网 | DEAD | — |
| SRC-4317 | ENCODING | 🎉指尖豆蔻 | DEAD | — |
| SRC-0291 | WEBVIEW | 海棠书屋2 | BLOCKED | — |
| SRC-1979 | WEBVIEW | 武林中文网 | BLOCKED | — |
| SRC-2367 | WEBVIEW | 🎉玩吧小说 | BLOCKED | — |
| SRC-2920 | WEBVIEW | 我爱电影(搜索+发现) | BLOCKED | — |
| SRC-4350 | WEBVIEW | 🚬 秋日蝉鸣 | BLOCKED | — |
| SRC-0355 | LOGIN | 💰书耽 | OK | search |
| SRC-0393 | LOGIN | 💵 香网排行 | OK | explore |
| SRC-0806 | LOGIN | 笔趣阁⑤ | OK | search |
| SRC-3416 | LOGIN | ㊣ 黑岩阅读 #一程1101 | OK | search |
| SRC-3473 | LOGIN | ㊣ 话本小说 #一程1101 | OK | explore |
| SRC-0324 | LOGIN | 移动阅读 | HOME_ONLY | — |
| SRC-1476 | LOGIN | 无cp交流网 | HOME_ONLY | — |
| SRC-3105 | LOGIN | 笔趣阁⑨⑧ | HOME_ONLY | — |
| SRC-1867 | LOGIN | 💵 海棠文学 | DEAD | — |
| SRC-2797 | LOGIN | 铅笔小说 | BLOCKED | — |
| SRC-3768 | LOGIN | a💰起点🌸♀女频▪流▪❤️❤️🔎 | DEAD | — |

## 4. 逐源明细（候选池全部）

| ID | 分层 | 书源名 | 结果 | 首页 | 搜索目标 | 发现目标 | 备注 |
|---|---|---|---|---|---|---|---|
| SRC-0162 | STATIC | 💊 115文学 | DEAD | 404 | 404 | 404 | title:错误提示 |
| SRC-0216 | STATIC | 布咕阅读 | DEAD | ERR:dns_error | ERR:dns_error | skip:empty |  |
| SRC-0228 | STATIC | 笔尖小说[m] | HOME_ONLY | 200 | 404 | skip:empty | title:笔尖小说网 - 笔尖小说网无弹窗广告小说 |
| SRC-0272 | STATIC | 📚 古龙武侠网 | OK | 200 | 200 | skip:not_needed | title:古龙武侠网手机版 - 古龙小说门户网站 |
| SRC-0467 | STATIC | 美酷小说 | BLOCKED | 503 | 503 | skip:empty |  |
| SRC-0508 | STATIC | 天籁小说 | DEAD | ERR:dns_error | skip:needs_js | ERR:dns_error |  |
| SRC-0516 | STATIC | 🚬 神书网 | OK | ERR:conn_error | 503 | 200 |  |
| SRC-0524 | STATIC | 望书阁网 | BLOCKED | 503 | 503 | ERR:timeout |  |
| SRC-0553 | STATIC | 123言情网 | OK | 200 | 200 | skip:not_needed | title:免费小说_123言情 |
| SRC-0564 | STATIC | 🎉 一六文学网 | BLOCKED | 503 | 503 | skip:empty |  |
| SRC-0596 | STATIC | 🎉31小说网～b | DEAD | ERR:timeout | ERR:timeout | skip:empty |  |
| SRC-0607 | STATIC | 三九阅读 | OK | 503 | 200 | skip:not_needed |  |
| SRC-0702 | STATIC | 🎉 八二文学网 | DEAD | ERR:dns_error | ERR:dns_error | skip:empty |  |
| SRC-0760 | STATIC | 🎉 零点看书 | DEAD | 200 | skip:needs_js | skip:empty | title:404 Not Found |
| SRC-0792 | STATIC | 笔趣阁⑤ | BLOCKED | 503 | 503 | skip:empty |  |
| SRC-0935 | STATIC | 🚬 都市言情dsyq.org | BLOCKED | 503 | 200 | skip:empty |  |
| SRC-1005 | STATIC | 中文圣经在线 | BLOCKED | 503 | skip:empty | 503 |  |
| SRC-1023 | STATIC | 🎉 黑道小说 | HOME_ONLY | 200 | 403 chal:captcha | 410 | title:黑道小说,更新快无弹窗广告的免费小说阅读 |
| SRC-1143 | STATIC | 🎉 零点中文[lgaa] | HOME_ONLY | 200 | 503 | skip:empty | title:www.lgaa.net-官网首页 |
| SRC-1342 | STATIC | 💬双语小说 | DEAD | ERR:dns_error | ERR:dns_error | skip:empty |  |
| SRC-1360 | STATIC | 🚬 书书屋 | OK | 200 | 200 | skip:not_needed | title:Redirecting... |
| SRC-1411 | STATIC | 🎉天天中文网 | HOME_ONLY | 200 | 404 | skip:empty | title:天天中文网_书友最值得收藏的网络小说阅读 |
| SRC-1424 | STATIC | 🔖多多书院① | HOME_ONLY | 200 | ERR:timeout | skip:empty | title:多多书院 |
| SRC-1528 | STATIC | 🚬 羞涩小说 | BLOCKED | 503 | 503 | 503 |  |
| SRC-1545 | STATIC | 🎉 奇书网 | OK | 200 | 200 | skip:not_needed | title:奇书网-电子书,电子书下载,TXT电子书 |
| SRC-1724 | STATIC | 🚬 疯情阅读③ | BLOCKED | 403 chal:captcha | 403 chal:captcha | 403 chal:captcha | title:Attention Required!  |
| SRC-1824 | STATIC | bookset | DEAD | ERR:conn_error | 503 | skip:empty |  |
| SRC-1870 | STATIC | 🎉 疯读小说 | OK | 200 | 200 | skip:not_needed | title:Welcome to nginx! |
| SRC-1952 | STATIC | 笔趣阁1-1 | HOME_ONLY | 200 | 403 chal:captcha | skip:empty | title:笔趣阁_广大书友都喜欢的小说阅读网 |
| SRC-1961 | STATIC | ⚡ 天籁小说 | DEAD | ERR:dns_error | ERR:dns_error | ERR:dns_error |  |
| SRC-2072 | STATIC | 笔趣阁网 | DEAD | ERR:timeout | ERR:timeout | skip:empty |  |
| SRC-2148 | STATIC | 🎨 韩漫吧 | OK | 200 | 200 | skip:not_needed | title:韩漫吧_书友最值得收藏的网络小说阅读网 type:3 |
| SRC-2152 | STATIC | 皇帝之家 | BLOCKED | 503 | ERR:timeout | skip:empty |  |
| SRC-2154 | STATIC | 爱笔楼/笔趣阁 | BLOCKED | 503 | ERR:conn_error | ERR:timeout |  |
| SRC-2273 | STATIC | 🚬 情豆书坊 | BLOCKED | 503 | ERR:timeout | 503 |  |
| SRC-2288 | STATIC | 笔趣阁quge9 | DEAD | ERR:conn_error | 503 | skip:empty |  |
| SRC-2325 | STATIC | 书海阁③ | OK | 200 | 200 | skip:not_needed | title:书海阁小说网手机版_好看的小说TXT下载 |
| SRC-2339 | STATIC | 🍺 搜小说 | OK | 200 | 200 | skip:not_needed | title:搜小说手机版_最全的手打全文字小说阅读网 |
| SRC-2582 | STATIC | 🎶 听蛙 | BLOCKED | 503 | 503 | 503 | type:1 |
| SRC-2600 | STATIC | ⚠️ハーメルン(R18) | BLOCKED | 403 chal:captcha | 403 chal:captcha | 403 chal:captcha | title:Attention Required!  |
| SRC-2673 | STATIC | ☘️顶点小说☘️ | DEAD | ERR:timeout | 503 | 503 |  |
| SRC-2675 | STATIC | 🎉 梦远书城③ | DEAD | ERR:conn_error | ERR:conn_error | 503 |  |
| SRC-2711 | STATIC | 💰爱奇艺文学 | OK | 200 | 200 | skip:not_needed | title:爱奇艺文学-热门小说在线阅读-小说排行榜 |
| SRC-2995 | STATIC | 🚬 八叉书库 | BLOCKED | 503 | ERR:timeout | 503 |  |
| SRC-3043 | STATIC | 🍺 爱心9999 | DEAD | ERR:timeout | ERR:timeout | skip:empty |  |
| SRC-3055 | STATIC | 🔞 白马楼小说④ | OK | 200 | 200 | skip:not_needed |  |
| SRC-3068 | STATIC | 笔趣阁⑤ | DEAD | ERR:timeout | ERR:timeout | skip:empty |  |
| SRC-3282 | STATIC | 🎉东流小说 | BLOCKED | 503 | 503 | ERR:timeout |  |
| SRC-3373 | STATIC | 肉文屋3 | OK | 200 | 200 | skip:not_needed | title:18文学_免费完本小说在线阅读 |
| SRC-3654 | STATIC | 免费小说阅读网 | BLOCKED | 503 | 503 | 503 |  |
| SRC-3702 | STATIC | 泡泡小说 | HOME_ONLY | 200 | ERR:timeout | skip:empty | title:短剧百科 |
| SRC-3834 | STATIC | 👍 去读读 | OK | 200 | 500 | 200 | title:正在验证浏览器 |
| SRC-3850 | STATIC | 格格党④[rdq] | OK | 200 | 200 | 200 | title:格格党_书友最值得收藏的网络小说阅读网 |
| SRC-3889 | STATIC | 🎉 手机小说 | OK | ERR:timeout | ERR:timeout | 200 |  |
| SRC-3973 | STATIC | 天籁小说网 | OK | 200 | 200 | skip:not_needed | title:tianlai01.com |
| SRC-4042 | STATIC | 无限小说 | BLOCKED | 503 | ERR:timeout | skip:empty |  |
| SRC-4065 | STATIC | 🎉 无错小说 | BLOCKED | 503 | 200 | skip:empty |  |
| SRC-4070 | STATIC | 💯4020电子书 | BLOCKED | 503 | ERR:timeout | ERR:conn_error |  |
| SRC-4177 | STATIC | ♛笔趣阁③ | HOME_ONLY | 200 | 503 | skip:empty | title:xsbiquge.net |
| SRC-4372 | STATIC | 新ak小说网 | HOME_ONLY | 200 | 404 | 404 | title:welcome!!! |
| SRC-4422 | STATIC | 👍 新笔趣阁 | DEAD | ERR:bad_url | ERR:timeout | 503 |  |
| SRC-0005 | JS | 笔趣阁API | DEAD | ERR:bad_url | 204 | ERR:dns_error |  |
| SRC-0006 | JS | 📚A P I-2 | OK | ERR:bad_url | 200 | skip:not_needed |  |
| SRC-0009 | JS | QB女生 | OK | ERR:bad_url | 200 | skip:not_needed |  |
| SRC-0058 | JS | 🎨亲亲漫画 #Haxc🔞 | BLOCKED | 503 | ERR:timeout | 503 |  |
| SRC-0069 | JS | 快读全本小说②™墨 | DEAD | ERR:dns_error | ERR:dns_error | skip:empty |  |
| SRC-0118 | JS | 中文万维 | OK | 200 | 200 | skip:not_needed | title:荻趣漫画 |
| SRC-0136 | JS | 读一读[duyidu] | DEAD | 404 | 404 | ERR:timeout | title:404 Not Found |
| SRC-0371 | JS | 🌐 英语资源技巧 | OK | 200 | 200 | skip:not_needed | title:在线英语听力室手机版_免费在线英语听力学 |
| SRC-0640 | JS | 无限小说 | HOME_ONLY | 200 | 503 | skip:empty | title:Redirecting... |
| SRC-0678 | JS | ✐   七七读书 | BLOCKED | 503 | ERR:timeout | skip:empty |  |
| SRC-0737 | JS | 🚬 疯情书库 | OK | 200 | 200 | skip:not_needed | title:Redirecting... |
| SRC-0755 | JS | 顶点小说 | BLOCKED | 503 | 503 | skip:empty |  |
| SRC-0821 | JS | 🎉 笔趣库 | BLOCKED | 503 | 503 | skip:empty |  |
| SRC-0840 | JS | 👍 八一中文⑪[仅发现] | OK | 503 | 200 | skip:not_needed |  |
| SRC-0944 | JS | 🐑读万卷书 | BLOCKED | 503 | 503 | 503 |  |
| SRC-0966 | JS | ♜飞速小说 #破冰1101 | OK | 200 | 200 | skip:not_needed | title:飞速小说网[原八路中文网]\|无弹窗广告 |
| SRC-1146 | JS | 🌐 读书阁网 | OK | 403 | skip:needs_js | 200 | title:暂时无法访问 |
| SRC-1179 | JS | 🔞 绿竹小说 | HOME_ONLY | 200 | 404 | skip:empty | title:最新视频 |
| SRC-1301 | JS | 群小说网 | OK | 200 | skip:needs_js | 200 | title:群小说网,全集小说下载,TXT小说下载, |
| SRC-1359 | JS | 思路客① | BLOCKED | 503 | 503 | 503 |  |
| SRC-1437 | JS | 武道文学 | DEAD | ERR:conn_error | ERR:timeout | ERR:timeout |  |
| SRC-1462 | JS | 女生文学 a | OK | ERR:conn_error | 404 | 200 |  |
| SRC-1521 | JS | 笔趣阁㉒ | BLOCKED | 403 chal:just a moment | 503 | ERR:timeout | title:Just a moment... |
| SRC-1522 | JS | 笔趣阁A19 | BLOCKED | 503 | ERR:timeout | ERR:timeout |  |
| SRC-1552 | JS | 🌸 小说楼 | BLOCKED | 503 | 503 | skip:empty |  |
| SRC-1674 | JS | ✾♜ 八一中文② #一程  正文为空时刷 | DEAD | ERR:timeout | 503 | 503 |  |
| SRC-1757 | JS | 📚 猴子阅读 | DEAD | 204 | 204 | ERR:dns_error |  |
| SRC-1760 | JS | 米读小说 | OK | ERR:timeout | 200 | skip:not_needed |  |
| SRC-1765 | JS | 📓UAA·小说 | DEAD | ERR:timeout | 503 | skip:explore_json_parse_error |  |
| SRC-1911 | JS | 🔎百度图片 | OK | 200 | 200 | skip:not_needed | title:百度图片 \| 免费AI图像生成工具与海 |
| SRC-1944 | JS | ⚡一读小说 | DEAD | ERR:timeout | 503 | skip:empty |  |
| SRC-2166 | JS | 4020电子书② | BLOCKED | 503 | ERR:timeout | 503 |  |
| SRC-2207 | JS | ☘️灵域小说☘️ | BLOCKED | 503 | 503 | ERR:timeout |  |
| SRC-2268 | JS | 👔 佩蒲斐榕 | BLOCKED | 503 | 503 | ERR:conn_error |  |
| SRC-2340 | JS | 随心看 | DEAD | ERR:timeout | skip:needs_js | skip:empty |  |
| SRC-2589 | JS | 🌾色彩夏书 | DEAD | 204 | 204 | ERR:dns_error |  |
| SRC-2634 | JS | 🍺 2K中文 | DEAD | ERR:dns_error | 404 | skip:empty |  |
| SRC-2804 | JS | 顶点小说 | BLOCKED | 503 | 503 | skip:empty |  |
| SRC-2911 | JS | 五六书库 | BLOCKED | 503 | 503 | ERR:conn_error |  |
| SRC-2926 | JS | 🎉六零文学② | HOME_ONLY | 200 | 404 | skip:empty | title:笔趣阁_书友最值得收藏的网络小说阅读网 |
| SRC-2969 | JS | 奇快中文[7kwx] | BLOCKED | 503 | 503 | 503 |  |
| SRC-3019 | JS | 轮回小说网 | BLOCKED | 503 | ERR:timeout | skip:empty |  |
| SRC-3052 | JS | ㊕ 白马楼 #一程 | BLOCKED | 503 | 503 | 503 |  |
| SRC-3126 | JS | biqugeabc | BLOCKED | 503 | 503 | skip:empty |  |
| SRC-3137 | JS | 🍁笔趣阁⑮③ | DEAD | ERR:conn_error | 503 | 503 |  |
| SRC-3145 | JS | 🍁 笔趣阁⑨③ #破冰1101 | BLOCKED | 503 | 503 | 503 |  |
| SRC-3147 | JS | 🍺 笔趣阁⑪⑥ | OK | ERR:conn_error | 200 | skip:not_needed |  |
| SRC-3301 | JS | 🐑独步书阁 | DEAD | ERR:conn_error | 503 | skip:empty |  |
| SRC-3518 | JS | 📥鸠摩搜书 | HOME_ONLY | 200 | skip:needs_js | skip:empty | title:Jiumo Search 鸠摩搜索 -  |
| SRC-3631 | JS | 蚂蚁文学2 | BLOCKED | 503 | 503 | skip:empty |  |
| SRC-3795 | JS | 奇书②[ta] | DEAD | ERR:conn_error | 503 | 503 |  |
| SRC-3808 | JS | 顶点小说36 | BLOCKED | 403 | 403 | skip:empty |  |
| SRC-3884 | JS | 深夜看书 | BLOCKED | 503 | ERR:conn_error | skip:needs_js |  |
| SRC-3942 | JS | 小刀阅读#💎 搜小说 | OK | ERR:dns_error | 200 | skip:not_needed |  |
| SRC-4022 | JS | 🔰 U A A | BLOCKED | 503 | 503 | 503 |  |
| SRC-4038 | JS | 🌸 文学34 | BLOCKED | 503 | 503 | skip:empty |  |
| SRC-4040 | JS | 文学吧 | BLOCKED | 503 | skip:needs_js | skip:empty |  |
| SRC-4172 | JS | 🎉七四小说 | DEAD | ERR:conn_error | 503 | skip:empty |  |
| SRC-4314 | JS | 🍑 镇魂小说[仅发现] | HOME_ONLY | 200 | skip:empty | 404 | title:镇魂priest_镇魂小说全文免费阅读（ |
| SRC-4343 | JS | 天域小说网 | DEAD | ERR:timeout | 503 | ERR:timeout |  |
| SRC-0095 | JSON | 🐳有兔听书 | DEAD | ERR:dns_error | ERR:dns_error | ERR:dns_error | type:1 |
| SRC-0236 | JSON | 笔书阁❶ | OK | 200 | 200 | skip:not_needed | title:Loading... |
| SRC-0327 | JSON | 文趣阁 | OK | 200 | 200 | skip:not_needed | title:Loading... |
| SRC-0480 | JSON | 小说大全 | HOME_ONLY | 200 | 401 | skip:empty | title:Loading... |
| SRC-1758 | JSON | 动漫之家₁-M | BLOCKED | 503 | 503 | ERR:conn_error | type:2 |
| SRC-2584 | JSON | 小说大全 | OK | ERR:timeout | 200 | skip:not_needed |  |
| SRC-4387 | JSON | 🚬 肉肉阅读 | BLOCKED | 503 | ERR:timeout | 503 |  |
| SRC-0274 | ENCODING | 🎉 好书网 | DEAD | ERR:timeout | skip:needs_js | skip:empty |  |
| SRC-0342 | ENCODING | 燃文小说网.ranwen-me | DEAD | ERR:InvalidURL | ERR:dns_error | skip:empty |  |
| SRC-0411 | ENCODING | 🔥耽美小说 | DEAD | ERR:dns_error | ERR:dns_error | ERR:dns_error |  |
| SRC-0479 | ENCODING | 3Q读书 | OK | 200 | 200 | 200 | title:3Q中文网-最新更新手打TXT下载和手机 |
| SRC-0525 | ENCODING | 🔖万书屋 | BLOCKED | 503 | 503 | 503 |  |
| SRC-0608 | ENCODING | 🚬 第3 | OK | 200 | 200 | skip:not_needed | title:welcome |
| SRC-0758 | ENCODING | 爱尚小说 | DEAD | ERR:dns_error | ERR:dns_error | ERR:dns_error |  |
| SRC-0948 | ENCODING | 🚬 第一版主⑥[仅发现] | OK | ERR:timeout | 200 | skip:not_needed |  |
| SRC-0985 | ENCODING | 芙蓉小说 | DEAD | ERR:timeout | ERR:timeout | ERR:timeout |  |
| SRC-1064 | ENCODING | 爱小说网 | BLOCKED | 503 | 503 | skip:empty |  |
| SRC-1281 | ENCODING | 🎉秋语阁 | DEAD | 200 | 200 | skip:empty |  |
| SRC-1282 | ENCODING | 🎉 棋子小说网[仅发现] | OK | 200 | 200 | skip:not_needed | title:Redirecting... |
| SRC-1308 | ENCODING | 🚬 肉电子书-δ | DEAD | ERR:timeout | ERR:timeout | ERR:timeout |  |
| SRC-1601 | ENCODING | 🎋 夜天连看 | BLOCKED | 503 | 503 | skip:empty |  |
| SRC-1875 | ENCODING | 狂人小说网 | BLOCKED | 503 | 503 | skip:empty |  |
| SRC-2124 | ENCODING | 飞速中文 | BLOCKED | 503 | ERR:timeout | 503 |  |
| SRC-2293 | ENCODING | 燃文小说网 | BLOCKED | 503 | ERR:timeout | skip:empty |  |
| SRC-2917 | ENCODING | 58看书 | DEAD | ERR:conn_error | ERR:conn_error | 503 |  |
| SRC-2955 | ENCODING | 🌸 麒麟中文 | DEAD | ERR:conn_error | 404 | 404 |  |
| SRC-2973 | ENCODING | 🎉800文学网① | HOME_ONLY | 200 | ERR:dns_error | skip:empty | title:800文学网_全本小说无弹窗免费阅读 |
| SRC-3164 | ENCODING | 笔仙阁 | OK | 200 | 200 | skip:not_needed | title:笔仙阁,免费的手机小说,小说在线阅读,t |
| SRC-3413 | ENCODING | #有意思书院~heihei66.com | BLOCKED | 503 | 404 | skip:empty |  |
| SRC-3422 | ENCODING | 红甘泉26 | BLOCKED | 503 | ERR:timeout | ERR:timeout |  |
| SRC-3543 | ENCODING | 🍁笔趣阁⑪⑥ | DEAD | ERR:conn_error | ERR:timeout | 503 |  |
| SRC-3717 | ENCODING | 品文吧 | HOME_ONLY | 200 | 404 | skip:empty | title:品书吧_书友最值得收藏的网络小说阅读网 |
| SRC-3824 | ENCODING | 🎉全本小说⑨ | HOME_ONLY | 200 | ERR:dns_error | skip:empty | title:全本小说网_书友最值得收藏的网络小说阅读 |
| SRC-3859 | ENCODING | 🚬 肉书屋 | BLOCKED | 503 | 503 | 503 |  |
| SRC-4140 | ENCODING | 🎉 心情小说② | HOME_ONLY | 200 | 404 | skip:empty | title:心情小说_全本小说无弹窗免费阅读 |
| SRC-4202 | ENCODING | 🎉星月书吧② | HOME_ONLY | 200 | 503 | skip:empty | title:星月书吧_书友最值得收藏的网络小说阅读网 |
| SRC-4259 | ENCODING | 💦柚子小说 | HOME_ONLY | 200 | 503 | skip:empty | title:柚子小说网_书友最值得收藏的免费小说阅读 |
| SRC-4315 | ENCODING | 🍑 指尖豆蔻文学网 | DEAD | ERR:timeout | ERR:timeout | skip:empty |  |
| SRC-4317 | ENCODING | 🎉指尖豆蔻 | DEAD | ERR:dns_error | ERR:dns_error | ERR:dns_error |  |
| SRC-0291 | WEBVIEW | 海棠书屋2 | BLOCKED | 503 | 503 | skip:empty |  |
| SRC-1274 | WEBVIEW | 奇米动漫 | OK | 200 | 200 | skip:not_needed | title:Redirecting... type:2 |
| SRC-1946 | WEBVIEW | 123读书 | HOME_ONLY | 200 | skip:needs_js | skip:needs_js | title:123读书网-123读小说网 |
| SRC-1979 | WEBVIEW | 武林中文网 | BLOCKED | 503 | skip:needs_js | 503 |  |
| SRC-2367 | WEBVIEW | 🎉玩吧小说 | BLOCKED | 503 | skip:needs_js_in_options | skip:empty |  |
| SRC-2920 | WEBVIEW | 我爱电影(搜索+发现) | BLOCKED | 503 | ERR:timeout | 503 |  |
| SRC-4350 | WEBVIEW | 🚬 秋日蝉鸣 | BLOCKED | 503 | 503 | 503 |  |
| SRC-0324 | LOGIN | 移动阅读 | HOME_ONLY | 200 | skip:needs_js | skip:explore_json_parse_error |  |
| SRC-0355 | LOGIN | 💰书耽 | OK | 200 | 200 | skip:not_needed | title:书耽官网_最新最全的耽美小说，同人小说， |
| SRC-0393 | LOGIN | 💵 香网排行 | OK | 200 | 200 | 200 | title:免费小说下载-无弹窗全本阅读-香网言情小 |
| SRC-0806 | LOGIN | 笔趣阁⑤ | OK | 200 | 200 | skip:not_needed |  |
| SRC-1476 | LOGIN | 无cp交流网 | HOME_ONLY | 200 | 404 | 404 | title:韩K联直播_韩K联免费直播观看_2026 |
| SRC-1867 | LOGIN | 💵 海棠文学 | DEAD | ERR:timeout | ERR:timeout | skip:explore_json_parse_error |  |
| SRC-2651 | LOGIN | 咪咕阅读 | OK | 200 | 200 | skip:not_needed | title:咪咕悦看 |
| SRC-2797 | LOGIN | 铅笔小说 | BLOCKED | 503 | ERR:timeout | ERR:timeout |  |
| SRC-3105 | LOGIN | 笔趣阁⑨⑧ | HOME_ONLY | 200 | 503 | skip:empty | title:新笔趣阁-全文免费阅读网 |
| SRC-3416 | LOGIN | ㊣ 黑岩阅读 #一程1101 | OK | 200 | 200 | skip:not_needed | title:黑岩网-小说阅读网\|好看的小说\|小说 |
| SRC-3473 | LOGIN | ㊣ 话本小说 #一程1101 | OK | 200 | ERR:timeout | 200 | title:话本小说官网 - 同人文、原创小说免费在 |
| SRC-3768 | LOGIN | a💰起点🌸♀女频▪流▪❤️❤️🔎 | DEAD | 202 | 202 | 202 |  |

## 5. 说明与后续

- 主选按分层满足 S2-A 配额（5/8/3/1/2/1）；`HOME_ONLY` 表示首页可达但 search/explore 未能静态验证，只有在 OK 源不足时才用于补位。
- `BLOCKED` 多为 403/429/503 或 Cloudflare/验证页；按合规红线不做绕过，直接换候补。
- `DEAD` 含 DNS 失败、连接失败、超时、非 2xx；历史归档源中占比可能较高，属预期（S0 已声明不承诺源长期可用）。
- 下一步（S2 harness）：对主选 20 源用测试目标完成「搜索 → 详情 → 目录 → 正文前 3 段」，逐源记录 PASS/PARTIAL/FAIL 与失败归因，并写入 `docs/plan/spike-reports/S2.md`。

## 6. 人工复核与锁定决策（2026-12-22）

**统计口径**：共预检 179 个候选源（覆盖各层全部或大部分可用源）——OK 46（25.7%）、HOME_ONLY 25（14.0%）、BLOCKED 61（34.1%）、DEAD 47（26.3%）。`BLOCKED` 中大量为 403/503 或 Cloudflare/验证码页（数据中心出口 IP 被风控的典型表现），不排除在家庭网络/真机环境可达；按合规红线不做任何绕过，统一留作候补并如实记录。

**最终 20 个主选（5 STATIC + 8 JS + 3 JSON + 1 ENCODING + 2 WEBVIEW + 1 LOGIN）**

| 分层 | 主选 |
|---|---|
| STATIC（5） | SRC-0272 古龙武侠网、SRC-0553 123言情网、SRC-0607 三九阅读、SRC-2325 书海阁③、SRC-3850 格格党④ |
| JS（8） | SRC-0009 QB女生、SRC-0118 中文万维、SRC-0840 八一中文⑪、SRC-0966 飞速小说、SRC-1146 读书阁网、SRC-1301 群小说网、SRC-1462 女生文学、SRC-1760 米读小说 |
| JSON（3） | SRC-0236 笔书阁❶、SRC-0327 文趣阁、SRC-2584 小说大全 |
| ENCODING（1） | SRC-3164 笔仙阁（搜索为 GB2312 POST） |
| WEBVIEW（2） | SRC-1946 123读书（HOME_ONLY，搜索/发现均需 JS）、SRC-1274 奇米动漫（OK，type 2） |
| LOGIN（1） | SRC-2651 咪咕阅读 |

相对自动排序主选的调整（全部仍为预检 OK 源）：剔除成人向名站（神书网、书书屋）、与阅读无关的站点（英语资源技巧、百度图片）、非常规源（百度图片等）；JS 层补入 1301/1462 等更典型的「搜索或发现依赖 JS」的源以覆盖 `java.ajax`/`webView` 之外的真实脚本路径。

**候补（按层，均取自预检 OK / HOME_ONLY 源）**

| 分层 | OK 候补（前 5） | HOME_ONLY 候补（前 5） |
|---|---|---|
| STATIC | SRC-1545 奇书网、SRC-1870 疯读小说、SRC-2339 搜小说、SRC-2711 爱奇艺文学、SRC-3834 去读读 | SRC-0228、SRC-1143、SRC-1411、SRC-1424、SRC-1952 |
| JS | SRC-0006 API-2、SRC-3147 笔趣阁⑪⑥、SRC-3942 小刀阅读、SRC-0371、SRC-0737 | SRC-0640、SRC-2926、SRC-3518、SRC-4314 |
| JSON | 无（全量仅 3 个 OK，已全部选入） | SRC-0480 小说大全 |
| ENCODING | SRC-0479 3Q读书、SRC-1282 棋子小说网、SRC-0608、SRC-0948 | SRC-2973、SRC-3717、SRC-3824、SRC-4140 |
| WEBVIEW | 无（全量 7 个仅 1 OK + 1 HOME_ONLY，已全部选入） | — |
| LOGIN | SRC-3416 黑岩阅读、SRC-0393 香网排行、SRC-0806 笔趣阁⑤、SRC-0355 书耽、SRC-3473 话本小说 | SRC-0324、SRC-1476、SRC-3105 |

**风险与限制（需带入 S2 报告）**

1. **WEBVIEW 层无候补**：全量 4458 条中主标签或 `strata_all` 含 WEBVIEW 的仅 7 条（全部在快照内）；预检后 5 条 BLOCKED（503/403/超时），可用仅 SRC-1274（OK，但 `bookSourceType=2`，动漫/视频类站点，非文本阅读）与 SRC-1946（首页 200，搜索与发现均为 `@js:`，需 Android WebView 通道）。S2-A 的「WebView 2 源 ≥ 1/2」只能由这两源承担，且 SRC-1946 必须靠 `java.ajax`/`java.webView` 走通搜索页的 JS 逻辑（无登录、无验证码）。**若 S2 实测 0/2，应按 PLAN-001 退路 B 如实记录，不得放宽口径。**
2. **JSON 层无 OK 候补**：3 个主选用尽全部 OK 源，仅 SRC-0480（HOME_ONLY，search 返回 401）为候补；若主选站点失效，退路是把 JSON 目标改为「LOGIN 且含 @json 的源」（全量 13 条 JSON+LOGIN 交叠，见 `strata_all`），或在 S2 报告记为站点不可用（不计引擎失败）。
3. **预检的局限**：只验证目标 URL 返回 2xx 非挑战页，不验证规则求值是否命中书籍、不执行 JS、不验证 POST 返回是否包含结果列表（如 SRC-0272/0553/0607 的搜索页 200 但内容需 S2 用规则求值确认）；因此 S2 执行时每个主选还要按「搜索 → 详情 → 目录 → 正文前 3 段」逐环节判定 PASS/PARTIAL/FAIL，FAIL 时优先复用第 3 节的候补替换并记录。
4. **源站时效**：历史归档源整体失效率高（本环境 DEAD+BLOCKED ≈ 60%），这是 S0 已声明的预期；预检结果只代表 2026-12-22 本环境快照，S2 开跑前建议用 S2 harness 直连复核一次。

**S2 直接使用的输入**：`docs/compat/corpus/20261222-200/s2-candidates.json`（主选/候补/全部 179 源的预检结果与来源信息）；逐源细节（search/explore URL、状态码、字节数、耗时、题目）在本地 `corpus/reports/s2-precheck/raw.json`（gitignored，含书源触发 URL 与响应摘要，不入库）。
