//! Legado `java.*`/`Parser.*` 宿主 API（模块拆分自旧 `xy-js/src/host.rs`，单文件 ≤400 行）。
//! 所有可观察行为经 `JobState`（job 作用域）与端口（`HttpFetcher`/`CookieStore`/`RuleBridge`）完成。

pub mod archive;
pub mod args;
pub mod cipher;
pub mod dispatch_crypto;
pub mod dispatch_io;
pub mod dispatch_rule;
pub mod dispatch_state;
pub mod dispatch_text;
pub mod hash;
pub mod legacy_cipher;
pub mod text;
mod webview;

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::Value;

use crate::job::JobState;

const UNSUPPORTED_APIS: &[&str] = &[
    "createAsymmetricCrypto",
    "createSign",
    "queryTTF",
    "queryBase64TTF",
    "replaceFont",
    "t2s",
    "s2t",
    "unrar_file",
    "get_rar_string_content",
    "get_rar_byte_array_content",
];

pub fn call(env: &Rc<RefCell<JobState>>, name: &str, args: &[Value]) -> Result<Value, String> {
    if let Some(r) = dispatch_state::dispatch(env, name, args) {
        return r;
    }
    if let Some(r) = dispatch_rule::dispatch(env, name, args) {
        return r;
    }
    if let Some(r) = dispatch_text::dispatch(env, name, args) {
        return r;
    }
    if let Some(r) = dispatch_crypto::dispatch(env, name, args) {
        return r;
    }
    if let Some(r) = dispatch_io::dispatch(env, name, args) {
        return r;
    }
    env.borrow_mut().note_missing(&format!("java.{name}"));
    if UNSUPPORTED_APIS.contains(&name) {
        Err(format!("unsupported_api: java.{name}"))
    } else {
        Err(format!("unknown_host_api: {name}"))
    }
}
