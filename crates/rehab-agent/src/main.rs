use std::env;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "Usage: rehab-agent doctor [--sources <directory>]
       rehab-agent --help | --version

Set REHAB_SOURCES to use a default document directory.";

fn main() -> ExitCode {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [] => println!("{USAGE}"),
        [arg] if arg == "--help" || arg == "-h" => println!("{USAGE}"),
        [arg] if arg == "--version" || arg == "-V" => {
            println!("rehab-agent {}", env!("CARGO_PKG_VERSION"));
        }
        [cmd] if cmd == "doctor" => {
            return doctor(env::var_os("REHAB_SOURCES").filter(|p| !p.is_empty()));
        }
        [cmd, flag, path] if cmd == "doctor" && flag == "--sources" && !path.is_empty() => {
            return doctor(Some(path.clone()));
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

fn doctor(sources: Option<OsString>) -> ExitCode {
    println!("version={}", env!("CARGO_PKG_VERSION"));
    println!("os={}", env::consts::OS);
    println!("arch={}", env::consts::ARCH);

    let Some(path) = sources.map(PathBuf::from) else {
        println!("sources=unconfigured");
        return ExitCode::SUCCESS;
    };
    match rehab_core::count_sources(&path) {
        Ok(counts) => {
            println!("sources={}", path.display());
            println!("markdown={}", counts.markdown);
            println!("html={}", counts.html);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Cannot scan '{}': {error}", path.display());
            ExitCode::FAILURE
        }
    }
}
