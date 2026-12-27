//! Repository tasks run by hand. How `web` builds the browser window: `docs/design/web-build.md`.

mod app;
mod arch;
mod build_id;
mod file_types;
mod hygiene;
mod i18n;
mod licenses;
mod links;
mod man;
mod mcpb;
mod web;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "xtask", about = "Repository tasks for Encrust")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Builds the window for a browser, with threads, into a directory ready to serve.
    Web(web::Args),
    /// Writes the command line's man pages.
    Man(man::Args),
    /// Checks the dependency graph `docs/architecture.md` draws against the manifests.
    Arch(arch::Args),
    /// Holds functions, files and inline test modules to their size limits by a ratchet.
    Hygiene(hygiene::Args),
    /// Checks that every relative link in the repository's Markdown resolves, anchor and all.
    Links(links::Args),
    /// Writes the terms of every library a release ships, from the lockfile.
    Licenses(licenses::Args),
    /// Builds the window as a macOS app bundle macOS lets onto the local network, and opens it.
    App(app::Args),
    /// Packs the MCP server and the command line into a `.mcpb` bundle a chat app installs.
    Mcpb(mcpb::Args),
    /// Writes the extensions the window opens into the files that tell each system of them.
    FileTypes(file_types::Args),
    /// Lists, as Fluent to paste and translate, the window's messages a language lacks.
    I18n(i18n::Args),
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Web(args) => web::run(&args),
        Command::Man(args) => man::run(&args),
        Command::Arch(args) => arch::run(&args),
        Command::Hygiene(args) => hygiene::run(&args),
        Command::Links(args) => links::run(&args),
        Command::Licenses(args) => licenses::run(&args),
        Command::App(args) => app::run(&args),
        Command::FileTypes(args) => file_types::run(&args),
        Command::I18n(args) => i18n::run(&args),
        Command::Mcpb(args) => mcpb::run(&args),
    }
}

/// `path` with `/` between its parts, as the repository names it on every system.
fn slashed(path: &std::path::Path) -> String {
    let parts: Vec<_> = path.iter().map(|part| part.to_string_lossy()).collect();
    parts.join("/")
}
