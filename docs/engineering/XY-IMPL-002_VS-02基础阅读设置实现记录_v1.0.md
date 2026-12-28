# XY-IMPL-002：VS-02「E1 基础阅读设置」实现记录 v1.0

> **历史口径注记（2026-12-28，GAP-002）**：本文中的旧字体族字面量/旧主题名与旧目录路径为当时实现；当前使用逻辑字体 ID（`system`/`serif`/`imported:*`）、`ReadingTheme` 与 `XY-IMPL-055/057` 新路径，原验收结论不改写。


> 性质：垂直切片实现记录（对应主路径 E1）
> 依据：`XY-DESIGN-004 v1.1`、`XY-ARCH-005 v1.1`、`XY-SPEC-007 v2.0`、`XY-ENG-001 v1.0`、`XY-IMPL-001 v1.2`
> 切片：E1「基础阅读设置」（P0）
> 日期：2026-12-24
> 基线：延续 VS-01 新基线，不改旧 `apps/android`，不回改 `0001_reader_slice_baseline`

---

## 0. 本轮结论

VS-02 在新分层上完成 E1 基础阅读设置的端到端闭环：

```text
阅读页 Aa 面板 → ReaderSettingsFeature → ReaderSettingsRepository
→ Platform SQLite app_settings（reader.settings）
→ 立即重排当前章节 → 阅读页即时生效；重启后从持久化恢复
```

覆盖配置：**字号、字体、行距、段距、首行缩进、翻页模式、阅读主题（纸张/护眼/深色）**。其中深色即 E1 的夜间阅读主题；阅读主题只作用于阅读表面与 Aa 面板，不改变书架 UI 壳的浅色外观，保持与 UI 主题解耦。

---

## 1. 分层落地

| 层 | 位置 | 本轮内容 |
|---|---|---|
| Core | `crates/xy-reader-core` | 新增 `settings` 模块：`ReaderSettings`、`PageTurnMode`、`ReadingTheme`、范围常量与 `sanitized()`；新增 `LayoutSpec`；新增 `ReaderSettingsRepository` 端口、`LoadReaderSettings` / `SaveReaderSettings` 用例；`ChapterLayoutPort::layout_chapter` 接收 `LayoutSpec` |
| Data | `crates/xy-reader-data` | `ReaderStore` 增加 `get_setting` / `set_setting`；新增 `ReaderSettingsRepositoryImpl`，以 `reader.settings` 键保存整份设置 JSON；缺失或损坏 JSON 回落默认值并规整 |
| Platform | `crates/xy-reader-platform` | SQLite 追加迁移 `0002_create_app_settings`（`app_settings(key PK, value_json, updated_at)`）；`TextChapterLayout` 按 `LayoutSpec` 覆盖字号/字体/行距/段距/缩进，并内置默认与宋体两个排版引擎 |
| Feature | `crates/xy-reader-feature` | 新增 `ReaderSettingsFeature` 状态机（读取、修改、范围规整、保存、恢复默认）；`ReaderFeature::apply_settings` 保持字符偏移重排当前章节，排版失败回滚旧设置 |
| App Host | `crates/xy-reader-host` | 启动时加载设置并注入 `ReaderFeature`；暴露 `settings()` / `settings_mut()` 与 `sync_reader_settings()` |
| UI | `apps/reader-slice` | 阅读页新增 `Aa` 面板：A-/A+、字体切换、行距、段距、首行缩进、三阅读主题、三翻页模式、恢复默认；设置变更立即保存并刷新界面 |

依赖方向不变：`Host → Feature/Platform/Data → Core`；UI 只消费 Host/Feature 状态与 `ReaderSettings`，不接触 SQLite 或排版引擎。

---

## 2. 数据与迁移

新增迁移：`0002_create_app_settings`，迁移后 `schema_migrations` 最新版本为 `2`；旧库从 v1 自动升级，重复打开幂等。

`app_settings`：

- `key TEXT PRIMARY KEY`
- `value_json TEXT NOT NULL`
- `updated_at INTEGER NOT NULL`

E1 使用单条命名空间配置：

```json
{
  "font_size_px": 17.0,
  "font_family": "default",
  "line_height": 1.6,
  "paragraph_spacing_em": 0.8,
  "first_line_indent_em": 2.0,
  "page_turn_mode": "cover",
  "reading_theme": "paper"
}
```

约定：

- 只存非敏感配置；
- `font_family` 允许 `default` / `serif`，未知值规整为 `default`；
- 字号范围 `13–28px`，行距 `1.2–2.2`，段距 `0–1.5em`，首行缩进 `0–2em`，越界值写入前自动 clamp；
- 设置读取与排版解耦：`ReaderFeature` 只保存 `ReaderSettings`，排版端口接收 `LayoutSpec`。

---

## 3. 关键行为

### 3.1 即时生效与偏移保持

- `ReaderSettingsFeature` 每次修改先构造候选配置 → 规整 → 保存 → 成功后才更新内存当前值；
- 保存成功后 `ReaderSliceHost::sync_reader_settings()` 将配置送入 `ReaderFeature`；
- `ReaderFeature::apply_settings` 用当前字符偏移重新加载并排版当前章节，页码由新排版重新计算，**不把页码当进度**；
- 若重排失败，回滚此前设置并记录错误，原章节/偏移/排版保持不变。

### 3.2 主题与 UI 解耦

- 阅读主题映射：
  - 纸张：底 `#F7F4EE`，字 `#1A1917`
  - 护眼：底 `#EADCC4`，字 `#1A1917`
  - 深色：底 `#1A1917`，字 `#E6E1D8`
- 书架壳底色保持浅色，不随阅读主题变化；
- 阅读主题仅改变阅读表面与 Aa 面板配色，不改变系统/应用 UI 主题语义。

### 3.3 字体

- 默认字体：既有内置 `XingYueTestSans.otf`；
- 宋体：新增 bundled 子集 `assets/fonts/XingYueSerif.otf`（Noto Serif CJK SC，OFL，覆盖 GB2312 一级/二级常用字与 ASCII）；
- 两个字体引擎在 `TextChapterLayout` 内按 `LayoutSpec.font_family` 选择；切换字体即时重排。

### 3.4 翻页模式边界

当前切片落地**配置持久化与界面状态反馈**：覆盖 / 滑动 / 滚动可切换、重启保留，并在 Aa 面板显示当前值。翻页手势动画与滚动连续排版属于后续阅读交互实现，不在本次 E1 切片内伪造。

---

## 4. 验证证据

### 4.1 自动化测试

命令：

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host
```

结果：**27 passed, 0 failed**（Core 10、Platform 6、Host 11；Data/Feature 由集成测试覆盖）。

新增覆盖：

- `ReaderSettings` 默认值、越界 clamp、空字体族回落默认；
- `LayoutSpec` 改变字号/行距会改变分页结果；
- 宋体字体族可完成排版；
- SQLite 迁移到 v2，`app_settings` 存在；
- 修改字号/字体/行距/段距/缩进/主题/翻页模式立即重排，字符偏移保持；
- 关闭重启后设置仍保留，续读偏移按字符偏移恢复。

### 4.2 UI 构建与冒烟

- `apps/reader-slice`：`cargo check`、`cargo build` 通过；
- Xvfb 启动并点击验证：
  - 打开示例书进入阅读页；
  - 打开 Aa 面板，点击 `A+` 与「深色」后立即变为 18px 深色阅读页；
  - 数据库 `app_settings.reader.settings` 写入 `font_size_px=18.0`、`reading_theme=dark`；
  - 重启后打开同一本书，仍为深色 18px；
  - 点击字体切换为「宋体」，数据库写入 `font_family=serif`。

---

## 5. 边界与后续

本次属于 E1 P0 范围，不包含：

- 完整 S19 独立「阅读」设置页（当前入口为阅读页 Aa 面板）；
- 翻页动画、滑动跟手、连续滚动排版；
- 导入字体/字体包管理；
- 应用外观基础设置、主题包/高级定制（P1/P2）；
- 夜间模式快捷键、音量键翻页、常亮等阅读操作扩展；
- E2 基础维护与缓存清理入口。

下一步可按修订后的切片顺序进入 **VS-03 A 书源就绪**；E1 剩余人工/真机视觉验收可在后续统一验收批次执行。