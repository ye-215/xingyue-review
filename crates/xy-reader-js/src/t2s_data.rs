//! 简繁字表：`t2s_data.txt`（旧 `T2S`）与 `s2t_data.txt`（旧 `S2T` 覆盖表），
//! 每行 `源码点 目标码点` 十六进制；由旧 `xy-js/src/t2s_data.rs` 机械导出并校验条目数。

pub const T2S_DATA: &str = include_str!("t2s_data.txt");
pub const S2T_DATA: &str = include_str!("s2t_data.txt");
