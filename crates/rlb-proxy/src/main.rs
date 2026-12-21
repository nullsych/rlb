use std::{env, path::PathBuf, process::ExitCode};

mod config;
use config::Config;

const DEFAULT_CONFIG: &str = "backend_example.toml";

fn main() -> ExitCode {
    let path: PathBuf = match env::args_os().nth(1) {
        Some(arg) => PathBuf::from(arg),

        None => {
            eprintln!("No config was given, using default: {DEFAULT_CONFIG}");
            PathBuf::from(DEFAULT_CONFIG)
        }
    };

    match Config::load(&path) {
        Ok(config) => {
            println!("Parsed config {:#?}", config);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprint!("{}: {e}", path.display());
            ExitCode::FAILURE
        }
    }
}
