//! `cargo xtask web`: the window built for a browser, with threads, ready to serve. What
//! each step is for is in `docs/design/web-build.md`.

use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

#[derive(clap::Args)]
pub struct Args {
    /// The nightly toolchain to build with: threads in wasm rebuild the standard library.
    #[arg(long, default_value = "nightly")]
    toolchain: String,
    /// Where the page, its script and its module are put.
    #[arg(long, default_value = "target/web/dist")]
    out: PathBuf,
    /// Skips `wasm-opt`, for a build that only has to run.
    #[arg(long)]
    no_opt: bool,
    /// Only compiles, which is what CI needs: no bindings, no page.
    #[arg(long)]
    check: bool,
}

/// Every thread is a worker on one imported shared memory of wasm32's whole 4 GiB; the TLS exports
/// set a worker's thread-locals up.
const RUSTFLAGS: &str = concat!(
    "--cfg getrandom_backend=\"wasm_js\" ",
    "-C target-feature=+atomics,+bulk-memory,+mutable-globals ",
    "-C link-arg=--shared-memory ",
    "-C link-arg=--import-memory ",
    "-C link-arg=--max-memory=4294967296 ",
    "-C link-arg=--export=__wasm_init_tls ",
    "-C link-arg=--export=__tls_size ",
    "-C link-arg=--export=__tls_align ",
    "-C link-arg=--export=__tls_base",
);

/// Kept apart from the single-threaded builds, whose flags would otherwise rebuild it all.
const TARGET_DIR: &str = "target/web";

/// The module `wasm-bindgen` writes, and the name its first part keeps.
const MODULE: &str = "encrust_web_bg.wasm";

/// The module's JavaScript, beside it.
const BINDINGS: &str = "encrust_web.js";

/// Under the 25 MiB the site's host takes per file; see ADR 0511.
const PART_BYTES: usize = 20 * 1024 * 1024;

/// What the window fetches to be written in Chinese; see ADR 0536.
const CHINESE_FACE: &str = "IBMPlexSansSC-Regular.ttf";

const WASM: &str = "target/web/wasm32-unknown-unknown/release/encrust_web.wasm";

pub fn run(args: &Args) -> Result<()> {
    let root = workspace_root()?;
    let pkg = root.join(&args.out);

    step(
        Command::new("cargo")
            .current_dir(&root)
            .arg(format!("+{}", args.toolchain))
            .arg(if args.check { "check" } else { "build" })
            .args(["--release", "--locked", "-p", "encrust-web"])
            .args(["--target", "wasm32-unknown-unknown"])
            .args(["-Z", "build-std=panic_abort,std"])
            .env("CARGO_TARGET_DIR", TARGET_DIR)
            .env("CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS", RUSTFLAGS),
        "cargo build",
    )?;
    if args.check {
        return Ok(());
    }
    // A file left from an earlier build would be kept for offline use; only a directory
    // under `target/` is ours to empty.
    if pkg.starts_with(root.join("target")) && pkg.exists() {
        std::fs::remove_dir_all(&pkg).with_context(|| format!("cannot empty {}", pkg.display()))?;
    }
    step(
        Command::new("wasm-bindgen")
            .current_dir(&root)
            .args(["--target", "web", "--no-typescript", "--out-dir"])
            .arg(&pkg)
            .arg(WASM),
        "wasm-bindgen",
    )?;
    if !args.no_opt {
        let module = pkg.join(MODULE);
        step(
            Command::new("wasm-opt")
                .arg("-O3")
                .args([
                    "--enable-threads",
                    "--enable-bulk-memory",
                    "--enable-nontrapping-float-to-int",
                    "--enable-sign-ext",
                    "--enable-mutable-globals",
                    "--enable-reference-types",
                    "--enable-multivalue",
                ])
                .arg(&module)
                .arg("-o")
                .arg(&module),
            "wasm-opt",
        )?;
    }
    let parts = split_module(&pkg, PART_BYTES)?;
    copy_page(&root.join("crates/encrust-web/www"), &pkg)?;
    copy_icons(&root.join("assets/icon"), &pkg.join("icons"))?;
    let face = root.join("assets/fonts").join(CHINESE_FACE);
    std::fs::copy(&face, pkg.join(CHINESE_FACE))
        .with_context(|| format!("cannot copy {}", face.display()))?;
    // Served over a network is still handed over: the terms of the libraries in the module
    // go with it, as they do in the desktop archives. See ADR 0214.
    let notices = root.join(crate::licenses::FILE);
    std::fs::copy(&notices, pkg.join(crate::licenses::FILE)).with_context(|| {
        format!(
            "cannot copy {}; run `cargo xtask licenses`",
            notices.display()
        )
    })?;
    stamp_build(&pkg, &parts)?;
    println!("{}", pkg.display());
    Ok(())
}

fn step(command: &mut Command, name: &str) -> Result<()> {
    let status = command
        .status()
        .with_context(|| format!("cannot run {name}; see docs/design/web-build.md"))?;
    if !status.success() {
        bail!("{name} failed with {status}");
    }
    Ok(())
}

/// Cuts the module into files of at most `part_bytes` and returns their names in order.
fn split_module(pkg: &Path, part_bytes: usize) -> Result<Vec<String>> {
    let module = std::fs::read(pkg.join(MODULE)).context("cannot read the module")?;
    let mut names = Vec::new();
    for (index, part) in module.chunks(part_bytes).enumerate() {
        let name = match index {
            0 => MODULE.to_owned(),
            _ => format!("encrust_web_bg.{index}.wasm"),
        };
        std::fs::write(pkg.join(&name), part).with_context(|| format!("cannot write {name}"))?;
        names.push(name);
    }
    Ok(names)
}

fn copy_page(from: &Path, to: &Path) -> Result<()> {
    for entry in
        std::fs::read_dir(from).with_context(|| format!("cannot read {}", from.display()))?
    {
        let path = entry?.path();
        if path.is_file() {
            let name = path.file_name().unwrap_or_default();
            std::fs::copy(&path, to.join(name))
                .with_context(|| format!("cannot copy {}", path.display()))?;
        }
    }
    Ok(())
}

/// The icons the manifest names, under the names it gives them.
fn copy_icons(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to).with_context(|| format!("cannot create {}", to.display()))?;
    for (source, name) in [
        ("encrust.svg", "encrust.svg"),
        ("encrust-256.png", "encrust-256.png"),
        ("encrust-macos-512.png", "encrust-512.png"),
    ] {
        std::fs::copy(from.join(source), to.join(name))
            .with_context(|| format!("cannot copy {source}"))?;
    }
    Ok(())
}

/// Writes a build id taken from every file's bytes into the service worker, with the files it
/// keeps offline, and into the page, with the module's parts, size and first memory.
fn stamp_build(pkg: &Path, parts: &[String]) -> Result<()> {
    let mut files = Vec::new();
    listed(pkg, pkg, &mut files)?;
    // The worker itself and the header file are not pages, and the licence file is read
    // once by someone looking for it rather than needed offline.
    files.retain(|file| file != "sw.js" && file != "_headers" && file != crate::licenses::FILE);
    files.sort();
    let mut hasher = DefaultHasher::new();
    for file in &files {
        file.hash(&mut hasher);
        std::fs::read(pkg.join(file))?.hash(&mut hasher);
    }
    let build = format!("{}-{:016x}", env!("CARGO_PKG_VERSION"), hasher.finish());
    let kept: Vec<String> = std::iter::once("./".to_owned()).chain(files).collect();
    let mut module_bytes = 0;
    for part in parts {
        module_bytes += std::fs::metadata(pkg.join(part))
            .with_context(|| format!("cannot read the size of {part}"))?
            .len();
    }
    let bindings = std::fs::read_to_string(pkg.join(BINDINGS)).context("cannot read bindings")?;
    let memory_pages = initial_pages(&bindings)
        .with_context(|| format!("{BINDINGS} creates no memory the page could size"))?;
    stamp(
        &pkg.join("sw.js"),
        &[
            ("__BUILD__", build.clone()),
            ("__FILES__", format!("{kept:?}")),
        ],
    )?;
    stamp(
        &pkg.join("index.html"),
        &[
            ("__BUILD__", build),
            ("__MODULE_BYTES__", module_bytes.to_string()),
            ("__MODULE_PARTS__", format!("{parts:?}")),
            ("__MEMORY_PAGES__", memory_pages.to_string()),
        ],
    )
}

/// The pages of memory the module asks for at the least, as `wasm-bindgen` wrote them.
fn initial_pages(bindings: &str) -> Option<u32> {
    let (_, rest) = bindings.split_once("new WebAssembly.Memory({initial:")?;
    rest.split(|c: char| !c.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}

fn stamp(file: &Path, values: &[(&str, String)]) -> Result<()> {
    let mut source =
        std::fs::read_to_string(file).with_context(|| format!("cannot read {}", file.display()))?;
    for (name, value) in values {
        source = source.replace(name, value);
    }
    std::fs::write(file, source).with_context(|| format!("cannot write {}", file.display()))
}

/// Every file under `dir`, as a path relative to `root` with forward slashes.
fn listed(root: &Path, dir: &Path, files: &mut Vec<String>) -> Result<()> {
    for entry in std::fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))? {
        let path = entry?.path();
        if path.is_dir() {
            listed(root, &path, files)?;
        } else if let Ok(relative) = path.strip_prefix(root) {
            files.push(crate::slashed(relative));
        }
    }
    Ok(())
}

/// `cargo xtask` runs from wherever it was typed; the paths here are the workspace's.
fn workspace_root() -> Result<PathBuf> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .ancestors()
        .nth(2)
        .map(Path::to_path_buf)
        .context("xtask is not inside the workspace")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split(name: &str, module: &[u8]) -> (Vec<String>, Vec<Vec<u8>>) {
        let dir = std::env::temp_dir().join(format!("encrust-web-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("the temporary directory is writable");
        std::fs::write(dir.join(MODULE), module).expect("the directory was just made");
        let names = split_module(&dir, 4).expect("the module was just written");
        let parts = names
            .iter()
            .map(|name| std::fs::read(dir.join(name)).expect("the split names files it wrote"))
            .collect();
        std::fs::remove_dir_all(&dir).expect("the directory is this test's own");
        (names, parts)
    }

    #[test]
    fn the_first_memory_is_read_from_the_bindings() {
        let bindings =
            "memory: memory || new WebAssembly.Memory({initial:129,maximum:65536,shared:true}),";
        assert_eq!(initial_pages(bindings), Some(129));
        assert_eq!(initial_pages("memory: memory,"), None);
    }

    #[test]
    fn a_long_module_is_cut_into_parts_that_join_back_into_it() {
        let (names, parts) = split("long", b"0123456789");
        assert_eq!(
            names,
            [MODULE, "encrust_web_bg.1.wasm", "encrust_web_bg.2.wasm"]
        );
        assert!(parts.iter().all(|part| part.len() <= 4));
        assert_eq!(parts.concat(), b"0123456789");
    }

    #[test]
    fn a_module_of_exactly_one_part_stays_one_file() {
        let (names, parts) = split("short", b"0123");
        assert_eq!(names, [MODULE]);
        assert_eq!(parts.concat(), b"0123");
    }
}
