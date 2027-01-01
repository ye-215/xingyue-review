fn main() {
    slint_build::compile("ui/app.slint").expect("failed to compile ui/app.slint");
    // 自测报告写入构建提交号；不在仓库内或 git 不可用时退化为 unknown（不伪造提交）。
    let commit = std::process::Command::new("git")
        .args(["rev-parse", "--short=12", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| "unknown".to_string());
    println!("cargo:rustc-env=XINGYUE_BUILD_COMMIT={commit}");
    println!("cargo:rerun-if-changed=.git/HEAD");
}
