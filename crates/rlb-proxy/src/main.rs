use arc_swap::ArcSwap;
use std::{env, path::PathBuf, process::ExitCode, sync::Arc};
use tokio::net::TcpListener;

use rlb_proxy::{config::Config, l4proxy, manager::Manager};

const DEFAULT_CONFIG: &str = "backend_example.toml";

#[tokio::main]
async fn main() -> ExitCode {
    let path: PathBuf = match env::args_os().nth(1) {
        Some(arg) => PathBuf::from(arg),

        None => {
            eprintln!("No config was given, using default: {DEFAULT_CONFIG}");
            PathBuf::from(DEFAULT_CONFIG)
        }
    };

    let config = match Config::load(&path) {
        Ok(config) => {
            println!("TOML file {:#?}", config);
            config
        }
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            return ExitCode::FAILURE;
        }
    };

    let manager = match Manager::from_config(&config) {
        Ok(m) => {
            // for future configuration reload w\o app restart app,
            // doc: https://docs.rs/arc-swap/latest/arc_swap/docs/performance/index.html
            Arc::new(ArcSwap::from_pointee(m))
        }
        Err(_) => {
            eprintln!("unsupported load balancing algorithm was given");
            return ExitCode::FAILURE;
        }
    };

    let listener = match TcpListener::bind(config.listen).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("cannot listen in {}: {e}", config.listen);
            return ExitCode::FAILURE;
        }
    };

    println!("Listenning on {}", config.listen);

    match l4proxy::run(listener, manager).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("proxy stopped: {e}");
            ExitCode::FAILURE
        }
    }
}
