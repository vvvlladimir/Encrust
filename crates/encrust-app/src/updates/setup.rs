//! The Windows installer as the update of a copy it installed: it alone renews the file
//! types, shortcuts and version Windows was told of. See `docs/design/updates.md`.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use super::UpdateError;
use super::feed::Version;

/// What the installer leaves beside the window, and an unpacked archive does not have.
const UNINSTALLER: &str = "uninstall.exe";
const WINDOW: &str = "encrust-gui.exe";
const CLI: &str = "encrust.exe";
/// Where the installer keeps the version it installed.
const UNINSTALL_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Encrust";
const PREFIX: &str = "encrust-setup-";
/// How long a fetched installer is left alone: another window may be about to run it.
const KEPT: Duration = Duration::from_secs(24 * 60 * 60);

/// The folder the installer filled around `exe`, if it did.
pub fn around(exe: &Path) -> Option<PathBuf> {
    let folder = exe.parent()?;
    folder
        .join(UNINSTALLER)
        .is_file()
        .then(|| folder.to_path_buf())
}

/// The version Windows lists the installed copy under.
pub fn version() -> Option<Version> {
    let query = ["query", UNINSTALL_KEY, "/v", "DisplayVersion"];
    let answer = system_tool("reg.exe").args(query).output().ok()?;
    stated_in(&String::from_utf8_lossy(&answer.stdout))
}

/// The version in what `reg query` prints: name, type and value on one line.
fn stated_in(answer: &str) -> Option<Version> {
    let (_, value) = answer.split_once("REG_SZ")?;
    Version::parse(value.lines().next()?.trim()).ok()
}

/// Writes the verified installer where it waits for the window to close.
pub fn keep(bytes: &[u8]) -> Result<PathBuf, UpdateError> {
    let path = std::env::temp_dir().join(format!("{PREFIX}{}.exe", std::process::id()));
    fs::write(&path, bytes).map_err(|source| UpdateError::Replace {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Removes the installers earlier updates ran.
pub fn sweep() {
    let Ok(entries) = fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for entry in entries.flatten() {
        let age = entry.metadata().and_then(|facts| facts.modified());
        let is_old = age.is_ok_and(|at| at.elapsed().is_ok_and(|age| age > KEPT));
        if is_old && entry.file_name().to_string_lossy().starts_with(PREFIX) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Whether anything else runs that the installer would end or could not write over: it ends
/// every window by name, with whatever is not saved in it.
pub fn is_held(folder: &Path) -> bool {
    let filter = format!("IMAGENAME eq {WINDOW}");
    let others = system_tool("tasklist.exe")
        .args(["/FO", "CSV", "/NH", "/FI", &filter])
        .output()
        .map_or(true, |answer| {
            !names_only(&String::from_utf8_lossy(&answer.stdout), std::process::id())
        });
    let cli = folder.join(CLI);
    // Windows opens no running program for writing.
    others || (cli.is_file() && fs::OpenOptions::new().write(true).open(cli).is_err())
}

/// Whether a `tasklist` answer lists `own` and no other process. One without `own`, which runs,
/// is a failure to answer and says nothing of the others.
fn names_only(answer: &str, own: u32) -> bool {
    let ids = answer
        .lines()
        .filter_map(|line| line.split("\",\"").nth(1)?.parse::<u32>().ok());
    ids.collect::<Vec<_>>() == [own]
}

/// Runs the installer over `folder`: with its progress and the window started after it, or
/// unseen when the window was closed for good.
pub fn run(installer: &Path, folder: &Path, restart: bool) -> io::Result<()> {
    let mut command = Command::new(installer);
    command.args(if restart {
        ["/P", "/R", "/NS"].as_slice()
    } else {
        ["/S", "/NS"].as_slice()
    });
    target(&mut command, folder);
    command.spawn().map(drop)
}

/// Names the folder as the installer wants it: last, and unquoted even with a space in it.
fn target(command: &mut Command, folder: &Path) {
    let mut argument = OsString::from("/D=");
    argument.push(folder);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::raw_arg(command, argument);
    #[cfg(not(windows))]
    command.arg(argument);
}

/// A tool of Windows itself, by its full path and without a console window.
fn system_tool(name: &str) -> Command {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    #[cfg_attr(not(windows), expect(unused_mut))]
    let mut command = Command::new(Path::new(&root).join("System32").join(name));
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::os::windows::process::CommandExt::creation_flags(&mut command, CREATE_NO_WINDOW);
    }
    command
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_folder_with_the_uninstaller_was_filled_by_the_installer() {
        let folder = std::env::temp_dir().join(format!("encrust-setup-of-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("the temporary directory is writable");
        let exe = folder.join(WINDOW);
        assert_eq!(around(&exe), None, "an unpacked archive");
        fs::write(folder.join(UNINSTALLER), b"").expect("written");
        assert_eq!(around(&exe), Some(folder));
    }

    #[test]
    fn the_registry_answer_states_the_version() {
        let answer =
            format!("\r\n{UNINSTALL_KEY}\r\n    DisplayVersion    REG_SZ    0.9.0\r\n\r\n");
        assert_eq!(stated_in(&answer), Version::parse("0.9.0").ok());
        assert_eq!(stated_in("ERROR: The system was unable to find"), None);
    }

    #[test]
    fn another_window_is_told_from_this_one() {
        let line = |id: u32| format!("\"{WINDOW}\",\"{id}\",\"Console\",\"1\",\"90,120 K\"\r\n");
        assert!(names_only(&line(7), 7));
        assert!(!names_only(&(line(7) + &line(8)), 7));
    }

    #[test]
    fn an_answer_that_misses_this_window_does_not_let_the_installer_run() {
        for answer in ["", "INFO: No tasks are running.\r\n"] {
            assert!(!names_only(answer, 7), "{answer:?}");
        }
    }
}
