/// 换源候选：来自发现端口的搜索结果与目标源详情摘要。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceSwitchCandidate {
    pub detail_key: String,
    pub source_key: String,
    pub source_name: String,
    pub book_url: String,
    pub name: String,
    pub author: String,
    pub chapter_count: usize,
    /// 详情/目录仍在后台补齐（UI 标注“详情待补齐”）。
    pub detail_pending: bool,
}

/// 换源结果：book_id 保持不变，目录与来源已原子替换，进度已按标题/索引重定位。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchBookSourceResult {
    pub book_id: String,
    pub book_name: String,
    pub source_name: String,
    pub chapter_count: usize,
    pub latest_chapter_title: Option<String>,
}
