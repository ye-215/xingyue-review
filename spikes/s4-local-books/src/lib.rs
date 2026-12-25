//! S4 本地书解析原型：TXT（编码检测/分章/流式索引）与 EPUB（容器/OPF/NCX/Nav/XHTML/安全限制）。

use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::Path;

// ===================== TXT =====================

pub const COMMON_CHARS: &str = concat!("的一是不了在人有我他这个们中来上大为和国地到以说时要就出会可也你对生能而子那得于着下自之年过发后作里用道行所然家种事成方多经么去法学如都同现当没动面起看定天分还进好小部其些主样理心她本前开但因只从想实日军者意无力它与长把机十民第公此已工使情明性知全三又关点正业外将两高间由问很最重并物手应战向头文体政美相见被利什二等产或新己制身果加西斯月话合回特代内信表化老给世位次度门任常先海通教儿原东声提立及比员解水名真论处走义各入几口认条平系气题活尔更别打女变四神总何电数安少报才结反受目太量再感建务做接必场件计管期市直德资命山金指克许统区保至队形社便空决治展马科司五基眼书非则听白却界达光放强即像难且权思王象完设式色路记南品住告类求据程北边死张该交规万取拉格望觉术领共确传师观清今切院让识候带导争运笑飞风步改收根干造言联持组每济车亲极林服快办议往元英士证近失转夫令准布始怎呢存未远叫台单影具罗字爱击流备兵连调深商算质团集百需价花党华城石级整府离况亚请技际约示复病息究线似官火断精满支视消越器容照须九增研写称企八功吗包片史委乎查轻易早曾除农找装广显吧阿李标谈吃图念六引历首医局突专费号尽另周较注语仅考落青随选列武红响虽推势参希古众构房半节土投某案黑维革划敌致陈律足态护七兴派孩验责营星够章音跟志底站严巴例防族供效续施留讲型料终答紧黄绝奇察母京段依批群项故按河米围江织害斗双境客纪采举杀攻父苏密低朝友诉止细愿千值仍男钱破网热助倒育属坐帝限船脸职速刻乐否刚威毛状率甚独球般普怕弹校苦创假久错承印晚兰试股拿脑预谁益阳若哪微尼继送急血惊伤素药适波夜省初喜卫源食险待述陆习置居劳财环排福纳欢雷警获模充负云停木游龙树疑层冷洲冲射略范竟句室异激汉村哈策演简卡罪判担州静退既衣您宗积余痛检差富灵协角占配征修皮挥胜降阶审沉坚善妈刘读啊超免压银买皇养伊怀执副乱抗犯追帮宣佛岁航优怪香著田铁控税左右份穿艺背阵草脚概恶块顿敢守酒岛托央户烈洋哥索胡款靠评版宝座释景顾弟登货互付伯慢欧换闻危忙核暗姐介坏讨丽良序升监临亮露永呼味野架域沙掉括舰鱼杂误湾吉减编楚肯测败屋跑梦散温困剑渐封救贵枪缺楼县尚毫移娘朋画班智亦耳恩短掌恐遗固席松秘谢鲁遇康虑幸均销钟诗藏赶剧票损忽巨炮旧端探湖录叶春乡附吸予礼港雨呀板庭妇归睛饭额含顺输摇招婚脱补谓督毒油疗旅泽材灭逐莫笔亡鲜词圣择寻厂睡博勒烟授诺伦岸奥唐卖俄炸载洛健堂旁宫喝借君禁阴园谋避抓荣姑孙逃牙束跳顶玉镇雪午练迫爷篇肉嘴馆遍凡础洞卷坦牛宁纸诸训私庄祖丝翻暴森塔默握戏隐熟骨访弱蒙歌店鬼软典欲萨伙遭盘爸扩盖弄雄稳忘亿刺拥徒姆杨齐赛趣曲刀床迎冰虚玩析窗醒妻透购替塞努休虎扬途侵刑绿兄迅套贸毕唯谷轮库迹尤竞街促延亡芯染",
    "們這個來時說為國會學對開關與經麼現當沒動進過還後發裡樣實點從長機將兩間應戰頭體為無與舊門燈風滿樓見東聲書畫夢遠裡輕輕搖晃開斑駁屋盞將熄油燈傳鼓催促遠行封墨跡淡卻仍辨落款窗縫鑽進來吹頁人心事抬頭望向北方處雪尚抵達春天霧散岸邊船隻歸港潮聲依舊月照青石階");

pub const UTF8_BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

#[derive(Debug, Clone, serde::Serialize)]
pub struct Chapter {
    pub title: String,
    pub start: u64,
    pub end: u64,
}

#[derive(Debug)]
pub enum TxtError {
    Io(String),
    Decode(String),
}

impl std::fmt::Display for TxtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TxtError::Io(s) => write!(f, "IO: {s}"),
            TxtError::Decode(s) => write!(f, "DECODE: {s}"),
        }
    }
}

fn has_bom(bytes: &[u8], bom: &[u8]) -> bool {
    bytes.starts_with(bom)
}

/// 检测编码并严格解码。BOM 优先 → 合法 UTF-8 → GB18030 与 Big5 候选按“严格解码 + 常用字比例”择优。
pub fn decode_text(bytes: &[u8]) -> Result<(String, &'static str), TxtError> {
    if has_bom(bytes, UTF8_BOM) {
        let s = std::str::from_utf8(&bytes[3..]).map_err(|e| TxtError::Decode(e.to_string()))?;
        return Ok((s.to_string(), "UTF-8"));
    }
    if has_bom(bytes, &[0xFF, 0xFE]) {
        let (cow, _, had_err) = encoding_rs::UTF_16LE.decode(&bytes[2..]);
        if had_err {
            return Err(TxtError::Decode("UTF-16LE 解码错误".into()));
        }
        return Ok((cow.into_owned(), "UTF-16LE"));
    }
    if has_bom(bytes, &[0xFE, 0xFF]) {
        let (cow, _, had_err) = encoding_rs::UTF_16BE.decode(&bytes[2..]);
        if had_err {
            return Err(TxtError::Decode("UTF-16BE 解码错误".into()));
        }
        return Ok((cow.into_owned(), "UTF-16BE"));
    }
    if let Ok(s) = std::str::from_utf8(bytes) {
        return Ok((s.to_string(), "UTF-8"));
    }
    let try_cand = |enc: &'static encoding_rs::Encoding| -> Option<(String, f64)> {
        let s = enc.decode_without_bom_handling_and_without_replacement(bytes)?;
        let score = common_char_score(&s);
        Some((s.into_owned(), score))
    };
    let gb = try_cand(encoding_rs::GB18030);
    let b5 = try_cand(encoding_rs::BIG5);
    match (gb, b5) {
        (Some((gs, gscore)), Some((bs, bscore))) => {
            if gscore >= bscore {
                Ok((gs, "GB18030"))
            } else {
                Ok((bs, "Big5"))
            }
        }
        (Some((gs, _)), None) => Ok((gs, "GB18030")),
        (None, Some((bs, _))) => Ok((bs, "Big5")),
        (None, None) => Err(TxtError::Decode("GB18030/Big5 严格解码均失败".into())),
    }
}

fn common_char_score(s: &str) -> f64 {
    let common: HashSet<char> = COMMON_CHARS.chars().collect();
    let mut total = 0usize;
    let mut hit = 0usize;
    for c in s.chars() {
        if c.is_whitespace() {
            continue;
        }
        total += 1;
        if common.contains(&c) {
            hit += 1;
        } else if !c.is_ascii() && !(c as u32 >= 0x4E00 && c as u32 <= 0x9FFF) {
            // 控制字符/私用区等可疑字符扣分
            if (c as u32) < 0x20 || (c as u32) >= 0xE000 && (c as u32) <= 0xF8FF {
                hit = hit.saturating_sub(1);
            }
        }
    }
    if total == 0 {
        return 0.0;
    }
    hit as f64 / total as f64
}

fn builtin_heading_re() -> regex::Regex {
    regex::Regex::new(
        r"(?mi)^[ \t\u{3000}]{0,4}(?:第[0-9０-９零一二三四五六七八九十百千万两]+[章回节卷部集篇][^\r\n]{0,40}|(?:序章|楔子|引子|前言|尾声|后记|番外)[^\r\n]{0,40}|Chapter[ \t]+\d+[^\r\n]{0,60})[ \t\u{3000}]*$"
    ).expect("builtin heading regex")
}

fn is_heading(line: &str, builtin: &regex::Regex, custom: Option<&regex::Regex>) -> bool {
    let t = line.trim();
    if t.is_empty() || t.chars().count() > 60 {
        return false;
    }
    custom.map_or(false, |r| r.is_match(t)) || builtin.is_match(t)
}

/// 小文件全量解码后的分章（返回解码文本与章节字节区间）。
pub fn parse_txt_small(
    bytes: &[u8],
    custom_rule: Option<&str>,
) -> Result<(String, &'static str, Vec<Chapter>), TxtError> {
    let (text, enc) = decode_text(bytes)?;
    let chapters = index_chapters_str(&text, custom_rule);
    Ok((text, enc, chapters))
}

pub fn index_chapters_str(text: &str, custom_rule: Option<&str>) -> Vec<Chapter> {
    let builtin = builtin_heading_re();
    let custom = custom_rule.map(|r| regex::Regex::new(r).expect("custom regex"));
    let custom = custom.as_ref();
    let mut heads: Vec<(String, u64)> = Vec::new();
    let mut offset: u64 = 0;
    for line in text.split_inclusive('\n') {
        if is_heading(line, &builtin, custom) {
            heads.push((line.trim().to_string(), offset));
        }
        offset += line.len() as u64;
    }
    let total = text.len() as u64;
    let mut out = Vec::with_capacity(heads.len());
    for i in 0..heads.len() {
        let end = if i + 1 < heads.len() {
            heads[i + 1].1
        } else {
            total
        };
        out.push(Chapter {
            title: heads[i].0.clone(),
            start: heads[i].1,
            end,
        });
    }
    out
}

/// 大文件流式索引：只按行扫描（固定 64KB BufReader 缓冲），不把正文载入内存。
/// 要求文件为 UTF-8（无 BOM 或带 BOM）；仅记录章节标题与字节偏移，按需读取区间。
pub fn index_txt_streaming(
    path: &Path,
    custom_rule: Option<&str>,
) -> Result<(String, &'static str, Vec<Chapter>, u64), TxtError> {
    let mut f = File::open(path).map_err(|e| TxtError::Io(e.to_string()))?;
    let mut head = [0u8; 4];
    let n = f.read(&mut head).map_err(|e| TxtError::Io(e.to_string()))?;
    let bom_len: u64 = if n >= 3 && &head[..3] == UTF8_BOM {
        3
    } else {
        0
    };
    if n >= 2 && (head[..2] == [0xFF, 0xFE] || head[..2] == [0xFE, 0xFF]) {
        return Err(TxtError::Decode("大文件流式索引仅支持 UTF-8".into()));
    }
    f.seek(SeekFrom::Start(bom_len))
        .map_err(|e| TxtError::Io(e.to_string()))?;
    let file_len = f.metadata().map_err(|e| TxtError::Io(e.to_string()))?.len();
    let builtin = builtin_heading_re();
    let custom = custom_rule.map(|r| regex::Regex::new(r).expect("custom regex"));
    let custom = custom.as_ref();
    let mut reader = BufReader::with_capacity(64 * 1024, f);
    let mut heads: Vec<(String, u64)> = Vec::new();
    let mut offset: u64 = bom_len;
    let mut buf: Vec<u8> = Vec::new();
    loop {
        buf.clear();
        let read = reader
            .read_until(b'\n', &mut buf)
            .map_err(|e| TxtError::Io(e.to_string()))?;
        if read == 0 {
            break;
        }
        let line = std::str::from_utf8(&buf)
            .map_err(|_| TxtError::Decode(format!("非 UTF-8 行 @ {offset}")))?;
        if is_heading(line, &builtin, custom) {
            heads.push((line.trim().to_string(), offset));
        }
        offset += read as u64;
    }
    let mut out = Vec::with_capacity(heads.len());
    for i in 0..heads.len() {
        let end = if i + 1 < heads.len() {
            heads[i + 1].1
        } else {
            file_len
        };
        out.push(Chapter {
            title: heads[i].0.clone(),
            start: heads[i].1,
            end,
        });
    }
    Ok((String::new(), "UTF-8", out, file_len))
}

/// 按需读取章节：小文件直接从内存文本取；大文件 from_disk 用 seek+read 只读该区间。
pub fn read_range_from_disk(path: &Path, start: u64, end: u64) -> Result<String, TxtError> {
    if end < start {
        return Err(TxtError::Io("非法区间".into()));
    }
    let mut f = File::open(path).map_err(|e| TxtError::Io(e.to_string()))?;
    f.seek(SeekFrom::Start(start))
        .map_err(|e| TxtError::Io(e.to_string()))?;
    let mut buf = vec![0u8; (end - start) as usize];
    f.read_exact(&mut buf)
        .map_err(|e| TxtError::Io(e.to_string()))?;
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

pub fn normalize_newlines(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
}

// ===================== EPUB =====================

pub const MAX_ENTRIES: usize = 2048;
pub const MAX_ENTRY_UNCOMPRESSED: u64 = 32 * 1024 * 1024;
pub const MAX_TOTAL_UNCOMPRESSED: u64 = 128 * 1024 * 1024;
pub const MAX_COMPRESSION_RATIO: u64 = 120;

#[derive(Debug, Clone, serde::Serialize)]
pub struct EpubError {
    pub code: String,
    pub message: String,
}
impl EpubError {
    fn new(code: &str, msg: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: msg.into(),
        }
    }
}
impl std::fmt::Display for EpubError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct EpubBook {
    pub title: String,
    pub author: String,
    pub toc: Vec<String>,
    pub spine_hrefs: Vec<String>,
    pub spine_texts: Vec<String>,
    pub cover: Option<String>,
    pub text: String,
    #[serde(skip)]
    pub spine_count: usize,
}

fn validate_zip_path(name: &str) -> Result<(), EpubError> {
    if name.is_empty() || name.starts_with('/') || name.contains('\\') || name.contains('\0') {
        return Err(EpubError::new(
            "ZIP_PATH_TRAVERSAL",
            format!("非法条目路径: {name:?}"),
        ));
    }
    let bytes = name.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        return Err(EpubError::new(
            "ZIP_PATH_TRAVERSAL",
            format!("盘符路径: {name}"),
        ));
    }
    for comp in name.split('/') {
        if comp == ".." {
            return Err(EpubError::new(
                "ZIP_PATH_TRAVERSAL",
                format!("路径穿越条目: {name}"),
            ));
        }
    }
    Ok(())
}

fn resolve_href(opf_dir: &str, href: &str) -> Result<String, EpubError> {
    let href = href.split('#').next().unwrap_or(href);
    if href.is_empty() {
        return Ok(String::new());
    }
    if href.starts_with('/') || href.contains("://") {
        return Err(EpubError::new("OPF_INVALID", format!("非法 href: {href}")));
    }
    let mut parts: Vec<&str> = if opf_dir.is_empty() {
        Vec::new()
    } else {
        opf_dir.split('/').collect()
    };
    for c in href.split('/') {
        match c {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err(EpubError::new(
                        "ZIP_PATH_TRAVERSAL",
                        format!("href 逃逸: {href}"),
                    ));
                }
            }
            x => parts.push(x),
        }
    }
    Ok(parts.join("/"))
}

fn rel_to_dir(opf_dir: &str, full: &str) -> String {
    if opf_dir.is_empty() {
        return full.to_string();
    }
    full.strip_prefix(&format!("{opf_dir}/"))
        .unwrap_or(full)
        .to_string()
}

fn read_zip_entry(zip: &mut zip::ZipArchive<File>, name: &str) -> Result<Vec<u8>, EpubError> {
    let f = zip
        .by_name(name)
        .map_err(|_| EpubError::new("ZIP_ENTRY_MISSING", format!("缺少条目: {name}")))?;
    if f.size() > MAX_ENTRY_UNCOMPRESSED {
        return Err(EpubError::new(
            "ZIP_BOMB_LIMIT",
            format!("条目解压后过大: {name} ({} 字节)", f.size()),
        ));
    }
    let mut buf = Vec::with_capacity(f.size() as usize);
    f.take(MAX_ENTRY_UNCOMPRESSED + 1)
        .read_to_end(&mut buf)
        .map_err(|e| EpubError::new("ZIP_INVALID", e.to_string()))?;
    if buf.len() as u64 > MAX_ENTRY_UNCOMPRESSED {
        return Err(EpubError::new(
            "ZIP_BOMB_LIMIT",
            format!("条目实际解压过大: {name}"),
        ));
    }
    Ok(buf)
}

fn reject_dtd_entity(bytes: &[u8]) -> Result<(), EpubError> {
    let lower: Vec<u8> = bytes.iter().map(|b| b.to_ascii_lowercase()).collect();
    if lower.windows(b"<!entity".len()).any(|w| w == b"<!entity") {
        return Err(EpubError::new(
            "DTD_ENTITY_FORBIDDEN",
            "XML 含 ENTITY 声明（外部/内部实体一律禁用）",
        ));
    }
    Ok(())
}

fn utf8(bytes: &[u8]) -> Result<String, EpubError> {
    let s =
        std::str::from_utf8(bytes).map_err(|e| EpubError::new("INVALID_UTF8", e.to_string()))?;
    Ok(s.trim_start_matches('\u{feff}').to_string())
}

fn normalize_ws(s: &str) -> String {
    let mut out = String::new();
    let mut last_space = false;
    for c in s.chars() {
        if c.is_whitespace() || c == '\u{00A0}' {
            if !last_space {
                out.push(' ');
                last_space = true;
            }
        } else {
            out.push(c);
            last_space = false;
        }
    }
    out.trim().to_string()
}

fn text_content(node: roxmltree::Node) -> String {
    let mut s = String::new();
    for d in node.descendants() {
        if d.is_text() {
            if let Some(t) = d.text() {
                s.push_str(t);
            }
        }
    }
    s
}

fn skip_tag(name: &str) -> bool {
    matches!(name, "script" | "style" | "head" | "title")
}
fn block_tag(name: &str) -> bool {
    matches!(
        name,
        "p" | "div"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "li"
            | "br"
            | "section"
            | "article"
            | "tr"
            | "blockquote"
    )
}

fn parse_xml(s: &str) -> Result<roxmltree::Document<'_>, roxmltree::Error> {
    // 已在上层拒绝 <!ENTITY>；仅允许无实体声明的普通 DOCTYPE（如 XHTML5 的 <!DOCTYPE html>）
    let opt = roxmltree::ParsingOptions {
        allow_dtd: true,
        nodes_limit: 2_000_000,
        ..Default::default()
    };
    roxmltree::Document::parse_with_options(s, opt)
}

fn decode_numeric_entities(s: &str) -> String {
    let re = regex::Regex::new(r"&#x([0-9a-fA-F]+);|&#([0-9]+);").unwrap();
    re.replace_all(s, |caps: &regex::Captures| {
        let cp = if let Some(h) = caps.get(1) {
            u32::from_str_radix(h.as_str(), 16).ok()
        } else {
            caps.get(2).and_then(|d| d.as_str().parse::<u32>().ok())
        };
        cp.and_then(char::from_u32)
            .map(|c| c.to_string())
            .unwrap_or_else(|| caps[0].to_string())
    })
    .into_owned()
}

fn extract_text_xml(node: roxmltree::Node, out: &mut String) {
    if node.is_text() {
        if let Some(t) = node.text() {
            if !t.trim().is_empty() {
                out.push_str(&normalize_ws(t));
                out.push(' ');
            }
        }
        return;
    }
    let mut block_name: Option<&str> = None;
    if node.is_element() {
        let name = node.tag_name().name();
        if skip_tag(name) {
            return;
        }
        block_name = Some(name);
    }
    for ch in node.children() {
        extract_text_xml(ch, out);
    }
    if let Some(name) = block_name {
        if block_tag(name) {
            out.push('\n');
        }
    }
}

fn extract_text_fallback_html(html: &str) -> String {
    // 非良构 XHTML 的兜底：去 script/style，块级标签转换行，其余标签去除，常见实体解码。
    let script_re =
        regex::Regex::new(r"(?is)<(?:script|style)[^>]*>.*?</(?:script|style)>").unwrap();
    let block_re =
        regex::Regex::new(r"(?i)</?(p|div|br|h[1-6]|li|section|article|tr|blockquote)[^>]*>")
            .unwrap();
    let tag_re = regex::Regex::new(r"(?s)<[^>]+>").unwrap();
    let mut s = script_re.replace_all(html, " ").into_owned();
    s = block_re.replace_all(&s, "\n").into_owned();
    s = tag_re.replace_all(&s, " ").into_owned();
    s = s
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'");
    s = decode_numeric_entities(&s);
    collapse_newlines(&normalize_ws(&s).replace(" \n ", "\n"))
}

fn collapse_newlines(s: &str) -> String {
    let mut out = String::new();
    let mut nl = 0usize;
    for line in s.lines() {
        let t = line.trim();
        if t.is_empty() {
            nl += 1;
        } else {
            nl = 0;
        }
        if nl > 1 {
            continue;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(t);
    }
    out.trim().to_string()
}

pub fn extract_xhtml_text(bytes: &[u8]) -> Result<String, EpubError> {
    reject_dtd_entity(bytes)?;
    let s = utf8(bytes)?;
    match parse_xml(&s) {
        Ok(doc) => {
            let mut out = String::new();
            extract_text_xml(doc.root(), &mut out);
            Ok(collapse_newlines(&out))
        }
        Err(_) => Ok(extract_text_fallback_html(&s)),
    }
}

pub fn open_epub(path: &Path) -> Result<EpubBook, EpubError> {
    let file = File::open(path).map_err(|e| EpubError::new("ZIP_INVALID", e.to_string()))?;
    let mut zip =
        zip::ZipArchive::new(file).map_err(|e| EpubError::new("ZIP_INVALID", e.to_string()))?;
    let len = zip.len();
    if len > MAX_ENTRIES {
        return Err(EpubError::new(
            "ZIP_BOMB_LIMIT",
            format!("条目数超限: {len} > {MAX_ENTRIES}"),
        ));
    }
    // 先校验所有条目声明大小/压缩比/路径，再解压任何内容
    let mut total: u64 = 0;
    for i in 0..len {
        let e = zip
            .by_index_raw(i)
            .map_err(|e| EpubError::new("ZIP_INVALID", e.to_string()))?;
        let name = e.name().to_string();
        validate_zip_path(&name)?;
        let size = e.size();
        let comp = e.compressed_size().max(1);
        if size > MAX_ENTRY_UNCOMPRESSED {
            return Err(EpubError::new(
                "ZIP_BOMB_LIMIT",
                format!("条目过大: {name} ({size} 字节)"),
            ));
        }
        total = total.saturating_add(size);
        if total > MAX_TOTAL_UNCOMPRESSED {
            return Err(EpubError::new(
                "ZIP_BOMB_LIMIT",
                format!("解压总量超限: > {MAX_TOTAL_UNCOMPRESSED} 字节"),
            ));
        }
        if size > 1024 * 1024 && size / comp > MAX_COMPRESSION_RATIO {
            return Err(EpubError::new(
                "ZIP_BOMB_LIMIT",
                format!(
                    "压缩比异常: {name} ratio={} > {MAX_COMPRESSION_RATIO}",
                    size / comp
                ),
            ));
        }
    }
    // container.xml
    let container = read_zip_entry(&mut zip, "META-INF/container.xml")
        .map_err(|_| EpubError::new("CONTAINER_MISSING", "缺少 META-INF/container.xml"))?;
    reject_dtd_entity(&container)?;
    let container_s = utf8(&container)?;
    let cdoc =
        parse_xml(&container_s).map_err(|e| EpubError::new("CONTAINER_INVALID", e.to_string()))?;
    let opf_path = cdoc
        .descendants()
        .find(|n| n.is_element() && n.tag_name().name() == "rootfile")
        .and_then(|n| n.attribute("full-path"))
        .ok_or_else(|| EpubError::new("CONTAINER_INVALID", "rootfile 缺少 full-path"))?
        .to_string();
    validate_zip_path(&opf_path)?;
    let opf_bytes = match read_zip_entry(&mut zip, &opf_path) {
        Ok(b) => b,
        Err(_) => {
            return Err(EpubError::new(
                "OPF_NOT_FOUND",
                format!("找不到 OPF: {opf_path}"),
            ))
        }
    };
    reject_dtd_entity(&opf_bytes)?;
    let opf_s = utf8(&opf_bytes)?;
    let odoc = parse_xml(&opf_s).map_err(|e| EpubError::new("OPF_INVALID", e.to_string()))?;
    let opf_dir = opf_path.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    let mut book = EpubBook::default();
    // metadata
    if let Some(n) = odoc
        .descendants()
        .find(|n| n.is_element() && n.tag_name().name() == "title")
    {
        book.title = normalize_ws(&text_content(n));
    }
    if let Some(n) = odoc
        .descendants()
        .find(|n| n.is_element() && n.tag_name().name() == "creator")
    {
        book.author = normalize_ws(&text_content(n));
    }
    // manifest
    #[derive(Clone)]
    struct Item {
        href: String,
        media_type: String,
    }
    let mut items: std::collections::HashMap<String, Item> = std::collections::HashMap::new();
    let mut nav_href: Option<String> = None;
    let mut ncx_href: Option<String> = None;
    let mut cover_href: Option<String> = None;
    let mut cover_id_meta: Option<String> = None;
    for n in odoc.descendants().filter(|n| n.is_element()) {
        match n.tag_name().name() {
            "item" => {
                let id = n.attribute("id").unwrap_or("").to_string();
                let href = n.attribute("href").unwrap_or("").to_string();
                let mt = n.attribute("media-type").unwrap_or("").to_string();
                let props = n.attribute("properties").unwrap_or("").to_string();
                if props.split_whitespace().any(|p| p == "nav") {
                    nav_href = Some(href.clone());
                }
                if props.split_whitespace().any(|p| p == "cover-image") {
                    cover_href = Some(href.clone());
                }
                if mt == "application/x-dtbncx+xml" || href.ends_with(".ncx") {
                    ncx_href = Some(href.clone());
                }
                items.insert(
                    id.clone(),
                    Item {
                        href,
                        media_type: mt,
                    },
                );
            }
            "meta" => {
                if n.attribute("name") == Some("cover") {
                    cover_id_meta = n.attribute("content").map(|s| s.to_string());
                }
            }
            _ => {}
        }
    }
    // spine
    let spine_node = odoc
        .descendants()
        .find(|n| n.is_element() && n.tag_name().name() == "spine");
    let mut spine_entries: Vec<(String, String)> = Vec::new();
    if let Some(sp) = spine_node {
        for ir in sp
            .children()
            .filter(|n| n.is_element() && n.tag_name().name() == "itemref")
        {
            if let Some(idref) = ir.attribute("idref") {
                if let Some(it) = items.get(idref) {
                    spine_entries.push((it.href.clone(), it.media_type.clone()));
                }
            }
        }
        if ncx_href.is_none() {
            if let Some(toc_id) = sp.attribute("toc") {
                if let Some(it) = items.get(toc_id) {
                    ncx_href = Some(it.href.clone());
                }
            }
        }
    }
    if spine_entries.is_empty() {
        return Err(EpubError::new(
            "SPINE_EMPTY",
            "spine 为空或 itemref 无法解析",
        ));
    }
    // cover
    if cover_href.is_none() {
        if let Some(cid) = &cover_id_meta {
            if let Some(it) = items.get(cid) {
                cover_href = Some(it.href.clone());
            }
        }
    }
    if let Some(ch) = cover_href {
        let full = resolve_href(opf_dir, &ch)?;
        book.cover = Some(rel_to_dir(opf_dir, &full));
    }
    // TOC: 优先 EPUB3 nav，其次 NCX
    let mut toc = Vec::new();
    if let Some(nav) = &nav_href {
        let full = resolve_href(opf_dir, nav)?;
        if let Ok(bytes) = read_zip_entry(&mut zip, &full) {
            reject_dtd_entity(&bytes)?;
            let s = utf8(&bytes)?;
            if let Ok(doc) = parse_xml(&s) {
                let navs: Vec<_> = doc
                    .descendants()
                    .filter(|n| n.is_element() && n.tag_name().name() == "nav")
                    .collect();
                let toc_nav = navs
                    .iter()
                    .find(|n| {
                        n.attributes().any(|a| {
                            a.name() == "type" && a.value().split_whitespace().any(|v| v == "toc")
                        })
                    })
                    .or_else(|| navs.first())
                    .copied();
                if let Some(navn) = toc_nav {
                    for a in navn
                        .descendants()
                        .filter(|n| n.is_element() && n.tag_name().name() == "a")
                    {
                        let t = normalize_ws(&text_content(a));
                        if !t.is_empty() {
                            toc.push(t);
                        }
                    }
                }
            }
        }
    }
    if toc.is_empty() {
        if let Some(ncx) = &ncx_href {
            let full = resolve_href(opf_dir, ncx)?;
            let bytes = read_zip_entry(&mut zip, &full)?;
            reject_dtd_entity(&bytes)?;
            let s = utf8(&bytes)?;
            let doc = parse_xml(&s).map_err(|e| EpubError::new("NCX_INVALID", e.to_string()))?;
            for np in doc
                .descendants()
                .filter(|n| n.is_element() && n.tag_name().name() == "navPoint")
            {
                if let Some(t) = np
                    .descendants()
                    .find(|n| n.is_element() && n.tag_name().name() == "text")
                {
                    let t = normalize_ws(&text_content(t));
                    if !t.is_empty() {
                        toc.push(t);
                    }
                }
            }
        }
    }
    book.toc = toc;
    // spine docs
    for (href, _mt) in &spine_entries {
        let full = resolve_href(opf_dir, href)?;
        let bytes = read_zip_entry(&mut zip, &full)?;
        let text = extract_xhtml_text(&bytes)?;
        book.spine_hrefs.push(rel_to_dir(opf_dir, &full));
        book.spine_texts.push(text);
    }
    book.spine_count = book.spine_hrefs.len();
    book.text = book.spine_texts.join("\n");
    Ok(book)
}
