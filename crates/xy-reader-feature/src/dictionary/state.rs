use xy_reader_core::DictionaryLookupResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DictionaryStatus {
    #[default]
    Idle,
    Loading,
    Ready,
}

/// 词典查词展示状态：只持查询词、结果、错误与状态，不直接访问规则表。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DictionaryState {
    pub query: String,
    pub result: Option<DictionaryLookupResult>,
    pub error: Option<String>,
    pub status: DictionaryStatus,
}
