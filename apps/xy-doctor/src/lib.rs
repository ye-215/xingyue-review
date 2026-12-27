//! 只读诊断命令行入口辅助：`xy-doctor [--data-dir DIR] [--output FILE] <命令>`。

pub mod cache;
pub mod diagnostics;
pub mod env;
pub mod paths;
pub mod schema;
pub mod sources;

pub use paths::DoctorPaths;

/// 支持的子命令（保持稳定、便于脚本与测试调用）。
pub const COMMANDS: [&str; 6] = [
    "env",
    "schema",
    "migrations",
    "cache",
    "sources",
    "diagnostics",
];

pub fn usage() -> String {
    format!(
        "xy-doctor {}\n用法：xy-doctor [--data-dir DIR] [--output FILE] <命令>\n命令：{}\n说明：只读优先；不会创建/迁移/写入业务数据库。",
        env!("CARGO_PKG_VERSION"),
        COMMANDS.join(" | ")
    )
}

/// 执行只读命令并返回可打印文本；`--output` 由调用方显式处理。
pub fn render(command: &str, paths: &DoctorPaths) -> Result<String, String> {
    match command {
        "env" => Ok(env::render(paths)),
        "schema" => schema::render_schema(paths),
        "migrations" => schema::render_migrations(paths),
        "cache" => cache::render(paths),
        "sources" => sources::render(paths),
        "diagnostics" => diagnostics::render(paths),
        other => Err(format!(
            "未知命令 `{other}`；可用命令：{}",
            COMMANDS.join(" | ")
        )),
    }
}

/// 显式输出文件写入：拒绝覆盖业务数据库文件本身。
pub fn write_output(paths: &DoctorPaths, output: &str, content: &str) -> Result<String, String> {
    let target = std::path::PathBuf::from(output);
    if target == paths.db_path() {
        return Err("拒绝把诊断输出写回业务数据库文件".into());
    }
    if let Some(parent) = target.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("创建输出目录失败：{error}"))?;
        }
    }
    std::fs::write(&target, content).map_err(|error| format!("写入输出文件失败：{error}"))?;
    Ok(target.to_string_lossy().to_string())
}
