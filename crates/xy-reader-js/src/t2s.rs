//! 简繁转换（旧 `xy-js` T2S/S2T 语义）。

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::t2s_data::{S2T_DATA, T2S_DATA};

fn parse_pairs(data: &str) -> Vec<(char, char)> {
    data.lines()
        .filter_map(|line| {
            let mut p = line.split_whitespace();
            let a = u32::from_str_radix(p.next()?, 16).ok()?;
            let b = u32::from_str_radix(p.next()?, 16).ok()?;
            Some((char::from_u32(a)?, char::from_u32(b)?))
        })
        .collect()
}

fn t2s_map() -> &'static HashMap<char, char> {
    static M: OnceLock<HashMap<char, char>> = OnceLock::new();
    M.get_or_init(|| parse_pairs(T2S_DATA).into_iter().collect())
}

fn s2t_map() -> &'static HashMap<char, char> {
    static M: OnceLock<HashMap<char, char>> = OnceLock::new();
    M.get_or_init(|| {
        let mut m: HashMap<char, char> = parse_pairs(T2S_DATA)
            .into_iter()
            .map(|(t, s)| (s, t))
            .collect();
        for (a, b) in parse_pairs(S2T_DATA) {
            m.insert(a, b);
        }
        m
    })
}

pub fn t2s(s: &str) -> String {
    let m = t2s_map();
    s.chars().map(|c| *m.get(&c).unwrap_or(&c)).collect()
}

pub fn s2t(s: &str) -> String {
    let m = s2t_map();
    s.chars().map(|c| *m.get(&c).unwrap_or(&c)).collect()
}
