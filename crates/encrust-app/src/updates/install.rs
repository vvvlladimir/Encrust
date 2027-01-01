//! Fetching the feed and the archive, and putting the new binaries where the old ones are.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

use super::feed::{self, Download, FEED_URL, Offer, Version};
use super::progress::{Progress, Step};
use super::whole::Whole;
use super::{UpdateError, bundle, dev, package, setup, verify};
use crate::i18n::tr;

/// The feed is a few kilobytes; anything near this is not the feed.
const FEED_LIMIT: u64 = 1 << 20;
/// A release archive is tens of megabytes; this is room for growth, not a target.
const ARCHIVE_LIMIT: u64 = 512 << 20;

const FEED_TIMEOUT: Duration = Duration::from_secs(20);
const ARCHIVE_TIMEOUT: Duration = Duration::from_secs(15 * 60);

/// The archive's directory, renamed with the binaries so that a window that still reads
/// `encrust/encrust` as itself finds nothing rather than the command line (ADR 0176).
const DIR: &str = "Encrust";
/// The two binaries of the archive, inside [`DIR`] as `release.yml` packs it.
const APP: &str = if cfg!(windows) {
    "encrust-gui.exe"
} else {
    "encrust-gui"
};
const CLI: &str = if cfg!(windows) {
    "encrust.exe"
} else {
    "encrust"
};

/// The binaries a verified archive holds.
struct Binaries {
    app: Vec<u8>,
    cli: Option<Vec<u8>>,
}

/// What the feed offers a build at `running`.
pub fn check(running: Version) -> Result<Option<Offer>, UpdateError> {
    let url = dev::feed_url();
    let text = fetch(url.as_deref().unwrap_or(FEED_URL), FEED_LIMIT, FEED_TIMEOUT)?;
    let Some(whole) = Whole::running() else {
        return feed::read(&text, running, feed::platform());
    };
    let stated = whole.stated().unwrap_or(running);
    feed::read_whole(&text, running, stated, feed::platform(), &whole)
}

/// Downloads `download`, refuses it unless the release key signed it for `version`, and
/// replaces `exe` with what it holds, and the `encrust` beside `exe` when there is one, or
/// the whole installed copy around `exe` when the archive is made for one.
/// `progress` follows it, and stops the download when cancelled. Answers the Windows installer
/// that waits for the window to close, where that is what finishes it.
pub fn install(
    download: &Download,
    version: Version,
    exe: &Path,
    progress: &Progress,
) -> Result<Option<PathBuf>, UpdateError> {
    progress.enter(Step::Download);
    let archive = fetch_counted(&download.url, progress)?;
    progress.enter(Step::Verify);
    let expected = verify::trusted_comment(version, &download.archive);
    verify::verify(
        verify::RELEASE_KEY,
        &archive,
        &download.signature,
        &expected,
    )?;
    progress.enter(Step::Install);
    match Whole::around(exe).filter(|whole| whole.is_replaced_by(&download.archive)) {
        Some(Whole::Bundle(bundle)) => bundle::replace(&bundle, &archive)?,
        Some(Whole::Setup(_)) => return setup::keep(&archive).map(Some),
        Some(Whole::AppImage(file)) => replace(&file, &archive)?,
        Some(Whole::Package) => package::install(&archive, version, &download.signature)?,
        None => swap(exe, &unpack(&archive, &download.archive)?)?,
    }
    Ok(None)
}

/// Starts the installed build at `exe`. A bundle is opened by the system, which then reads
/// its `Info.plist` afresh: the file types it declares are what an update may have changed.
pub fn start(exe: &Path) -> std::io::Result<()> {
    let mut command = match bundle::around(exe) {
        Some(around) => {
            let mut open = std::process::Command::new("/usr/bin/open");
            open.arg("-n").arg(around);
            open
        }
        None => std::process::Command::new(exe),
    };
    command.spawn().map(drop)
}

/// The binary this window was started from, or why the window must not replace it.
pub fn current_exe() -> Result<PathBuf, String> {
    if cfg!(debug_assertions) {
        return Err(tr!("update-dev-build"));
    }
    let exe = std::env::current_exe().map_err(|_| tr!("update-no-exe"))?;
    if cfg!(windows) && in_store_package(&exe) {
        return Err(tr!("update-by-store"));
    }
    if packaged(&exe) {
        return Err(tr!("update-by-package"));
    }
    if in_read_only_bundle() {
        return Err(tr!("update-move-app"));
    }
    Ok(exe)
}

/// Whether this window runs from the Store's package, which only the Store updates (ADR 0286).
pub fn from_store() -> bool {
    static STORE: LazyLock<bool> = LazyLock::new(|| {
        cfg!(windows) && std::env::current_exe().is_ok_and(|exe| in_store_package(&exe))
    });
    *STORE
}

/// Whether this window's bundle has to be moved before it can be replaced; asked of the system
/// once, as the window asks every frame.
fn in_read_only_bundle() -> bool {
    static READ_ONLY: LazyLock<bool> = LazyLock::new(|| {
        let bundle = std::env::current_exe()
            .ok()
            .as_deref()
            .and_then(bundle::around);
        bundle.is_some_and(|bundle| bundle::is_read_only(&bundle))
    });
    *READ_ONLY
}

/// Windows installs every MSIX package under a `WindowsApps` directory, on whichever drive.
fn in_store_package(exe: &Path) -> bool {
    exe.components()
        .any(|part| part.as_os_str().eq_ignore_ascii_case("WindowsApps"))
}

/// What lies under `/usr` is the package manager's to replace, and only the `.deb`'s can be
/// asked to from here.
fn packaged(exe: &Path) -> bool {
    cfg!(target_os = "linux") && exe.starts_with("/usr") && !package::around(exe)
}

/// Removes what a swap on Windows had to leave behind, the old binary it could not delete
/// while it ran. Called on start, when nothing runs it any more.
pub fn sweep() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = fs::remove_file(aside(&exe));
    }
    if cfg!(windows) {
        setup::sweep();
    }
}

fn fetch(url: &str, limit: u64, timeout: Duration) -> Result<Vec<u8>, UpdateError> {
    let failed = |source| fetch_failed(url, source);
    let mut response = agent(timeout).get(url).call().map_err(failed)?;
    response
        .body_mut()
        .with_config()
        .limit(limit)
        .read_to_vec()
        .map_err(failed)
}

/// The body at `url`, a chunk at a time so `progress` counts it and can stop it.
pub(crate) fn fetch_counted(url: &str, progress: &Progress) -> Result<Vec<u8>, UpdateError> {
    let failed = |source| fetch_failed(url, source);
    if progress.is_cancelled() {
        return Err(UpdateError::Cancelled);
    }
    let mut response = agent(ARCHIVE_TIMEOUT).get(url).call().map_err(failed)?;
    if let Some(total) = response.body().content_length() {
        progress.expect(total);
    }
    let mut reader = response
        .body_mut()
        .with_config()
        .limit(ARCHIVE_LIMIT)
        .reader();
    let (mut archive, mut chunk) = (Vec::new(), vec![0; CHUNK]);
    loop {
        if progress.is_cancelled() {
            return Err(UpdateError::Cancelled);
        }
        let read = reader
            .read(&mut chunk)
            .map_err(|error| failed(ureq::Error::Io(error)))?;
        if read == 0 {
            return Ok(archive);
        }
        archive.extend_from_slice(&chunk[..read]);
        progress.add(read as u64);
    }
}

fn agent(timeout: Duration) -> ureq::Agent {
    ureq::config::Config::builder()
        .timeout_global(Some(timeout))
        .user_agent(concat!("Encrust/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

fn fetch_failed(url: &str, source: ureq::Error) -> UpdateError {
    UpdateError::Fetch {
        url: url.to_owned(),
        source: Box::new(source),
    }
}

/// How much of the archive is read between two looks at whether it was cancelled, bytes.
const CHUNK: usize = 64 << 10;

fn unpack(archive: &[u8], name: &str) -> Result<Binaries, UpdateError> {
    let mut entries = if name.ends_with(".zip") {
        unzip(archive)?
    } else {
        untar(archive)?
    };
    let mut take = |file: &str| entries.remove(&format!("{DIR}/{file}"));
    let app = take(APP).ok_or_else(|| UpdateError::Missing(APP.to_owned()))?;
    Ok(Binaries {
        app,
        cli: take(CLI),
    })
}

type Entries = std::collections::BTreeMap<String, Vec<u8>>;

fn untar(archive: &[u8]) -> Result<Entries, UpdateError> {
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(archive));
    let mut entries = Entries::new();
    for entry in tar.entries().map_err(UpdateError::Archive)? {
        let mut entry = entry.map_err(UpdateError::Archive)?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let path = entry.path().map_err(UpdateError::Archive)?;
        let path = path.to_string_lossy().into_owned();
        let mut bytes = Vec::new();
        entry
            .read_to_end(&mut bytes)
            .map_err(UpdateError::Archive)?;
        entries.insert(path, bytes);
    }
    Ok(entries)
}

fn unzip(archive: &[u8]) -> Result<Entries, UpdateError> {
    let invalid = |error: zip::result::ZipError| UpdateError::Archive(error.into());
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(archive)).map_err(invalid)?;
    let mut entries = Entries::new();
    for index in 0..zip.len() {
        let mut file = zip.by_index(index).map_err(invalid)?;
        if !file.is_file() {
            continue;
        }
        let path = file.name().map_err(invalid)?.replace('\\', "/");
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(UpdateError::Archive)?;
        entries.insert(path, bytes);
    }
    Ok(entries)
}

/// Puts the binaries beside `exe` in place of the ones there. The command line is replaced
/// only where it was installed alongside.
fn swap(exe: &Path, binaries: &Binaries) -> Result<(), UpdateError> {
    replace_running(exe, &binaries.app)?;
    let cli = exe.with_file_name(CLI);
    if let Some(bytes) = &binaries.cli
        && cli.is_file()
    {
        replace(&cli, bytes)?;
    }
    Ok(())
}

/// Windows refuses to overwrite a binary that is running but lets it be renamed, so it is
/// moved aside first and swept away on the next start. Elsewhere a rename over it is enough.
fn replace_running(exe: &Path, bytes: &[u8]) -> Result<(), UpdateError> {
    if cfg!(windows) {
        let old = aside(exe);
        let failed = |source| UpdateError::Replace {
            path: exe.to_path_buf(),
            source,
        };
        let _ = fs::remove_file(&old);
        fs::rename(exe, &old).map_err(failed)?;
        if let Err(error) = replace_moved(exe, &old, bytes) {
            let _ = fs::rename(&old, exe);
            return Err(error);
        }
        return Ok(());
    }
    replace(exe, bytes)
}

/// Writes `bytes` to `target` with the permissions `from` has.
fn replace_moved(target: &Path, from: &Path, bytes: &[u8]) -> Result<(), UpdateError> {
    let failed = |source| UpdateError::Replace {
        path: target.to_path_buf(),
        source,
    };
    let permissions = fs::metadata(from).map_err(failed)?.permissions();
    let staged = staged(target);
    fs::write(&staged, bytes).map_err(failed)?;
    let placed =
        fs::set_permissions(&staged, permissions).and_then(|()| fs::rename(&staged, target));
    if let Err(error) = placed {
        let _ = fs::remove_file(&staged);
        return Err(failed(error));
    }
    Ok(())
}

/// Writes beside `target` and renames over it, so a failure halfway leaves the old binary
/// whole rather than a truncated one.
fn replace(target: &Path, bytes: &[u8]) -> Result<(), UpdateError> {
    replace_moved(target, target, bytes)
}

fn staged(target: &Path) -> PathBuf {
    target.with_extension("new")
}

fn aside(exe: &Path) -> PathBuf {
    exe.with_extension("old")
}

#[cfg(test)]
mod tests;
