# 星阅 Alpha.8 书源单条对象导入修复与验收说明

- 版本：`0.1.0-alpha.8`（仅在 Alpha.7 基础上修复书源导入；T28/T29/底栏对齐验收项仍按 `PHASE1B-ALPHA7-T28-T29-DEVICE-CHECKLIST.md` 执行）
- 问题：书源管理文本框粘贴单条 Legado 书源对象（以 `{` 开头、含 `bookSourceName`/`bookSourceUrl`）后点击「导入书源」，提示导入失败，列表保持 0 条
- 原因：导入解析只接受顶层 JSON 数组或 `{"bookSource":[...]}`，不接受 Legado 分享/单源复制产生的单个书源对象
- 修复：
  - 支持单条书源对象、`{"bookSource": {...}}` 单对象包装、带 BOM 的 JSON；数组与 `{"bookSource":[...]}` 原有格式不变
  - 全部条目解析失败时返回明确原因（如缺少 `bookSourceUrl`/`bookSourceName`），混合导入时在结果末尾附首条失败原因
  - 导入区提示同步注明支持整份数组或单条对象
- 新增测试：`source_import_accepts_single_legado_object_and_reports_reason`；`cargo test --workspace` 与 Android 主机 21 项全绿

## K40 复测步骤

1. 安装 `星阅Alpha-v0.1.0-alpha.8-arm64.apk`（覆盖安装即可）
2. 我的 → 书源管理 → 粘贴截图中同款单条书源对象 → 点击「导入书源」
3. 预期：顶部出现「导入完成：新增 1 / 更新 0 / 失败 0；当前启用 1 / 共 1 条书源」，下方出现「⚡📂淘小说书城」且可启用/停用/删除
4. 再粘贴整份数组 JSON 或 `{"bookSource":[...]}`，预期仍可正常导入
5. 继续按 `PHASE1B-ALPHA7-T28-T29-DEVICE-CHECKLIST.md` 回传 T28/T29 与底栏对齐结果
