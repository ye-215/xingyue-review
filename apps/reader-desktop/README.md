# 星阅桌面端（`apps/reader-desktop`，M5-6 由 `apps/reader-slice` 改名）

最小可运行 Slint 界面，验证主路径 C「阅读续读」、E1「基础阅读设置」、A「书源就绪」、B「找书加书架」与 D「订阅阅读」：

- 书架列表 → 点击打开；
- 分页正文 → 上一页/下一页、上一章/下一章；
- 保存进度 → 返回书架/重启后恢复章节与字符偏移；
- 阅读页 Aa 面板：字号、字体（默认/宋体）、行距、段距、首行缩进、阅读主题（纸张/护眼/深色）、翻页模式；修改即时重排并持久化，重启保留；
- 书源管理：粘贴 Legado JSON 导入、摘要/错误反馈、书源列表、名称/URL/备注/分组/启停/探索编辑；
- 找书加书架：发现/搜索（派生结果）→ 详情 → 可选分组加入书架 → 更新目录（保留进度）→ 书架内筛选与分组 chip 定位；新书可直接打开阅读续读；
- 订阅阅读：订阅源添加（文章/音频/视频/漫画类型与分组）→ 刷新拉取条目 → 条目列表 → 文章分页阅读 / 媒体占位阅读 → 保存进度与标记已读，重启保留；
- 首次启动自动写入示例书（3 章夹具正文），不依赖旧 `apps/android` 与旧 `xy-storage`。

## 运行

```bash
cd apps/reader-desktop
cargo run
```

数据目录优先级：`XINGYUE_DATA_DIR` > 平台指针 > 默认目录（目录锁 `.xingyue.lock`，全局单实例）。开发/测试可用 debug 专用变量：

```bash
XINGYUE_DATA_DIR=/tmp/xingyue-reader-desktop cargo run
# 或 debug 构建：
XINGYUE_DESKTOP_DATA_DIR=/tmp/xingyue-reader-desktop cargo run
```

## 结构

- `ui/app.slint`：书架、发现/搜索、详情、书源管理、订阅（源列表/条目列表/阅读）、阅读与 Aa 设置面板界面；
- `src/main.rs`：组装 `ReaderSliceHost`，把 `BookshelfState` / `ReaderUiState` / 订阅状态绑定到 Slint；
- 依赖 Core/Data/Platform/Feature/Host 新分层 crate，不依赖旧 `apps/android`。

## 校验

```bash
cargo check
cargo build
```