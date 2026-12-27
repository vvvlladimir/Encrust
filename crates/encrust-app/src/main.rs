// Without it Windows opens a console beside the window, see docs/decisions/0288.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::path::PathBuf;

#[cfg(target_os = "linux")]
use anyhow::Context;
use anyhow::Result;

/// How the `.deb`'s root helper runs this binary; see docs/design/updates.md.
#[cfg(target_os = "linux")]
const VERIFY_PACKAGE: &str = "--verify-package";

/// What the helper is told of the package it names, when it is the helper that asks.
#[cfg(target_os = "linux")]
fn verify_package() -> Option<Result<()>> {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().ok());
    let args = args.collect::<Option<Vec<_>>>()?;
    let [flag, file, version, signature] = &args[..] else {
        return None;
    };
    (flag == VERIFY_PACKAGE).then(|| {
        let package = std::fs::read(file).with_context(|| format!("cannot read {file}"))?;
        Ok(encrust_app::verify_package(&package, version, signature)?)
    })
}

fn main() -> Result<()> {
    #[cfg(target_os = "linux")]
    if let Some(verified) = verify_package() {
        return verified;
    }

    // One optional argument, the model to open on startup. Everything else is done in the
    // window; the `encrust` command line is the place for a real command line.
    let initial_model = std::env::args_os().nth(1).map(PathBuf::from);

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    encrust_app::run(initial_model.as_deref())
}
