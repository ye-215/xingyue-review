# XY-TEST-004：XY-PLAN-026 桌面端测试清单与 Linux 虚拟显示验收方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-TEST-004 |
| 日期 | 2026-12-30 |
| 依据 | `XY-PLAN-026 v1.0`、`XY-SPEC-004 §8`、`XY-IMPL-073`、`XY-IMPL-074`、`XY-TEST-001` |
| 适用范围 | Windows 真机（最终验收）与 Linux 桌面构建（`Xvfb + openbox + xdotool + import` 自动化/半自动化验收） |
| 状态 | 清单已建立；Linux 构建成功并完成首轮虚拟显示实测（见 `XY-IMPL-075`）；Windows 真机与其余条目待执行 |

> 说明：Linux 构建用于提前验证 UI、双页渲染、背景、设置/状态流转和交互回归；**不能替代** Windows 工作区/DPI/跨屏/PE 运行验收。所有测试须使用隔离数据目录（`XINGYUE_DATA_DIR=<临时目录>`），不得污染用户真实书库。

---

## 1. 测试环境与准备

### 1.1 运行环境矩阵

| 环境 | 用途 | 必须/可选 |
|---|---|---|
| Linux 虚拟显示：`Xvfb :99 -screen 0 1920x1080x24` + `openbox` + `LIBGL_ALWAYS_SOFTWARE=1` | 运行 GitHub Linux 构建产物，截图与自动点击 | 本次必须 |
| Windows 10/11，1920×1080 @125%（另测 100%/150%） | 首次窗口、工作区、DPI、真实任务栏/多屏 | 最终必须 |
| Windows 1366×768 / 1280×720 | 小屏工作区 90% 收缩与最小窗口 | 建议 |
| Linux 1920×1080 与窄窗口（<840 逻辑宽） | 双页/窄宽回退/滚动模式禁用 | 本次必须 |

### 1.2 测试数据

- 一份本地 TXT 长书（至少 50 章，用于跨章、目录、搜索、书签、翻页与缓存占位）。
- 一份含插图/缺字/繁简切换内容的书（检查排版与字体回退，不要求专门造图）。
- 旧 `window-state.conf` 样本：
  - v1 默认尺寸 `1280×800`（验证迁移为新默认并保留 `route`/导航）；
  - v1 自定义尺寸（验证保留尺寸并居中）；
  - v2 合法位置、屏幕外位置、最大化状态样本。
- `reader.settings` 旧 JSON（不含新三字段）与含新字段样本。

### 1.3 启动与隔离命令（Linux）

```bash
export DISPLAY=:99
Xvfb :99 -screen 0 1920x1080x24 >/tmp/xvfb.log 2>&1 &
openbox >/tmp/openbox.log 2>&1 &
mkdir -p /tmp/xy-test-data
XINGYUE_DATA_DIR=/tmp/xy-test-data LIBGL_ALWAYS_SOFTWARE=1 \
  ./xingyue-reader-desktop >/tmp/xy-run.log 2>&1 &
```

截图：`import -window root /tmp/xy-test/step-xx.png`；窗口几何：`xdotool search --name 星阅 getwindowgeometry --shell`。

> GitHub 构建已改为按需触发（`XY-IMPL-076`）：普通 `task/**` 提交只跑 `ci`；需要产物时手动触发 `gh workflow run linux-build.yml --ref <分支>` / `gh workflow run windows-build.yml --ref <分支>`，或推送 `build-linux-*`/`build-win-*`/`v*` 标签。产物仍发布到 `linux-build-latest`/`windows-build-latest` 预发布资源。

### 1.4 证据与判定口径

- “通过”必须附：命令/操作步骤、截图或窗口几何/日志、结果数字；缺证据标 🟡，不写“预计通过”。
- 缺陷分级：P1 阻断主流程/崩溃/数据损坏；P2 功能不符合方案或明显视觉错误；P3 体验/边界/文案问题。
- 所有验收结果最终回写 `XY-IMPL-075`（测试记录）并在 `XY-SPEC-004 §8` 逐项勾选；未测项保持未勾选。

---

## 2. 构建产物与静态检查（T-BUILD）

| 编号 | 检查项 | 步骤 | 预期/通过标准 | 环境 |
|---|---|---|---|---|
| T-BUILD-01 | 工作流成功 | 核对 GitHub Actions `linux-build` / `windows-build` run，commit 与分支一致 | 结论 `success`，无跳过关键步骤 | GitHub |
| T-BUILD-02 | 产物完整性 | 下载 tar.gz/exe、`SHA256.txt`、`VERSION.txt`；解压并核对文件清单 | 文件齐全；二进制可执行/PE 有效；VERSION 含 commit/版本 | Linux |
| T-BUILD-03 | 哈希校验 | `sha256sum` / `Get-FileHash` 对比 `SHA256.txt` | 一致 | Linux/Windows |
| T-BUILD-04 | 二进制依赖 | `file`、`ldd`（Linux）；PE 头/导入 DLL（Windows exe） | Linux 无非预期缺失库（仅系统 GL/X11/fontconfig 等）；Windows PE x64 导入合理 | Linux |
| T-BUILD-05 | 启动/退出 | 隔离目录启动，等待进入主窗口，正常关闭 | 主窗口出现，无 panic；日志无致命错误；退出码 0 | Linux |
| T-BUILD-06 | 可重复启动 | 第二次启动读取已保存状态 | 正常启动，不重复初始化失败/不报错 | Linux |

## 3. 窗口尺寸、位置与状态文件（T-WIN）

| 编号 | 检查项 | 步骤 | 预期/通过标准 | 环境 |
|---|---|---|---|---|
| T-WIN-01 | 首次默认尺寸 | 清空 `window-state.conf` 启动 | 内容区约 `1050×660` 逻辑像素（Linux 无工作区时按默认）；窗口完整可见 | Linux/Windows |
| T-WIN-02 | 1080p@125% 居中缩放 | Windows 1920×1080@125% 首次启动 | 外框约 `1312×825` 物理像素；工作区内居中，不压任务栏/不超出屏幕 | Windows |
| T-WIN-03 | 小屏收缩 | Windows 1366×768/1280×720 或缩小工作区启动 | 窗口按工作区约 90% 收缩，不溢出；内容可用 | Windows |
| T-WIN-04 | 最小尺寸 | 拖拽缩小到最小 | 约 `720×520` 下限；不出现负宽/空白/重叠 | Linux/Windows |
| T-WIN-05 | `window-state.conf` v2 写入 | 修改大小/位置后正常退出，打开配置文件 | 写入 `version=2`、宽高、位置、`scale_factor`、`maximized`、导航字段；数值合理 | Linux/Windows |
| T-WIN-06 | 恢复大小/位置 | 移动并调整大小→退出→启动 | 恢复上次普通尺寸和位置；不跑到屏幕外 | Linux/Windows |
| T-WIN-07 | 最大化/还原 | 最大化→退出→启动→还原 | 启动保持最大化；还原回最大化前普通尺寸（不把最大化尺寸写回普通尺寸） | Linux/Windows |
| T-WIN-08 | 越界修复 | 手工写 v2 屏幕外坐标（如 x=99999）启动 | 被拒绝并回到主工作区居中 | Linux/Windows |
| T-WIN-09 | 最小可见阈值 | 写部分可见坐标（至少 `120×48` 物理像素可见） | 接受；小于阈值则拒绝居中 | Windows（Linux 可验证逻辑） |
| T-WIN-10 | v1 默认迁移 | 旧 `1280×800 ±2%` 无位置状态启动 | 迁移为新默认 `1050×660` 并居中；原 `route`/导航保留 | Linux/Windows |
| T-WIN-11 | v1 自定义保留 | 旧 `1100×700` 无位置状态启动 | 保留尺寸、clamp 后居中；导航保留 | Linux/Windows |
| T-WIN-12 | 损坏状态容错 | 写入非法文本/缺字段配置启动 | 回退默认，不崩溃；下次保存写回合法 v2 | Linux |
| T-WIN-13 | 启动无闪退 | 连续启动/关闭 3 次，切换主题/书名 | 进程稳定，设置与窗口状态不丢失 | Linux |

## 4. 阅读背景与主题（T-BG）

| 编号 | 检查项 | 步骤 | 预期/通过标准 | 环境 |
|---|---|---|---|---|
| T-BG-01 | 四主题入口 | 阅读页→设置→主题，依次切换米白/护眼/墨夜/豆沙 | 四项可选，选中态明确，切换即时刷新 | Linux/Windows |
| T-BG-02 | canonical 色值 | 对每个主题截图，取页图外侧壳底与页内边缘像素（避开文字/阴影） | 米白 `#F5EFE3`、护眼 `#F2E8D5`、墨夜 `#121417`、豆沙 `#F0E2DC`；色差在容差内（建议 ΔRGB≤2，阴影/抗锯齿处除外） | Linux/Windows |
| T-BG-03 | 单页无两侧色差 | 单页阅读，页图两侧留白可见 | 页图与壳底无明显异色条/拼接边 | Linux/Windows |
| T-BG-04 | 双页无底色残留 | 双页+隐藏页缝/隐藏边界分别截图 | 页间与边缘不露出旧底色异色条 | Linux/Windows |
| T-BG-05 | 主题卡/设置页一致 | 查看主题色块、设置面板强调色、阅读设置背景 | 主题卡色块与 canonical 一致；非阅读页 token 不回归 | Linux |
| T-BG-06 | 重启保留 | 切到护眼/豆沙→退出→启动打开同书 | 主题保持，背景一致 | Linux/Windows |

## 5. 视图模式与排版设置 UI（T-SET）

| 编号 | 检查项 | 步骤 | 预期/通过标准 | 环境 |
|---|---|---|---|---|
| T-SET-01 | 入口与文案 | 阅读页→阅读设置→排版 | 顶部有「视图模式」分段按钮：`单页`/`双页`；下方有「隐藏页缝」「隐藏纸张边界」；不出现“页面模式”字样 | Linux/Windows |
| T-SET-02 | 默认状态 | 新数据目录首次打开 | 默认单页；两个装饰按钮禁用并有说明/弱化态 | Linux/Windows |
| T-SET-03 | 双页激活 | 点击「双页」 | 立即保存并重排为双页；双页高亮；两个装饰按钮可用 | Linux/Windows |
| T-SET-04 | 装饰按钮独立 | 双页下分别点「隐藏页缝」「隐藏纸张边界」及组合 | 各自只影响页缝/边界；可叠加；再次点击恢复；按钮激活态正确 | Linux/Windows |
| T-SET-05 | 装饰即时无重排 | 双页下快速点两开关 5 次，观察页图与文字位置/截图 | 仅装饰变化，无整页闪白/重排/滚动位置跳变；页面内容位置不变 | Linux/Windows |
| T-SET-06 | 滚动模式禁用 | 翻页模式切「上下滚动」，再进入排版 | 视图模式与两个装饰按钮均禁用并说明；保存值不被改写；滚动层保持单页 | Linux/Windows |
| T-SET-07 | 窄宽回退 | 双页偏好下把窗口缩到 <840 逻辑宽 | 自动回退单页并显示回退提示；`reader-view-narrow` 有效；拉宽自动恢复双页；保存偏好仍为双页 | Linux/Windows |
| T-SET-08 | 重置默认 | 双页+两装饰开启后点「重置阅读设置」 | 恢复单页、装饰关闭、其他排版字段回默认；界面与持久化同步 | Linux/Windows |
| T-SET-09 | 重启持久化 | 设置双页/隐藏页缝后退出重启 | 视图与装饰设置保持，页面以双页打开 | Linux/Windows |
| T-SET-10 | 旧设置兼容 | 使用不含新三字段的旧 `reader.settings` 启动 | 默认单页/不隐藏，不报错；保存后含新字段 | Linux |
| T-SET-11 | 保存失败回退（可选） | 将设置目录临时设为只读后切换装饰/视图 | 报可读错误，界面保持旧值，不崩溃（不产生半更新状态） | Linux/Windows（可选） |
| T-SET-12 | 设置页滚动/裁切 | 窄宽窗口打开排版子页 | 按钮不重叠、不被截断，可滚动触达；提示文案完整 | Linux/Windows |

## 6. 双页排版与渲染（T-SPREAD）

| 编号 | 检查项 | 步骤 | 预期/通过标准 | 环境 |
|---|---|---|---|---|
| T-SPREAD-01 | 双页视口尺寸 | 1050×660 下双页，读取页图尺寸/截图量测 | 单页排版宽约 487 逻辑像素（按方案公式 `floor((min(w-48,1268)-28)/2)`）；两页等宽 | Linux/Windows |
| T-SPREAD-02 | 页缝/纸张边界视觉 | 双页默认（不隐藏）截图 | 28px 页缝+1px 中线；每页 1px 纸张边界+轻阴影；层次清晰不重叠文字 | Linux/Windows |
| T-SPREAD-03 | 配对规则 | 翻到第 1/2、3/4、5/6 页 | 始终按 `2k`（左）`2k+1`（右）成对；不出现 2/3、4/5 配错 | Linux/Windows |
| T-SPREAD-04 | 末页单页 | 跳到最后一页（总页数奇数/偶数各测） | 只有左页时右页留空/不显示残页；页码 `第 N / N 页`；偶数末跨页显示 `第 N-1–N / N 页` | Linux/Windows |
| T-SPREAD-05 | 页码格式 | 双页首页/中间/末页切换 | 普通跨页 `第 1–2 / N 页`；末单页 `第 N / N 页`；不出现重复/跳号 | Linux/Windows |
| T-SPREAD-06 | 翻页步进 | 双页下点下一页/上一页/方向键/滚轮（按现有绑定） | 一次前进/后退 2 页；不跳单页；首页/末页边界不越界 | Linux/Windows |
| T-SPREAD-07 | 单↔双切换锚点 | 单页停在中段某句→切双页；再切回单页 | 锚点保留在同一句附近；不回到章首/乱跳 | Linux/Windows |
| T-SPREAD-08 | 切章/退出重进 | 双页翻到下一章/上一章；退出阅读再进 | 页码与锚点恢复正确；双页仍成对 | Linux/Windows |
| T-SPREAD-09 | 右页缓存原图 | 双页观察右页→切回单页→再切双页 | 右页原图正常显示，不丢失/不闪缩略图卡死（`XY-IMPL-073` 修复项） | Linux/Windows |
| T-SPREAD-10 | 缩略占位升级 | 双页快速连续翻 10 次后停在某跨页 | 先占位后升级为清晰原图；无旧右页串帧；无空白常驻 | Linux/Windows |
| T-SPREAD-11 | 排版设置变更 | 双页下改字号/行距/段距/字距/首行缩进 | 立即重排为新的双页，仍按 2k/2k+1 成对，锚点合理 | Linux/Windows |
| T-SPREAD-12 | 字体/主题切换 | 双页下切换字体、主题 | 双页布局不破，颜色/字形正确 | Linux/Windows |
| T-SPREAD-13 | 窗口 resize | 双页下缓慢调整宽度由大到小再拉宽 | 页宽随有效区域变化；<840 回退单页；恢复双页不丢状态 | Linux/Windows |
| T-SPREAD-14 | 图片/缺字内容 | 打开含图片或特殊字符章节（双页） | 图片/占位不跨页错位，不裁切；无 panic | Linux/Windows |

## 7. 选区、查词、书签、搜索、目录、进度（T-INT）

| 编号 | 检查项 | 步骤 | 预期/通过标准 | 环境 |
|---|---|---|---|---|
| T-INT-01 | 左页选词/查词 | 双页下长按/拖选左页词语并查词 | 选区与高亮位置正确；词典浮层命中该词 | Linux/Windows |
| T-INT-02 | 右页选词/查词 | 双页下长按/拖选右页词语并查词 | 选区坐标正确（不偏移到左页）；词典命中正确 | Linux/Windows |
| T-INT-03 | 跨页拖选边界 | 从左页拖到右页/右页拖到左页 | 不选中另一页正文；选区限制在起始页（边界钳制符合首版同页约定） | Linux/Windows |
| T-INT-04 | 选区清理 | 翻页/切换单双页/切章后观察选区 | 旧选区清除，不残留在新页 | Linux/Windows |
| T-INT-05 | 右页书签 | 双页停右页某页，添加书签→退出→从书签打开 | 落回包含该页的跨页（`floor(page/2)` 语义），页码/高亮正确 | Linux/Windows |
| T-INT-06 | 目录跳转 | 双页下打开目录，跳不同章节 | 落到目标章节首个跨页；双页成对；页码刷新 | Linux/Windows |
| T-INT-07 | 搜索定位 | 双页下搜索当前章关键词，点第 1 个/中间/最后一个结果 | 落到正确跨页，目标可见；页码正确 | Linux/Windows |
| T-INT-08 | 进度比例 | 双页翻到 25%/50%/末页，看底栏进度/页码 | 进度与章节位置递增且合理；末页为 100% | Linux/Windows |
| T-INT-09 | 上下章边界 | 双页在章首页点上一页/章末点下一页 | 切章行为符合单页既有语义；不卡死/不跳 4 页 | Linux/Windows |
| T-INT-10 | 阅读设置/弹层打开关闭 | 双页下打开设置/搜索/缓存/书签浮层，Esc/点外关闭 | 浮层正常；关闭后双页画面不重置、不丢位置 | Linux/Windows |

## 8. 稳定性、性能与回归（T-REG）

| 编号 | 检查项 | 步骤 | 预期/通过标准 | 环境 |
|---|---|---|---|---|
| T-REG-01 | 快速翻页稳定性 | 双页连续翻 50 次（含跨章），观察日志/进程 | 无 panic/崩溃；日志无致命错误；画面最终正确 | Linux/Windows |
| T-REG-02 | 内存占用 | 启动后、连续翻页 50 次后读取 RSS（`ps`/任务管理器） | 无持续线性上涨/失控（相对基线不翻倍；记录实测值供参考） | Linux/Windows |
| T-REG-03 | CPU/帧时观感 | 双页翻页、开关装饰、拖窗口 | 无明显卡顿；开关装饰单帧级响应（记录主观/耗时） | Linux/Windows |
| T-REG-04 | 启动耗时 | 冷启动到主窗口可见计时（Linux `time`/日志；Windows 秒表） | 记录实测值；不出现长时间无响应/白屏 | Linux/Windows |
| T-REG-05 | 书架回归 | 打开书架、切书、改排序/布局 | 正常显示/交互，无错位 | Linux/Windows |
| T-REG-06 | 发现/订阅回归 | 打开发现、订阅页、切换分类 | 页面正常，无空白/崩溃 | Linux/Windows |
| T-REG-07 | 导入/缓存回归 | 导入 TXT、打开缓存设置/离线缓存浮层 | 正常弹层/设置/按钮；无报错崩溃 | Linux/Windows |
| T-REG-08 | 维护页/存储 | 打开维护页数据与存储 | 显示正常，无回归 | Linux/Windows |
| T-REG-09 | 日志隐私/错误文案 | 检查 `/tmp/xy-run.log` 与界面错误提示 | 不泄露路径敏感信息/不出现英文栈；错误文案可读中文 | Linux/Windows |
| T-REG-10 | 退出清理 | 关闭窗口，检查进程/锁文件/窗口状态文件 | 进程正常退出；状态文件完整；单实例锁释放 | Linux/Windows |
| T-REG-11 | 网络书源导入 | 书源管理→导入书源输入 http(s) 地址（支持粘贴 JSON、本地文件或网络地址）导入网络书源→列表/DB 校验→发现页搜索→书籍详情→加入书架→阅读章节正文与内嵌图片 | 导入成功且列表/DB 出现该源；搜索、详情、目录、正文、图片均经网络抓取成功（HTTP 200），阅读页文字与图片正常显示，无崩溃/空白 | Linux/Windows |
| T-REG-12 | 发现分类书单全链路 | 发现页点击带发现规则的书源（出现分类）→点击分类（出现小说列表）→点击小说进入详情→加入书架→开始阅读→打开目录跳转章节→点「下一章」 | 书源显示分类；分类返回小说列表（HTTP 200）；详情/目录/正文抓取成功；加入书架提示已写入章节；目录列出章节并可跳转；下一章切到目标章且正文正常显示，无空白/崩溃 | Linux/Windows |
| T-REG-13 | 搜索小说全链路 | 发现页搜索输入关键词→出现小说搜索结果→点击目标小说进入详情→加入书架→开始阅读→下一章 | 搜索命中目标小说（HTTP 200）；详情/目录/正文加载正常；加入书架写入章节；阅读页正文与下一章正常，无空白/崩溃 | Linux/Windows |
| T-REG-14 | 阅读换源 | 阅读页右上 ⋮→换源→候选面板出现其他启用书源的同名书→点击候选 | 候选列表含其他启用源的同名书；换源后 toast 提示新来源/章数/进度已保留；工具栏来源名、目录 URL、正文均切到新源；DB 旧记录原地更新为新 source_key/book_url、章节替换为新源且不产生重复旧书，进度按标题/索引保留 | Linux/Windows |

## 9. 自动化执行与覆盖映射

### 9.1 Linux 可自动执行（本次）

- `T-BUILD-01~06`：GitHub Linux 构建、下载校验、`file`/`ldd`、隔离启动、重启。
- `T-WIN-01/04/05/06/07/08/10/11/12/13`：窗口状态文件/尺寸/恢复（Linux 无工作区，`T-WIN-02/03/09` 仅验证降级路径，工作区真实验收留 Windows）。
- `T-BG-01~06`：主题切换、截图取色、重启保留。
- `T-SET-01~09/12`：排版 UI 点击、禁用态、窄宽、持久化、重置（通过 `xdotool` + 截图 + `reader.settings` 文件）。
- `T-SPREAD-01~14`：双页视觉、页码、翻页、切换、占位、resize（通过截图/模拟点击/按键与日志）。
- `T-INT-01~10`：尽量用鼠标/键盘驱动；受 UI 元素坐标影响的项目标注“可手动复核”。
- `T-REG-01~14`：回归与稳定性，记录日志、RSS、启动耗时；`T-REG-11~14` 在线书源链路需本地 HTTP 夹具（导入、发现分类、搜索、换源）。

### 9.2 仅 Windows 真机可闭环

- Windows 工作区查询（`GetMonitorInfoW`/`GetDpiForMonitor`）、1080p@125%/150%、多显示器/跨屏 DPI、任务栏边界、PE 实际启动与 Windows 对话框/字体渲染。
- `T-SPREAD-14` 真实中文字体/系统字体回退在 Windows 的表现差异。

### 9.3 与 `XY-SPEC-004 §8` 对应关系

| `XY-SPEC-004 §8` 验收项 | 覆盖用例 |
|---|---|
| 首次窗口 | T-WIN-01～13 |
| 工作区能力 | T-BUILD-04、T-WIN-01～03（Windows 必须） |
| 阅读背景 | T-BG-01～06 |
| 视图模式 UI | T-SET-01～12 |
| 双页渲染 | T-SPREAD-01～14 |
| 装饰开关 | T-SET-04/05、T-BG-04 |
| 交互边界 | T-SET-06/07、T-INT-01～10、T-SPREAD-07/08/10 |
| 契约/门禁/原型 | T-BUILD-01～04、CI 静态门禁与单测记录 |

## 10. 缺陷记录模板

```text
编号：LINUX-xxx / WIN-xxx
关联用例：T-XXX-xx
环境：Linux Xvfb/openbox 或 Windows 版本 + 分辨率缩放
构建：commit + SHA256
步骤：
预期：
实际：
证据：截图路径 / 日志片段 / 配置文件片段
严重级别：P1/P2/P3
```

## 11. 结论口径

- 只有完成对应证据收集并回写 `XY-IMPL-075` 后，才可将 `XY-SPEC-004 §8` 对应项勾选。
- Linux 测试可关闭“代码在 Linux 桌面渲染/交互层是否正常”的风险，但不会替代 Windows 真机；最终 `XY-PLAN-026` 关闭仍需 Windows 真机结果。

## 12. 2026-12-30 Linux 补充实测回填

- 构建/环境：`build-linux-011`（commit `fce5c6c`）、`/tmp/xy11build/xingyue-reader-desktop`、隔离数据目录 `/tmp/xy13test/data`、Xvfb `:101` + openbox；证据 `docs/test/evidence/linux-gui-20261230/xy-test-004/`（24 张截图），过程见 `XY-IMPL-079 §6`、`XY-TEST-005 §5`。
- 本轮通过：T-BG-01（四主题切换）、T-BG-06（护眼重启保留）、T-SET-01/02/03（单页/双页与装饰按钮状态）、T-SET-06（滚动模式入口与进度显示）、T-SET-09（双页重启保留）、T-SPREAD-06（双页翻页步进 1-2→3-4/4）、T-SPREAD-11（字号 17→19px 重排为 1/5 屏再还原）、T-INT-06（目录跳转第 1 章）、T-INT-07（搜索当前章关键词跳转）、T-INT-10（阅读菜单与设置/主题/排版/翻页浮层）、滚动模式增量（23.0%/字符 301/1310）、滚动模式选区与查词浮层、T-INT-05（分页模式书签添加与跳回）。
- 本轮失败：T-INT-05 滚动模式书签——滚到偏移 262 添加书签后摘录错误取成页首「第 1 段」，切章后跳转提示「未找到书签摘录，已定位到章节开头」并回 0.0%；登记为 `LINUX-006`（P1），已由 `1da89e6` 修复并补桌面单测，待下次 Linux 构建或 Windows 真机 GUI 复验。
- 未逐项执行：T-BG-02/03/04/05、T-SET-04/05/07/08/10/11/12、T-SPREAD-01/02/04/05/07/09/10/12/13/14、T-INT-01～04/08/09、T-REG-01～10 及全部 Windows 真机项（T-WIN、PE、WebView2）；T-SET-07/T-SPREAD-13 窄宽回退沿用 `XY-IMPL-075` 通过记录，不重复宣称。
- 结论口径不变：Linux 补充实测通过项不替代 Windows 真机验收；`XY-PLAN-026` 最终关闭仍以 Windows 真机结果为准。

## 13. 2026-12-30 第二轮 Linux 补充实测（双页视觉 / 选区 / 回归）

- 构建/环境：仍使用 `build-linux-011`（commit `fce5c6c`），二进制 `/tmp/xy11build/xingyue-reader-desktop`，隔离数据目录 `/tmp/xy13test/data`，Xvfb `:101` + openbox；本轮按用户要求不重新构建 Linux 版本。新增证据 `docs/test/evidence/linux-gui-20261230/xy-test-004/25_*.png`～`49_*.png`（25 张）。
- 承接：本节点补测 §12 中未逐项执行的 `T-BG-02/03/04/05`、`T-SET-04/05/08`、`T-SPREAD-01/02/04/05/07/09/10/12`、`T-INT-01～04/08/09`、`T-REG-01～06/09/10` 中可在现有 Linux 构建上验证的部分；T-SET-07/T-SPREAD-13 窄宽回退沿用 `XY-IMPL-075` 通过记录，不重复宣称。

| 编号 | 本轮实测 | 结果 | 证据 |
|---|---|---|---|
| T-BG-02 | 四主题页内/壳底像素采样 | ✅ 米白 `#F5EFE3 (245,239,227)`、护眼 `#F2E8D5 (242,232,213)`、墨夜 `#121417 (18,20,23)`、豆沙 `#F0E2DC (240,226,220)` 均与 canonical 精确一致 | `06_theme_eye.png`～`08_theme_bean.png`、`29_spread_theme_ivory_hidden.png` |
| T-BG-03 | 单页页图与两侧壳底比较 | ✅ 四主题单页页内/侧边/壳底主色一致，无拼接色条 | `06_theme_eye.png`～`08_theme_bean.png`、`49_after_restart_open.png` |
| T-BG-04 | 双页隐藏页缝、隐藏边界及组合 | ✅ 单隐页缝无 1px 中线；两项均隐后页间区域纯 shell 底色（护眼 `(242,232,213)`、米白 `(245,239,227)`），无旧底色异色条 | `26_hide_seam.png`、`27_hide_both.png`、`29_spread_theme_ivory_hidden.png` |
| T-BG-05 | 主题卡色块与设置页 token | ✅ 四卡色块分别命中 canonical；设置面板保持 UI token `#F4EBDA`，未污染阅读页背景 | `28_theme_cards_canonical.png` |
| T-SET-04 | 双页分别隐藏页缝/边界/组合与恢复 | ✅ 各自独立生效、可叠加、再次点击恢复；按钮激活态正确 | `26_hide_seam.png`、`27_hide_both.png` |
| T-SET-05 | 装饰开关即时无重排 | ✅ 切换页缝/边界时页数、文字坐标、页码不变，无闪白/滚动跳动 | `55_spread_first.png`、`59_hide_seam.png`、`61_hide_both.png` |
| T-SET-08 | 重置阅读设置 | ✅ 恢复单页、隐藏页缝/边界关闭且禁用，字号 17px、字距 0、行距 1.60、段距 0.50em、首行缩进 2 字、左对齐；重启后保持单页默认 | `30_reset_defaults.png`、`49_after_restart_open.png` |
| T-SPREAD-01 | 1050×660 双页页宽量测 | ✅ 左右页容器各约 486px、页间距约 28px，符合方案约 487 逻辑像素口径 | `25_spread_page_width_seam.png` |
| T-SPREAD-02 | 页缝/纸张边界视觉 | ✅ 28px 页缝居中 1px 中线（护眼 `(210,192,165)`），每页 1px 边界 + 轻阴影，不压文字 | `25_spread_page_width_seam.png` |
| T-SPREAD-03 | 配对规则 | ✅ 正常按 2k/2k+1 成对（1–2、3–4）；7 页章为 1–2、3–4、5–6、7，无错配 | `25_spread_page_width_seam.png`、`37_last_spread_odd_page.png` |
| T-SPREAD-04 | 奇数总页末页单页 | ✅ 7 页章最后一跨页仅左页显示第 7 页，右页留空白纸张；底栏「第 7 / 7 页 · 100.0%」 | `37_last_spread_odd_page.png`、`38_last_spread_footer_7of7.png` |
| T-SPREAD-05 | 页码格式 | ✅ `第 1–2 / 4 页 · 50.0%`、`第 3–4 / 4 页 · 100.0%`、`第 7 / 7 页 · 100.0%`，无重复/跳号 | `25_spread_page_width_seam.png`、`38_last_spread_footer_7of7.png` |
| T-SPREAD-07 | 单↔双切换锚点 | ✅ 单页第 2/3 屏（第 9～15 段）切双页落在包含该页的 1–2 跨页；再切回单页回到第 2/3 屏同一段附近 | `31_spread_anchor_from_single_p2.png`、`32_back_single_anchor_p2.png` |
| T-SPREAD-09 | 右页原图/缓存切换 | ✅ 双页右页（第 7～11 段）→切单页第 2 屏→再切双页，右页正常显示，无空白/缩略图卡死 | `32_back_single_anchor_p2.png`、`33_spread_after_single_cache.png` |
| T-SPREAD-10 | 快速连续翻页占位升级 | ✅ 连续 10 次下一页 + 5 次上一页，最终稳定在 1–2 跨页，无空白页/旧右页串帧 | `34_rapid_10_forward_stable.png`、`35_rapid_5_back_stable.png` |
| T-SPREAD-11 | 行距调整重排（部分） | ✅（部分）字号前轮已测 17→19px；本轮行距 1.60→2.75 后页数 4→7，双页仍按 1–2/3–4/…成对；重置恢复默认 1.60；字距/段距/缩进未逐项 | `36_line_spacing_2_75.png`、`30_reset_defaults.png` |
| T-SPREAD-12 | 双页下切换主题（部分） | ✅（部分）护眼→米白，双页布局/文字位置不变，壳底与页内 `#F5EFE3`；双页下切换字体本轮未测 | `29_spread_theme_ivory_hidden.png` |
| T-INT-01 | 左页选词/查词 | ✅ 长按左页文字出现「复制｜查词」，词典浮层命中选中字「翻」；选区坐标在左页 | `39_left_lookup.png` |
| T-INT-02 | 右页选词/查词 | ✅ 长按右页文字出现操作条，词典浮层命中选中字「定」；选区未偏移到左页 | `40_right_lookup.png` |
| T-INT-03 | 跨页拖选边界 | ✅ 左页拖到右页只选中左页至页末；右页拖到左页只选中右页范围，双向均钳制在起始页 | `41_cross_drag_left_to_right.png`、`42_cross_drag_right_to_left.png` |
| T-INT-04 | 选区清理 | ✅ 选区外单击清除；翻页后新页无旧选区残留 | `43_flip_clears_selection.png` |
| T-INT-08 | 双页进度比例 | ✅ 1–2/4 为 50.0%，3–4/4 为 100.0%，7 页末页为 100.0%，随页码递增且合理 | `25_spread_page_width_seam.png`、`38_last_spread_footer_7of7.png` |
| T-INT-09 | 上下章边界 | ✅ 章末点下一页不跨章也不卡死（与单页语义一致），下一章按钮正常切至第 2 章；末章末页下一页按钮禁用；未出现跳 4 页 | `44_after_50_reg_stress.png` |
| T-REG-01 | 快速翻页/切章稳定性 | ✅ 25 轮“下一页 + 下一章”共 50 次动作，进程存活无 panic，日志仅既有 `xdg desktop settings` 缺失提示，最终停在第 3 章第 3/3 屏 | `44_after_50_reg_stress.png` |
| T-REG-02 | 内存占用 | ✅ 快速翻页前 RSS 179,780 KB → 后 180,036 KB（+256 KB）；另一轮双页快翻前/后均 179,012 KB，无持续上涨 | `ps` 采样（见 `XY-IMPL-079 §7`） |
| T-REG-03 | CPU/帧时观感 | ✅ 双页翻页、装饰开关、快速 50 次操作无明显卡顿；装饰开关即时刷新 | 交互观察 |
| T-REG-04 | 冷启动耗时 | ✅ 截图轮询测得首帧绘制 589ms（窗口创建约 472ms）；`xdotool --onlyvisible` 判定约 14.7s 属窗口管理器可见状态检测延迟，非实际绘制耗时 | `48_restart_paint.png` |
| T-REG-05 | 书架回归 | ✅ 书架卡片/计数/进入阅读正常，无错位 | `45_shelf_regression.png` |
| T-REG-06 | 发现/订阅回归 | ✅ 发现页空态与订阅源列表/文章列表正常显示，无空白/崩溃 | `46_discover_regression.png`、`47_subscription_regression.png` |
| T-REG-09 | 日志隐私/错误文案 | ✅（部分）运行日志无 panic/英文栈/敏感路径，仅有既有 xdg 警告；界面查词空态为中文引导 | `/tmp/xy13test/run5.log`、`39_left_lookup.png` |
| T-REG-10 | 退出清理/重启 | ✅ 关闭进程后重启正常进入书架，锁/数据恢复，无残留窗口；打开同书回到上次第 3 章第 3/3 屏 | `48_restart_paint.png`、`49_after_restart_open.png` |

- **本轮无新增产品缺陷**；未发现需要修改业务代码的问题。
- **本轮未覆盖/部分覆盖**：`T-SPREAD-14`（内置 3 章示例书无图片/特殊字符，需带图片书或另造夹具）；`T-REG-07`（本轮未重跑 TXT 导入与离线缓存浮层）；`T-REG-08`（未重新进入维护页数据与存储区）；`T-SET-10/11/12`；`T-SPREAD-11` 的字距/段距/缩进、`T-SPREAD-12` 的双页切换字体；以及全部 Windows 真机项。
- 结论口径不变：Linux 补充实测通过项不替代 Windows 真机验收；`XY-PLAN-026` 最终关闭仍以 Windows 真机结果为准。

## 14. 2026-12-30 第三轮 Linux 补充实测（排版剩余项 / 字体 / TXT 导入 / 维护页存储 / 设置兼容 / 窄屏 / 图片与缺字）

- 环境：沿用 `build-linux-011`（`fce5c6c`）、Xvfb `:101` + openbox；主数据目录 `/tmp/xy13test/data`；设置兼容夹具 `/tmp/xy15old/data`（由主数据复制后把 `reader.settings` 替换为不含新三字段的旧 JSON）；本地图片源夹具 `http://127.0.0.1:8765`（`source2.json` + `/search.html`、`/book/1/index.html`、`/toc/1/index.html`、`/chapters/1.html`、`/chapters/2.html`、`/img/test.png`）。
- 新增证据：`docs/test/evidence/linux-gui-20261230/xy-test-004/50_*.png`～`69_*.png`（20 张）。

| 项目 | 结果 | 证据 |
|---|---|---|
| T-SPREAD-11 剩余项（字距 / 段距 / 缩进） | ✅ 双页内字距 0→`0.22 em`、段距 `0.50em`→`2.00em`、缩进「首行缩进 2 字」→「不缩进」逐项生效；页数 4→5 屏，双页仍成对、无重叠/裁切 | `50_typo_letter_para_indent.png` |
| T-SPREAD-12（双页切换字体） | ✅ 设置→字体→下载并启用「思源宋体」（11.1 MiB）；下载完成后自动成为当前正文字体（卡片显示「使用中 / 当前正文字体」，系统默认卡变为「已下载 · 点击使用」）；双页保持两栏、文字按新字体重排为 5 屏、无溢出/错位。外部导入字体因无系统文件选择器未测（环境受限） | `51_font_panel.png`、`52_font_downloaded_current.png`、`53_spread_font_serif.png` |
| T-REG-07（TXT 导入 / 离线缓存浮层） | ✅ ① 书架右上菜单→添加书籍→本地 TXT 路径输入 `/tmp/xy15old/special.txt`→导入成功：toast「已导入《special》：2 章 · UTF-8 · 内置目录规则」，书架「全部 2 / 默认 2」，新书 2 章 · 本地 TXT。② 阅读页三点菜单→离线缓存：浮层显示「已缓存 3 / 3 章 · 100%」、范围「当前章之后 / 从当前章起 / 全书」、起止章加减、占用/状态、清理章节缓存、取消/开始缓存，打开与关闭正常 | `54_reader_more_menu.png`、`55_offline_cache_sheet.png`、`64_txt_import_result.png` |
| T-REG-08（维护页 / 存储） | ✅ 账户菜单→缓存进入设置与维护→数据与存储：数据位置 `/tmp/xy13test/data` 与 `XINGYUE_DATA_DIR` 固定说明；正文缓存配额默认 512 MiB（256 MiB–4 GiB），`+64` 后显示 576 MiB 且 DB `cache.settings.quota_mib=576`，`-64` 回到 512 MiB 且 DB 同步；占用明细「共 11.0 KB：章节 11.0 KB」；页面可滚动触达「刷新占用 / 清理章节缓存」与说明文案，无重叠/报错 | `56_maintenance_storage.png`、`57_cache_quota_576.png` |
| T-SET-10（旧设置兼容） | ✅ 旧 `reader.settings`（缺少 `view_mode` / `hide_page_seam` / `hide_page_border`）启动无报错；排版子页显示默认「单页」、隐藏页缝/纸张边界禁用并提示「页缝与纸张边界仅双页视图可用。」；行距 1.50、段距 0.80em、缩进「首行缩进 2 字」、字距 0.00em。点击「双页」保存后 DB 含 `view_mode:"double"`、`hide_page_seam:false`、`hide_page_border:false`（旧 `font_family:"system"` 归一化为 `system-default`），界面切双页正常 | `61_oldsettings_reader_defaults.png`、`62_oldsettings_typo_defaults.png`、`63_oldsettings_saved_double.png` |
| T-SET-12（设置页滚动 / 裁切） | ✅ 窗口缩至 760×680 后：阅读页按窄宽规则临时单页显示；排版子页提示「窗口较窄，双页已临时按单页显示；拉宽窗口后恢复双页。」；顶部视图模式/字号/行距/段距/缩进/对齐完整，滚轮可滚动到底部「页边距 上/右/下/左（28 px）」与「部分排版参数为界面预览…」完整脚注，无按钮重叠、文字截断；维护页数据与存储同样在窄宽下正常排布与滚动。重启后窗口恢复 1050×660 | `58_narrow_maintenance.png`、`59_narrow_typography_top.png`、`60_narrow_typography_scrolled.png` |
| T-SPREAD-14（缺字 / 特殊字符，双页） | ✅ 导入含 Emoji、ZWJ 组合字符、日/韩/阿拉伯/印地/希腊/西里尔文、数学符号、生僻字扩展区（𠀀𠮷𪚥等）、超长 URL 与不换行长串下划线的 TXT，双页共 2 页：缺字统一显示占位方框，文本流从左页续到右页正确（左页末「…版心边」→右页首「界：」），无跨页错位、无裁切、无重叠；切到第 2 章为奇数末页单页（左页显示、右页空白），无 panic/崩溃 | `64_txt_import_result.png`、`65_special_chars_double.png`、`66_special_chapter2.png` |
| T-SPREAD-14（章节内嵌图片，双页） | ✅ 通过书源导入路径放入本地图片源 `source2.json`（导入 toast「导入完成：新增 1，更新 0，失败 0」），发现搜索 `test` 得《本地图片书》→加入书架（「已加入书架 · 已写入 2 章」）→开始阅读；HTTP 日志 `GET /chapters/1.html 200`、`GET /img/test.png 200`。双页第 1–2/2 页：左页首段后内嵌 480×270 PNG 居中显示、宽度不超版心、不裁切，右页从「图片之后的段落」继续，图片与段落不跨页错位；无 panic | `67_custom_source_import.png`、`68_local_image_book_detail.png`、`69_embedded_image_double.png` |
| T-SET-11（保存失败回退，可选） | ⚠️ 未执行：需对设置存储做只读/故障注入，当前 Linux 虚拟显示环境未注入故障，不宣称通过；保留为可选/Windows 真机复核项 | — |

- **本轮无新增缺陷，无业务代码修改**；T-SPREAD-11/12 的剩余项、T-REG-07/08、T-SET-10/12 与 T-SPREAD-14（缺字 + 章节内嵌图片）均已补齐 Linux 可测覆盖。
- **仍未覆盖**：`T-SET-11`（可选故障注入）、外部字体导入（无系统文件选择器）、全部 Windows 真机项与平台专属项；结论口径不变，Linux 补充实测不替代 Windows 真机验收。

## 15. 2026-12-30 第四轮 Linux 复测：build-linux-012 整体复测与 LINUX-006 关闭

- 构建：`linux-build #12`（tag `build-linux-012`，commit `0fedbf3`）success（8m 59s）；`ci #79` success（10m 27s）。产物 tar.gz SHA-256 `885864897b9b76b0b05f85d80d568f9badf9a80b7ebfb84398f2c3f4b3181dc3`，二进制 SHA-256 `379e2bcbaa2bccf1aa1024df38d3dc3e96c06150838f301ea4e93c5cee06c6d2`；built_at `2026-12-30T05:16:53Z`。
- 环境：Xvfb `:101` + openbox；数据目录 `/tmp/xy16test/data`（沿用第三轮夹具）；新增证据 `docs/test/evidence/linux-gui-20261230/xy-test-004/70_*.png`～`78_*.png`（9 张）。完整记录见 `XY-TEST-005 §8`。

| 项目 | 结果 | 证据 |
|---|---|---|
| 启动/书架/重启恢复（T-REG-04/10） | ✅ 新构建进入书架「全部 3 / 默认 3」；退出重启窗口约 537ms 出现，直接恢复滚动阅读与偏移 455/1310 | `70_build012_cold_boot_shelf.png`、`78_build012_restart_resume_455.png` |
| T-SPREAD-14 章节内嵌图片回归 | ✅ 《本地图片书》双页第 1–2/2 页内嵌 480×270 PNG 居中不裁切，右页续排后续段落，无错位/panic | `71_build012_local_image_double.png` |
| T-SPREAD-14 特殊字符/缺字回归 | ✅ `special` 第一章双页缺字方框占位、左右页续排正确，无裁切/panic | `72_build012_special_double.png` |
| T-INT-05 滚动模式书签（`LINUX-006`） | ✅ 偏移 455 添加书签摘录从「第 8 段…」起取（不再取页首）；书签列表显示「偏移 455 · 第 8 段…」；跨章点击旧书签回偏移 742、再点当前书签回偏移 455（34.7%，顶部第 8 段），未退回章首 | `73_build012_scroll_offset455.png`～`78_build012_restart_resume_455.png` |

- **`LINUX-006` 复验通过并关闭**；本轮无新增缺陷、无业务代码修改。
- 仍未覆盖：`T-SET-11`（可选故障注入）、外部字体导入、全部 Windows 真机项与平台专属项；结论口径不变。

## 16. 2026-12-30 第四轮补测：T-REG-11 网络书源导入（build-linux-012）

- 构建/环境：沿用 `build-linux-012`（commit `0fedbf3`）；Xvfb `:101` + openbox；全新隔离数据目录 `/tmp/xy17test/data`；本地 HTTP 夹具 `http://127.0.0.1:8765`（Python `ThreadingHTTPServer`，日志 `/tmp/xy17test/http.log`）；新增证据 `docs/test/evidence/linux-gui-20261230/xy-test-004/79_*.png`～`87_*.png`（9 张）。
- 说明：原清单 `T-REG` 仅覆盖 TXT 导入/离线缓存回归，缺少独立网络书源导入项；本轮补充 `T-REG-11` 并完成实测（清单由 7 组 71 项扩为 7 组 72 项）。

| 步骤 | 结果 | 证据 |
|---|---|---|
| 导入弹窗与输入方式 | ✅ 书源管理→导入书源弹窗：文本区占位「粘贴书源 JSON 文本，或输入书源文件 / 网络地址」，说明「支持粘贴 JSON、本地文件路径或 http(s) 地址；拖拽文件暂未支持。」 | `79_build012_net_source_dialog.png` |
| HTTP URL 导入 | ✅ 输入 `http://127.0.0.1:8765/source_net.json`→开始导入；HTTP 日志 `GET /source_net.json 200`；列表出现「网络验收书源 · 网络测试 · 文本」，toast「导入完成：新增 1，更新 0，失败 0」；DB `book_sources` 1 条（`http://127.0.0.1:8765`，启用=1） | `80_build012_net_source_imported.png` |
| 书源详情校验 | ✅ 源详情显示源 URL `http://127.0.0.1:8765`、源名「网络验收书源」、分组「网络测试」、注释「T-REG-11 网络书源导入验收」，并含搜索/发现/详情/目录/正文规则页签 | `81_build012_net_source_detail.png` |
| 发现页搜索 | ✅ 发现页搜索框输入关键词回车→进入搜索页：HTTP 日志 `GET /s?q=...&page=1 200`；「找到 1 条结果」《网络验收书》/链上作者/网络验收书源 · text | `82_build012_net_source_search.png` |
| 书籍详情/目录 | ✅ 点结果加载详情：HTTP `GET /book/1 200`、`GET /toc/1 200`；显示书名、作者、来源、简介「用于验证网络书源导入与在线抓取。」及「共 2 章 · 首章：第一章 网络抓取」 | `83_build012_net_source_book_detail.png` |
| 加入书架 | ✅ 点「加入书架」显示「已加入书架 · 已写入 2 章」；DB `books` 写入《网络验收书》，`chapters` 写入 2 章 | `84_build012_net_source_added.png` |
| 章节正文抓取 | ✅ 点「开始阅读」进入第一章第 1/2 屏：HTTP `GET /c/1 200`，正文首段正常排版显示，页脚「网络验收书 · 第 1 / 2 屏 · 50.0%」 | `85_build012_net_source_ch1_p1.png` |
| 正文内嵌图片 | ✅ 翻到第 2/2 屏：HTTP `GET /img/test.png 200`，480×270 PNG（图上 `NET SOURCE TEST`）居中显示、不裁切，图片下方「图片之后的段落：网络书源正文抓取完成，阅读页应正常显示文字与图片。」完整可见；无 panic | `86_build012_net_source_ch1_p2_image.png` |
| 下一章切换 | ✅ 底栏「下一章」切至第二章：HTTP `GET /c/2 200`，工具栏章节名与正文更新为「第二章 网络续读」，页脚第 1/1 屏，无空白章节/错误提示 | `87_build012_net_source_ch2.png` |

- **`T-REG-11` 通过**；本轮无新增缺陷、无业务代码修改。
- 结论口径不变：Linux 补测通过不替代 Windows 真机验收；`T-SET-11`（可选故障注入）、外部字体导入与全部 Windows 真机/平台专属项仍未覆盖。

## 17. 2026-12-30 第四轮补充（二）：在线书源全链路（发现分类 / 搜索小说 / 目录与下一章 / 换源）

- 构建/环境：沿用 `build-linux-012`（commit `0fedbf3`）；Xvfb `:102` + openbox；全新隔离数据目录 `/tmp/xy18test/data`；本地 HTTP 夹具 `http://127.0.0.1:8766`（Python `ThreadingHTTPServer`，日志 `/tmp/xy18test/http.log`）；新增证据 `docs/test/evidence/linux-gui-20261230/xy-test-004/88_*.png`～`104_*.png`（17 张）。
- 夹具：通过 `http://127.0.0.1:8766/sources.json` 一次导入 2 个启用书源——「网络发现源」（`http://127.0.0.1:8766/a`，`exploreUrl` 静态分类「玄幻 / 言情」，`enabledExplore=true`）与「备用发现源」（`http://127.0.0.1:8766/b`，分类「备用分类」）；两源均可搜索到同名《网络验收书》，备用源正文以「换源后的新正文：来自备用发现源…」区分；网络发现源搜索额外返回《搜索验收书》用于加入书架验证。
- 清单补充：`T-REG-11` 只覆盖网络书源导入与搜索阅读；本轮补充 `T-REG-12`（发现分类书单全链路）、`T-REG-13`（搜索小说全链路）、`T-REG-14`（阅读换源），清单口径由 7 组 72 项更新为 **7 组 75 项**。

| 项目 | 结果 | 证据 |
|---|---|---|
| T-REG-12 发现源与分类 | ✅ 发现页列出「备用发现源」「网络发现源」（均显示「发现测试 · 文本」），支持分组筛选「发现测试」；点击「网络发现源」右侧显示分类胶囊「玄幻」「言情」 | `88_build012_discover_source_list.png`、`89_build012_discover_categories.png` |
| T-REG-12 分类→小说列表 | ✅ 点击「玄幻」发起 `GET /a/explore/xuanhuan/1 200`，右侧书单显示《网络验收书》（链上作者·网络发现源）与《玄幻同源书》（同源作者·网络发现源），底部「加载更多」 | `90_build012_discover_category_books.png` |
| T-REG-12 小说详情 | ✅ 点击《网络验收书》进入「书籍详情」：`GET /a/book/1 200`、`GET /a/toc/1 200`；显示书名、链上作者·网络发现源·text、简介「用于验证发现分类书单链路的主书源。」及「共 2 章 · 首章：第一章 网络抓取」 | `91_build012_discover_book_detail.png` |
| T-REG-12 加入书架 | ✅ 点「加入书架」显示「已加入书架 · 已写入 2 章」，按钮变「已加入书架」 | `92_build012_discover_added_shelf.png` |
| T-REG-12 开始阅读 | ✅ 点「开始阅读」`GET /a/c/1 200`，阅读页显示「第一章 网络抓取」正文，页脚「网络验收书 · 第 1 / 1 屏 · 100.0%」 | `93_build012_discover_reader_ch1.png` |
| T-REG-12 目录 | ✅ 底部工具栏打开目录抽屉：显示「目录 共 2 章 · 网络发现源」、正文/书签页签、「正序/倒序」、两章列表（当前章高亮）；点「第二章 网络续读」`GET /a/c/2 200` 并跳转显示第二章正文 | `94_build012_toc_drawer.png`、`95_build012_toc_jump_ch2.png` |
| T-REG-12 下一章 | ✅ 回到第一章后点底部「下一章」，工具栏章节条与正文更新为「第二章 网络续读」，页脚第 1/1 屏，无空白/报错 | `96_build012_next_chapter_ch2.png` |
| T-REG-14 换源入口与候选 | ✅ 阅读页右上 ⋮ 打开「阅读菜单」，含「换源：切换书源或加载候选」；点击后候选面板标题「换源」，显示「备用发现源 / 链上作者 · 网络验收书 / 分组：发现测试」；后台搜索 `GET /b/s?...200`、`GET /a/s?...200` 并校验两源详情/目录 `200` | `97_build012_reader_menu.png`、`98_build012_switch_candidates.png` |
| T-REG-14 换源成功 | ✅ 点击候选：`GET /b/book/1 200`、`GET /b/toc/1 200`、`GET /b/c/2 200`；toast「已换源至『备用发现源』，共 2 章，进度已保留」；页面仍停在第 2 章「第二章 网络续读」，正文显示「换源后的新正文：来自备用发现源的第二章…」；DB `books` 同名书仅 1 条，`source_key`/`source_name`/`book_url`/`toc_url` 已更新为备用发现源，`chapters` 两章 URL 均为 `/b/c/*`，`read_progress` 保留 chapter_index=1、chapter_url=`/b/c/2`、标题「第二章 网络续读」 | `99_build012_switch_success.png` |
| T-REG-13 搜索小说 | ✅ 发现页搜索输入「搜索」回车：`GET /a/s?q=搜索&page=1 200`、`GET /b/s?q=搜索&page=1 200`；搜索页「找到 3 条结果」：《网络验收书》（备用发现源）、《网络验收书》（网络发现源）、《搜索验收书》（搜索作者·网络发现源） | `100_build012_search_results.png` |
| T-REG-13 搜索详情与加入书架 | ✅ 点《搜索验收书》进入详情：`GET /a/book/9 200`、`GET /a/toc/9 200`，显示搜索作者·网络发现源、简介与「共 2 章 · 首章：第一章 搜索起点」；点「加入书架」显示「已加入书架 · 已写入 2 章」 | `101_build012_search_book_detail.png`、`102_build012_search_added_shelf.png` |
| T-REG-13 搜索进入阅读与下一章 | ✅ 点「开始阅读」`GET /a/c/91 200` 显示「第一章 搜索起点」正文；点「下一章」`GET /a/c/92 200` 切到「第二章 搜索续读」，正文正常、无空白/报错；DB 该书两章 URL 为 `/a/c/91`、`/a/c/92`，进度章节索引 1 | `103_build012_search_reader_ch1.png`、`104_build012_search_next_chapter.png` |

- **`T-REG-12/13/14` 全部通过**；本轮无新增缺陷、无业务代码修改。
- 结论口径不变：Linux 补测通过不替代 Windows 真机验收；`T-SET-11`（可选故障注入）、外部字体导入与全部 Windows 真机/平台专属项仍未覆盖。

## 18. 2026-12-30 第五轮补充：阅读设置与缓存成套复测及三缺陷修复（build-linux-012 → build-linux-014）

- 背景：按用户列出的阅读设置与缓存项成套复测：换背景（阅读主题）、字距、行距、段距、缩进、字号大小、边距、字体下载，并补测排版面板其余控件（对齐方式、视图模式、隐藏页缝、隐藏纸张边界、翻页模式、自动翻页）、简繁设置、重置默认、缓存设置与离线缓存。
- 发现缺陷并修复：`LINUX-007`（恢复默认后字体页双「使用中」且注册表 active 未回落）、`LINUX-008`（设置→缓存→清理章节缓存按钮无响应）、`LINUX-009`（离线缓存清理成功后浮层章数/进度/缺失计数不刷新）；修复记录见 `XY-IMPL-080`。
- 测试构建：先在 `build-linux-012`（`0fedbf3`）隔离数据目录 `/tmp/xy19test/data` + Xvfb `:103` 完成成套复测并复现三项缺陷；修复提交 `862ec2f`、`0b25589` 后在 `build-linux-013`（`862ec2f`）完成三项修复 GUI 复验，并对最终 `build-linux-014`（`0b25589`）做构建与修复回归。新增证据 `docs/test/evidence/linux-gui-20261230/xy-test-004/105_*.png`～`138_*.png`（34 张）。

| 项目 | 结果 | 证据 |
|---|---|---|
| 阅读主题（T-BG-01/02/03/04） | ✅ 米白→护眼→墨夜→豆沙→米白逐一切换；页内取色 `#F5EFE3`/`#F2E8D5`/`#121417`/`#F0E2DC` 与 canonical 一致，页图与壳底无异常色差 | `106_build012_theme_page.png`、`107_build012_theme_sepia.png`、`108_build012_theme_dark.png`、`109_build012_theme_bean.png` |
| 字号/字距/行距/段距/缩进（T-SPREAD-11） | ✅ 字号 17→19 px；字距 0→0.31 em；行距 1.60→2.50；段距 0.50→2.80em；缩进 2 字/1 字/不缩进切换生效，正文即时重排（第 1/3→1/7 屏），DB `reader.settings` 同步 | `110_build012_layout_page.png`、`111_build012_layout_font19_letter.png`、`112_build012_layout_para.png` |
| 对齐方式与页边距 | ✅ 预览态：对齐选「居中」设置首页摘要同步；页边距正文/页眉/页脚可切换并调整上边距；界面与源码均声明为界面预览、不改实际排版，不判缺陷 | `110_build012_layout_page.png`、`113_build012_layout_align_center.png` |
| 字体下载（T-SPREAD-12） | ✅ 思源宋体下载完成（OTF 11,626,108 B + OFL 4,463 B），自动成为当前字体，DB `font_family="builtin:source-han-serif-cn"`、`fonts.json.active_font` 同步 | `114_build012_font_page.png`、`115_build012_font_downloaded.png` |
| 简繁设置 | ✅ 繁体 + 繁简转换即时生效（「閱讀/驗證/恢復」），DB `script_mode=traditional, script_convert=true` | `116_build012_script_traditional.png` |
| 翻页模式与自动翻页 | ✅ 覆盖翻页→左右滑动→上下滚动均生效；上下滚动显示本章进度与滚动条并禁用双页相关按钮；自动翻页为界面预览，开关弹提示不改排版，不判缺陷 | `117_build012_turn_page.png`、`118_build012_turn_scroll.png`、`119_build012_autoturn_preview.png` |
| 视图模式/双页装饰（T-SET-03/04） | ✅ 切双页成对显示，隐藏页缝与隐藏纸张边界分别生效，DB `view_mode=double, hide_page_seam=true, hide_page_border=true` | `120_build012_double_page.png`、`121_build012_hide_seam_border.png` |
| 重置默认（T-SET-08） | ✅ 恢复默认 toast 并回到单页/米白/系统字体/17px/1.60/0.50em/2 字/0/简体/覆盖翻页，DB 同步；字体页状态冲突缺陷见 `LINUX-007` | `122_build012_font_after_reset_defect.png` |
| 缓存设置（配额/预取/阈值/自动/仅 Wi-Fi） | ✅ 配额 512→576 MiB、后续预取 3→4、前文预取 1→2、阈值 70→65%、自动缓存开、仅 Wi-Fi 开→关，DB `cache.settings` 同步 | `123_build012_cache_settings.png`、`125_build012_cache_changed.png` |
| 仅 Wi-Fi 手动缓存 | ✅ 开启仅 Wi-Fi 点开始缓存提示「仅 Wi-Fi 缓存已开启，当前网络不可用于批量缓存」，按 `XY-IMPL-069` 既有口径保守拒绝，不判缺陷 | `126_build012_cache_wifi_error.png` |
| 离线缓存全书与清理 | ✅ 全书缓存 3/3 章 100%，DB 3 条；确认清理后条目归零。清缓存按钮无响应/浮层不刷新分别登记 `LINUX-008`/`LINUX-009` | `127_build012_cache_done.png`、`128_build012_cache_clear_confirm.png`、`129_build012_cache_cleared_stale_defect.png`、`130_build012_cache_reopened.png` |
| `LINUX-007` 修复复验 | ✅ 残留 `fonts.json.active_font=思源宋体` + 设置 `system-default` 启动即收敛；选择思源宋体后恢复默认，DB 与 `fonts.json` 均回 `system-default`，字体页仅系统默认显示使用中，思源宋体显示「已下载 · 点击使用」 | `131_build013_font_reconciled.png`、`132_build013_font_reset_fixed.png` |
| `LINUX-008` 修复复验 | ✅ 设置→缓存→清理章节缓存点击后弹出「确认清理缓存？」确认框，确认后执行清理并 toast | `133_build013_cache_clear_confirm_fixed.png` |
| `LINUX-009` 修复复验 | ✅ 全书缓存 3/3 100% 后清理确认，浮层立即刷新为「已缓存 0/3 章 · 0%」「3 章还没有正文」、清理按钮禁用、toast，DB 0 条 | `134_build013_cache_done.png`、`135_build013_cache_cleared_refreshed_fixed.png` |

- **`LINUX-007/008/009` 已修复并经 `build-linux-013` GUI 复验通过；最终构建 `build-linux-014`（`0b25589`，built_at `2026-12-30T07:20:20Z`）回归复核同样通过：`136_build014_font_reconciled.png`、`137_build014_cache_clear_confirm.png`、`138_build014_cache_cleared_refreshed.png`（详见 `XY-TEST-005 §11` 与 `XY-IMPL-080`）。**
- 仍未覆盖：`T-SET-11`（可选故障注入）、外部字体导入（无系统文件选择器）、全部 Windows 真机/平台专属项；结论口径不变。
