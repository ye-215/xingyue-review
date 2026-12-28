use crate::library::ParsedLocalTxt;
use crate::ReadingError;

/// 单条待尝试的 TXT 目录规则（OBS-031：一次解码后复用正文，避免逐规则重读）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalTxtRuleCandidate {
    pub name: String,
    pub chapter_rule: Option<String>,
    pub volume_rule: Option<String>,
}

/// TXT 导入解析结果：命中规则、解析正文与跳过规则诊断。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalTxtImportParse {
    pub parsed: ParsedLocalTxt,
    pub rule_name: String,
    pub skipped_rules: Vec<String>,
}

/// 本地 TXT 解析端口：读取文件、检测编码，并按目录规则切分章节区间。
pub trait LocalTxtParserPort: Send + Sync {
    /// 解析文件；`chapter_rule` / `volume_rule` 为空时使用内置目录规则。
    fn parse(
        &self,
        file_path: &str,
        chapter_rule: Option<&str>,
        volume_rule: Option<&str>,
    ) -> Result<ParsedLocalTxt, ReadingError>;

    /// 未识别到任何标题行时的保底：把全文作为一个章节返回。
    fn parse_whole(&self, file_path: &str) -> Result<ParsedLocalTxt, ReadingError>;

    /// OBS-031：按规则顺序解析，全部未命中回退内置规则/全文单章；默认实现兼容测试替身。
    fn parse_import(
        &self,
        file_path: &str,
        rules: &[LocalTxtRuleCandidate],
    ) -> Result<LocalTxtImportParse, ReadingError> {
        let mut skipped_rules = Vec::new();
        for rule in rules {
            match self.parse(
                file_path,
                rule.chapter_rule.as_deref(),
                rule.volume_rule.as_deref(),
            ) {
                Ok(parsed) if !parsed.chapters.is_empty() => {
                    return Ok(LocalTxtImportParse {
                        parsed,
                        rule_name: rule.name.clone(),
                        skipped_rules,
                    });
                }
                Ok(_) => skipped_rules.push(format!("{}（未匹配标题）", rule.name)),
                Err(_) => skipped_rules.push(format!("{}（规则无效或读取失败）", rule.name)),
            }
        }
        let builtin = self.parse(file_path, None, None)?;
        if !builtin.chapters.is_empty() {
            return Ok(LocalTxtImportParse {
                parsed: builtin,
                rule_name: "内置目录规则".into(),
                skipped_rules,
            });
        }
        let whole = self.parse_whole(file_path)?;
        Ok(LocalTxtImportParse {
            parsed: whole,
            rule_name: "全文单章".into(),
            skipped_rules,
        })
    }
}
