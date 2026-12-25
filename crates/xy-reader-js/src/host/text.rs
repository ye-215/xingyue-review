//! 时间/章节号/文本转换辅助（旧 `xy-js/src/host.rs` 迁移）。

use chrono::{FixedOffset, TimeZone};
use regex::Regex;

pub fn time_format(ts_ms: i64, fmt: &str, offset_hours: i32) -> String {
    let fmt = if fmt.is_empty() {
        "yyyy/MM/dd HH:mm"
    } else {
        fmt
    };
    let off = FixedOffset::east_opt(offset_hours * 3600)
        .unwrap_or_else(|| FixedOffset::east_opt(0).unwrap());
    let dt = match off.timestamp_millis_opt(ts_ms) {
        chrono::LocalResult::Single(d) => d,
        _ => return String::new(),
    };
    // 按长度优先替换 token
    let mut out = String::new();
    let mut rest = fmt;
    while !rest.is_empty() {
        let tokens: &[(&str, String)] = &[
            ("yyyy", dt.format("%Y").to_string()),
            ("MM", dt.format("%m").to_string()),
            ("dd", dt.format("%d").to_string()),
            ("HH", dt.format("%H").to_string()),
            ("mm", dt.format("%M").to_string()),
            ("ss", dt.format("%S").to_string()),
        ];
        let mut hit = false;
        for (t, val) in tokens {
            if rest.starts_with(t) {
                out.push_str(val);
                rest = &rest[t.len()..];
                hit = true;
                break;
            }
        }
        if !hit {
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
    }
    out
}

pub fn to_num_chapter(s: &str) -> i64 {
    let re = Regex::new(r"\d+").unwrap();
    if let Some(m) = re.find(s) {
        if let Ok(n) = m.as_str().parse::<i64>() {
            return n;
        }
    }
    let mut total: i64 = 0;
    let mut section: i64 = 0;
    let mut num: i64 = 0;
    let digit = |c: char| -> Option<i64> {
        Some(match c {
            '零' | '〇' => 0,
            '一' | '壹' => 1,
            '二' | '两' | '贰' => 2,
            '三' | '叁' => 3,
            '四' | '肆' => 4,
            '五' | '伍' => 5,
            '六' | '陆' => 6,
            '七' | '柒' => 7,
            '八' | '捌' => 8,
            '九' | '玖' => 9,
            _ => return None,
        })
    };
    for c in s.chars() {
        if let Some(d) = digit(c) {
            num = d;
        } else if c == '十' || c == '拾' {
            section += if num == 0 { 10 } else { num * 10 };
            num = 0;
        } else if c == '百' || c == '佰' {
            section += num * 100;
            num = 0;
        } else if c == '千' || c == '仟' {
            section += num * 1000;
            num = 0;
        } else if c == '万' || c == '萬' {
            total += (section + num) * 10000;
            section = 0;
            num = 0;
        } else if c.is_ascii_digit() {
            num = num * 10 + (c as i64 - '0' as i64);
        }
    }
    total + section + num
}
