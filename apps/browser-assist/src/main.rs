//! 星阅可选浏览器验证组件（Windows WebView2 sidecar，XY-ARCH-013）。
//! 由主程序按需临时启动：stdin 读 JSON、stdout 写 JSON、结束即退出，不驻留、不落盘 Cookie。

mod protocol;

use std::io::{Read, Write};

#[cfg(windows)]
mod windows_host;

fn main() {
    if std::env::args().any(|arg| arg == "--version") {
        println!("browser-assist {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    let mut input = Vec::new();
    if std::io::stdin()
        .take((protocol::MAX_INPUT_BYTES + 1) as u64)
        .read_to_end(&mut input)
        .is_err()
    {
        std::process::exit(2);
    }
    let Ok(request) = protocol::parse_input(&input) else {
        std::process::exit(2);
    };
    #[cfg(windows)]
    let result = windows_host::solve(&request);
    #[cfg(not(windows))]
    let result: Result<protocol::SidecarOutput, String> = {
        let _ = request;
        Err("webview2_requires_windows".into())
    };
    let Ok(page) = result else {
        std::process::exit(3);
    };
    let json = protocol::encode_output_with_result(
        &page.final_url,
        &page.body,
        page.cookies,
        &page.user_agent,
        page.script_result.as_deref(),
    );
    if std::io::stdout().write_all(json.as_bytes()).is_err() {
        std::process::exit(4);
    }
    let _ = std::io::stdout().flush();
}
