// Without it Windows opens a console beside the window, see docs/decisions/0288.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::path::PathBuf;

use anyhow::Result;

fn main() -> Result<()> {
    // The arguments are files to open and nothing else; the `encrust` command line is the place
    // for a real command line.
    let files: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    encrust_app::run(files)
}
