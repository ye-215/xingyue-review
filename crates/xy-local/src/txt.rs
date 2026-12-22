//! TXT 本地书：编码检测、分章、流式索引与按需读取。
//!
//! 迁入自 Phase 0 `spikes/s4-local-books`，保持黄金样本（TXT 19/19 解码、69/69 分章、
//! 100MB UTF-8 流式索引 ≤3s）行为不变；差异仅在错误路径：非法自定义规则返回
//! [`LocalError::Rule`] 而非 panic，磁盘区间读取对非法 UTF-8 严格报错而非静默替换。

use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regex::Regex;

use crate::error::LocalError;

/// 常用字表：用于无 BOM 的 GB18030 / Big5 候选严格解码后按常用字比例择优。
pub const COMMON_CHARS: &str = concat!("的一是不了在人有我他这个们中来上大为和国地到以说时要就出会可也你对生能而子那得于着下自之年过发后作里用道行所然家种事成方多经么去法学如都同现当没动面起看定天分还进好小部其些主样理心她本前开但因只从想实日军者意无力它与长把机十民第公此已工使情明性知全三又关点正业外将两高间由问很最重并物手应战向头文体政美相见被利什二等产或新己制身果加西斯月话合回特代内信表化老给世位次度门任常先海通教儿原东声提立及比员解水名真论处走义各入几口认条平系气题活尔更别打女变四神总何电数安少报才结反受目太量再感建务做接必场件计管期市直德资命山金指克许统区保至队形社便空决治展马科司五基眼书非则听白却界达光放强即像难且权思王象完设式色路记南品住告类求据程北边死张该交规万取拉格望觉术领共确传师观清今切院让识候带导争运笑飞风步改收根干造言联持组每济车亲极林服快办议往元英士证近失转夫令准布始怎呢存未远叫台单影具罗字爱击流备兵连调深商算质团集百需价花党华城石级整府离况亚请技际约示复病息究线似官火断精满支视消越器容照须九增研写称企八功吗包片史委乎查轻易早曾除农找装广显吧阿李标谈吃图念六引历首医局突专费号尽另周较注语仅考落青随选列武红响虽推势参希古众构房半节土投某案黑维革划敌致陈律足态护七兴派孩验责营星够章音跟志底站严巴例防族供效续施留讲型料终答紧黄绝奇察母京段依批群项故按河米围江织害斗双境客纪采举杀攻父苏密低朝友诉止细愿千值仍男钱破网热助倒育属坐帝限船脸职速刻乐否刚威毛状率甚独球般普怕弹校苦创假久错承印晚兰试股拿脑预谁益阳若哪微尼继送急血惊伤素药适波夜省初喜卫源食险待述陆习置居劳财环排福纳欢雷警获模充负云停木游龙树疑层冷洲冲射略范竟句室异激汉村哈策演简卡罪判担州静退既衣您宗积余痛检差富灵协角占配征修皮挥胜降阶审沉坚善妈刘读啊超免压银买皇养伊怀执副乱抗犯追帮宣佛岁航优怪香著田铁控税左右份穿艺背阵草脚概恶块顿敢守酒岛托央户烈洋哥索胡款靠评版宝座释景顾弟登货互付伯慢欧换闻危忙核暗姐介坏讨丽良序升监临亮露永呼味野架域沙掉括舰鱼杂误湾吉减编楚肯测败屋跑梦散温困剑渐封救贵枪缺楼县尚毫移娘朋画班智亦耳恩短掌恐遗固席松秘谢鲁遇康虑幸均销钟诗藏赶剧票损忽巨炮旧端探湖录叶春乡附吸予礼港雨呀板庭妇归睛饭额含顺输摇招婚脱补谓督毒油疗旅泽材灭逐莫笔亡鲜词圣择寻厂睡博勒烟授诺伦岸奥唐卖俄炸载洛健堂旁宫喝借君禁阴园谋避抓荣姑孙逃牙束跳顶玉镇雪午练迫爷篇肉嘴馆遍凡础洞卷坦牛宁纸诸训私庄祖丝翻暴森塔默握戏隐熟骨访弱蒙歌店鬼软典欲萨伙遭盘爸扩盖弄雄稳忘亿刺拥徒姆杨齐赛趣曲刀床迎冰虚玩析窗醒妻透购替塞努休虎扬途侵刑绿兄迅套贸毕唯谷轮库迹尤竞街促延亡芯染",
    "們這個來時說為國會學對開關與經麼現當沒動進過還後發裡樣實點從長機將兩間應戰頭體為無與舊門燈風滿樓見東聲書畫夢遠裡輕輕搖晃開斑駁屋盞將熄油燈傳鼓催促遠行封墨跡淡卻仍辨落款窗縫鑽進來吹頁人心事抬頭望向北方處雪尚抵達春天霧散岸邊船隻歸港潮聲依舊月照青石階");

pub const UTF8_BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

/// 文件超过此阈值时优先走流式索引（仅按行扫描，不把正文载入内存）。
pub const DEFAULT_STREAM_THRESHOLD: u64 = 2 * 1024 * 1024;
/// 流式索引的固定读缓冲大小。
pub const STREAM_BUF_BYTES: usize = 64 * 1024;
/// 流式扫描时缓存单行用于标题判定的上限；超过即不可能是标题行（标题 ≤60 字符），不再占用内存。
const MAX_HEADING_LINE_BYTES: usize = 512;
/// 单次按区间读取的最大字节数，防止异常索引造成超大分配。
pub const MAX_READ_RANGE_BYTES: usize = 256 * 1024 * 1024;

/// 单章字节区间：`start..end` 为半开区间。
///
/// 偏移语义随所属结构而定：
/// - [`TxtBook`] 内存模式 / [`index_chapters_str`]：解码后 UTF-8 `String` 的字节偏移；
/// - 流式模式：原始文件字节偏移（UTF-8，BOM 计入偏移）。
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TxtChapter {
    pub title: String,
    pub start: u64,
    pub end: u64,
}

/// 可序列化的 TXT 索引（用于导入建档/持久化章节目录）。
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TxtIndex {
    pub encoding: String,
    pub file_len: u64,
    pub streaming: bool,
    pub chapters: Vec<TxtChapter>,
}

/// 已打开的 TXT 本地书。
///
/// - 小文件（≤ [`DEFAULT_STREAM_THRESHOLD`]）或非 UTF-8 大文件：解码后全文驻留内存；
/// - UTF-8 大文件：流式索引只保留章节目录，[`TxtBook::chapter_text`] 按区间从磁盘读取。
#[derive(Debug, Clone)]
pub struct TxtBook {
    encoding: String,
    file_len: u64,
    streaming: bool,
    path: Option<PathBuf>,
    text: Option<String>,
    chapters: Vec<TxtChapter>,
}

impl TxtBook {
    /// 从内存字节打开（全量解码 + 分章），不关联磁盘路径。
    pub fn from_bytes(bytes: &[u8], custom_toc_rule: Option<&str>) -> Result<Self, LocalError> {
        let (text, encoding) = decode_text(bytes)?;
        let chapters = index_chapters_str(&text, custom_toc_rule)?;
        Ok(Self {
            encoding: encoding.to_string(),
            file_len: bytes.len() as u64,
            streaming: false,
            path: None,
            text: Some(text),
            chapters,
        })
    }

    /// 打开磁盘 TXT：大文件优先流式索引；遇到非 UTF-8 大文件退回全量解码，保证 GBK/UTF-16 可读。
    pub fn open(path: &Path, custom_toc_rule: Option<&str>) -> Result<Self, LocalError> {
        let meta = std::fs::metadata(path).map_err(|e| LocalError::Io(e.to_string()))?;
        if !meta.is_file() {
            return Err(LocalError::Io(format!("不是普通文件: {}", path.display())));
        }
        let file_len = meta.len();
        if file_len > DEFAULT_STREAM_THRESHOLD {
            match index_txt_streaming(path, custom_toc_rule) {
                Ok(mut index) => {
                    index.file_len = file_len;
                    return Ok(Self {
                        encoding: index.encoding,
                        file_len,
                        streaming: true,
                        path: Some(path.to_path_buf()),
                        text: None,
                        chapters: index.chapters,
                    });
                }
                Err(LocalError::Decode(_)) => {
                    // 非 UTF-8（UTF-16/GB18030/Big5）大文件：S4 同款流式路径不适用，退回全量解码。
                }
                Err(e) => return Err(e),
            }
        }
        let bytes = std::fs::read(path).map_err(|e| LocalError::Io(e.to_string()))?;
        let mut book = Self::from_bytes(&bytes, custom_toc_rule)?;
        book.file_len = file_len;
        book.path = Some(path.to_path_buf());
        Ok(book)
    }

    pub fn encoding(&self) -> &str {
        &self.encoding
    }

    pub fn file_len(&self) -> u64 {
        self.file_len
    }

    /// 是否采用磁盘流式索引（正文未载入内存）。
    pub fn is_streaming(&self) -> bool {
        self.streaming
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn chapters(&self) -> &[TxtChapter] {
        &self.chapters
    }

    /// 内存模式下的解码原文；流式模式返回 `None`。
    pub fn decoded_text(&self) -> Option<&str> {
        self.text.as_deref()
    }

    pub fn index(&self) -> TxtIndex {
        TxtIndex {
            encoding: self.encoding.clone(),
            file_len: self.file_len,
            streaming: self.streaming,
            chapters: self.chapters.clone(),
        }
    }

    /// 按章节下标读取正文，统一把换行规范化为 `\n`。
    ///
    /// 内存模式直接从解码文本切片；流式模式按 `start..end` seek 读取，不加载全文。
    pub fn chapter_text(&self, index: usize) -> Result<String, LocalError> {
        let len = self.chapters.len();
        let chapter = self
            .chapters
            .get(index)
            .ok_or(LocalError::OutOfRange { index, len })?;
        let raw = if let Some(text) = &self.text {
            let start = chapter.start as usize;
            let end = chapter.end as usize;
            text.get(start..end)
                .ok_or_else(|| LocalError::Decode(format!("章节区间不在字符边界: {start}..{end}")))?
                .to_string()
        } else {
            let path = self
                .path
                .as_deref()
                .ok_or_else(|| LocalError::Io("流式 TXT 缺少文件路径".into()))?;
            read_txt_range(path, chapter.start, chapter.end)?
        };
        Ok(normalize_newlines(&raw))
    }
}

fn has_bom(bytes: &[u8], bom: &[u8]) -> bool {
    bytes.starts_with(bom)
}

/// 检测编码并严格解码。BOM 优先 → 合法 UTF-8 → GB18030 与 Big5 候选按“严格解码 + 常用字比例”择优。
pub fn decode_text(bytes: &[u8]) -> Result<(String, &'static str), LocalError> {
    if has_bom(bytes, UTF8_BOM) {
        let s = std::str::from_utf8(&bytes[3..]).map_err(|e| LocalError::Decode(e.to_string()))?;
        return Ok((s.to_string(), "UTF-8"));
    }
    if has_bom(bytes, &[0xFF, 0xFE]) {
        let (cow, _, had_err) = encoding_rs::UTF_16LE.decode(&bytes[2..]);
        if had_err {
            return Err(LocalError::Decode("UTF-16LE 解码错误".into()));
        }
        return Ok((cow.into_owned(), "UTF-16LE"));
    }
    if has_bom(bytes, &[0xFE, 0xFF]) {
        let (cow, _, had_err) = encoding_rs::UTF_16BE.decode(&bytes[2..]);
        if had_err {
            return Err(LocalError::Decode("UTF-16BE 解码错误".into()));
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
        (None, None) => Err(LocalError::Decode("GB18030/Big5 严格解码均失败".into())),
    }
}

fn common_chars() -> &'static HashSet<char> {
    static SET: OnceLock<HashSet<char>> = OnceLock::new();
    SET.get_or_init(|| COMMON_CHARS.chars().collect())
}

fn common_char_score(s: &str) -> f64 {
    let common = common_chars();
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
            if (c as u32) < 0x20 || ((c as u32) >= 0xE000 && (c as u32) <= 0xF8FF) {
                hit = hit.saturating_sub(1);
            }
        }
    }
    if total == 0 {
        return 0.0;
    }
    hit as f64 / total as f64
}

fn builtin_heading_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?mi)^[ \t\u{3000}]{0,4}(?:第[0-9０-９零一二三四五六七八九十百千万两]+[章回节卷部集篇][^\r\n]{0,40}|(?:序章|楔子|引子|前言|尾声|后记|番外)[^\r\n]{0,40}|Chapter[ \t]+\d+[^\r\n]{0,60})[ \t\u{3000}]*$",
        )
        .expect("builtin heading regex")
    })
}

fn compile_custom_rule(custom_rule: Option<&str>) -> Result<Option<Regex>, LocalError> {
    match custom_rule {
        Some(rule) if !rule.trim().is_empty() => Regex::new(rule)
            .map(Some)
            .map_err(|e| LocalError::Rule(format!("TXT 目录规则无效: {e}"))),
        _ => Ok(None),
    }
}

fn is_heading(line: &str, builtin: &Regex, custom: Option<&Regex>) -> bool {
    let t = line.trim();
    if t.is_empty() || t.chars().count() > 60 {
        return false;
    }
    custom.is_some_and(|r| r.is_match(t)) || builtin.is_match(t)
}

/// 对已解码文本分章，返回章节标题与解码文本内的字节区间。
///
/// 与 S4 黄金口径一致：没有任何标题行时返回空章节目录（不擅自补“全文”章）。
pub fn index_chapters_str(
    text: &str,
    custom_toc_rule: Option<&str>,
) -> Result<Vec<TxtChapter>, LocalError> {
    let builtin = builtin_heading_re();
    let custom = compile_custom_rule(custom_toc_rule)?;
    let custom = custom.as_ref();
    let mut heads: Vec<(String, u64)> = Vec::new();
    let mut offset: u64 = 0;
    for line in text.split_inclusive('\n') {
        if is_heading(line, builtin, custom) {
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
        out.push(TxtChapter {
            title: heads[i].0.clone(),
            start: heads[i].1,
            end,
        });
    }
    Ok(out)
}

/// 大文件流式索引：固定 64KB 缓冲分块扫描，不把正文载入内存，也不缓存超长行。
///
/// 要求 UTF-8（无 BOM 或带 BOM）；返回的章节偏移为原始文件字节偏移（含 BOM 偏移）。
/// 逐块校验 UTF-8（跨块的多字节序列会拼接到下一块校验）；超过 `MAX_HEADING_LINE_BYTES`
/// 的行不可能是标题行，直接跳过且不累积缓冲。
pub fn index_txt_streaming(
    path: &Path,
    custom_toc_rule: Option<&str>,
) -> Result<TxtIndex, LocalError> {
    let custom = compile_custom_rule(custom_toc_rule)?;
    let mut f = File::open(path).map_err(|e| LocalError::Io(e.to_string()))?;
    let meta_len = f
        .metadata()
        .map_err(|e| LocalError::Io(e.to_string()))?
        .len();
    let mut head = [0u8; 4];
    let n = f
        .read(&mut head)
        .map_err(|e| LocalError::Io(e.to_string()))?;
    let bom_len: u64 = if n >= 3 && &head[..3] == UTF8_BOM {
        3
    } else {
        0
    };
    if n >= 2 && (head[..2] == [0xFF, 0xFE] || head[..2] == [0xFE, 0xFF]) {
        return Err(LocalError::Decode("大文件流式索引仅支持 UTF-8".into()));
    }
    f.seek(SeekFrom::Start(bom_len))
        .map_err(|e| LocalError::Io(e.to_string()))?;

    let builtin = builtin_heading_re();
    let custom = custom.as_ref();
    let mut heads: Vec<(String, u64)> = Vec::new();
    let mut chunk = vec![0u8; STREAM_BUF_BYTES];
    let mut utf8_carry: Vec<u8> = Vec::new();
    let mut line_buf: Vec<u8> = Vec::new();
    let mut line_overflow = false;
    let mut line_start: u64 = bom_len;
    let mut file_offset: u64 = bom_len;

    loop {
        let read = f
            .read(&mut chunk)
            .map_err(|e| LocalError::Io(e.to_string()))?;
        if read == 0 {
            break;
        }
        let bytes = &chunk[..read];
        validate_utf8_chunk(&mut utf8_carry, bytes, file_offset)?;

        let mut pos = 0usize;
        while pos < read {
            if let Some(rel) = bytes[pos..].iter().position(|&b| b == b'\n') {
                let nl = pos + rel;
                append_line_piece(&mut line_buf, &mut line_overflow, &bytes[pos..=nl]);
                if !line_overflow {
                    let line = std::str::from_utf8(&line_buf).map_err(|e| {
                        LocalError::Decode(format!("非 UTF-8 行 @ {line_start}: {e}"))
                    })?;
                    if is_heading(line, builtin, custom) {
                        heads.push((line.trim().to_string(), line_start));
                    }
                }
                line_buf.clear();
                line_overflow = false;
                line_start = file_offset + nl as u64 + 1;
                pos = nl + 1;
            } else {
                append_line_piece(&mut line_buf, &mut line_overflow, &bytes[pos..]);
                pos = read;
            }
        }
        file_offset += read as u64;
    }

    if !utf8_carry.is_empty() {
        return Err(LocalError::Decode(format!(
            "文件末尾 UTF-8 序列不完整 @ {file_offset}"
        )));
    }
    // 处理无结尾换行的最后一行。
    if line_start < meta_len && !line_overflow && !line_buf.is_empty() {
        let line = std::str::from_utf8(&line_buf)
            .map_err(|e| LocalError::Decode(format!("非 UTF-8 行 @ {line_start}: {e}")))?;
        if is_heading(line, builtin, custom) {
            heads.push((line.trim().to_string(), line_start));
        }
    }

    let mut chapters = Vec::with_capacity(heads.len());
    for i in 0..heads.len() {
        let end = if i + 1 < heads.len() {
            heads[i + 1].1
        } else {
            meta_len
        };
        chapters.push(TxtChapter {
            title: heads[i].0.clone(),
            start: heads[i].1,
            end,
        });
    }
    Ok(TxtIndex {
        encoding: "UTF-8".to_string(),
        file_len: meta_len,
        streaming: true,
        chapters,
    })
}

fn append_line_piece(buf: &mut Vec<u8>, overflow: &mut bool, piece: &[u8]) {
    if *overflow {
        return;
    }
    if buf.len() + piece.len() > MAX_HEADING_LINE_BYTES {
        buf.clear();
        *overflow = true;
        return;
    }
    buf.extend_from_slice(piece);
}

/// 校验本块 UTF-8，并把末尾不完整的多字节序列留给下一块。
fn validate_utf8_chunk(
    carry: &mut Vec<u8>,
    bytes: &[u8],
    file_offset: u64,
) -> Result<(), LocalError> {
    let combined: Vec<u8>;
    let slice: &[u8] = if carry.is_empty() {
        bytes
    } else {
        combined = [carry.as_slice(), bytes].concat();
        &combined
    };
    match std::str::from_utf8(slice) {
        Ok(_) => {
            carry.clear();
            Ok(())
        }
        Err(e) => {
            if e.error_len().is_none() {
                carry.clear();
                carry.extend_from_slice(&slice[e.valid_up_to()..]);
                Ok(())
            } else {
                Err(LocalError::Decode(format!(
                    "非 UTF-8 字节 @ ~{}",
                    file_offset + e.valid_up_to() as u64
                )))
            }
        }
    }
}

/// 按字节区间从磁盘读取原文（保留原始换行，不规范化）。区间必须落在 UTF-8 字符边界上。
pub fn read_txt_range(path: &Path, start: u64, end: u64) -> Result<String, LocalError> {
    if end < start {
        return Err(LocalError::Io(format!("非法区间: {start}..{end}")));
    }
    let range_len = end - start;
    if range_len > MAX_READ_RANGE_BYTES as u64 {
        return Err(LocalError::Io(format!(
            "区间过大: {range_len} 字节 > 上限 {MAX_READ_RANGE_BYTES}"
        )));
    }
    let mut f = File::open(path).map_err(|e| LocalError::Io(e.to_string()))?;
    let file_len = f
        .metadata()
        .map_err(|e| LocalError::Io(e.to_string()))?
        .len();
    if end > file_len {
        return Err(LocalError::Io(format!(
            "区间越界: {start}..{end} > 文件长度 {file_len}"
        )));
    }
    let len = range_len as usize;
    f.seek(SeekFrom::Start(start))
        .map_err(|e| LocalError::Io(e.to_string()))?;
    let mut buf = vec![0u8; len];
    f.read_exact(&mut buf)
        .map_err(|e| LocalError::Io(e.to_string()))?;
    String::from_utf8(buf).map_err(|e| LocalError::Decode(format!("区间非 UTF-8: {e}")))
}

/// 统一换行：`\r\n` 与 `\r` → `\n`。
pub fn normalize_newlines(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
}
