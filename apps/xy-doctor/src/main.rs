//! `xy-doctor` 可执行入口：只读优先的诊断命令行（XY-PLAN-014 M5-6）。

use std::process::ExitCode;

use xy_doctor::{render, usage, write_output, DoctorPaths, COMMANDS};

struct ParsedArgs {
    data_dir: Option<String>,
    output: Option<String>,
    command: Option<String>,
    help: bool,
}

fn parse_args(args: impl Iterator<Item = String>) -> Result<ParsedArgs, String> {
    let mut parsed = ParsedArgs {
        data_dir: None,
        output: None,
        command: None,
        help: false,
    };
    let mut iter = args.peekable();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => parsed.help = true,
            "--data-dir" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--data-dir 需要一个目录参数".to_string())?;
                parsed.data_dir = Some(value);
            }
            "--output" | "-o" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--output 需要一个文件路径参数".to_string())?;
                parsed.output = Some(value);
            }
            other if other.starts_with("--data-dir=") => {
                parsed.data_dir = Some(other["--data-dir=".len()..].to_string());
            }
            other if other.starts_with("--output=") => {
                parsed.output = Some(other["--output=".len()..].to_string());
            }
            other if other.starts_with('-') => {
                return Err(format!("未知选项：{other}"));
            }
            other => {
                if parsed.command.is_some() {
                    return Err(format!("多余的位置参数：{other}"));
                }
                parsed.command = Some(other.to_string());
            }
        }
    }
    Ok(parsed)
}

fn main() -> ExitCode {
    let parsed = match parse_args(std::env::args().skip(1)) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("xy-doctor: {error}\n{}", usage());
            return ExitCode::from(2);
        }
    };
    if parsed.help {
        println!("{}", usage());
        return ExitCode::SUCCESS;
    }
    let Some(command) = parsed.command.as_deref() else {
        eprintln!("xy-doctor: 缺少命令\n{}", usage());
        return ExitCode::from(2);
    };
    if !COMMANDS.contains(&command) {
        eprintln!(
            "xy-doctor: 未知命令 `{command}`；可用命令：{}",
            COMMANDS.join(" | ")
        );
        return ExitCode::from(2);
    }
    let paths = match DoctorPaths::resolve(parsed.data_dir.as_deref()) {
        Ok(paths) => paths,
        Err(error) => {
            eprintln!("xy-doctor: {error}");
            return ExitCode::from(1);
        }
    };
    let text = match render(command, &paths) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("xy-doctor: {error}");
            return ExitCode::from(1);
        }
    };
    println!("{text}");
    if let Some(output) = parsed.output.as_deref() {
        match write_output(&paths, output, &text) {
            Ok(path) => println!("output: {path}"),
            Err(error) => {
                eprintln!("xy-doctor: {error}");
                return ExitCode::from(1);
            }
        }
    }
    ExitCode::SUCCESS
}
