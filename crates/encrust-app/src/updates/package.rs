//! The `.deb` as the update of a copy it installed: `apt` puts it in place once the system has
//! asked for the password. See `docs/design/updates.md`.

use std::io::Write;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

use super::UpdateError;

/// What the package manager keeps of an installed `encrust` package.
const RECORD: &str = "/var/lib/dpkg/info/encrust.list";
/// Asks for the password and runs a program as root.
const ASK: &str = "/usr/bin/pkexec";
/// Our part run as root, out of the package itself.
const HELPER: &str = "/usr/lib/encrust/install-update";
/// How `pkexec` ends when the user puts its question away, and when it could not ask.
const REFUSED: i32 = 126;
const NOT_ASKED: i32 = 127;

/// Whether `exe` came with the package and the system can take the next one from the window.
pub fn around(exe: &Path) -> bool {
    cfg!(target_os = "linux")
        && exe.starts_with("/usr")
        && [RECORD, ASK, HELPER]
            .iter()
            .all(|path| Path::new(path).is_file())
}

/// Installs the verified `package`. It goes to the helper by a pipe, so nothing can change it
/// on the way.
pub fn install(package: &[u8]) -> Result<(), UpdateError> {
    let failed = |error: std::io::Error| UpdateError::Package(error.to_string());
    let mut child = Command::new(ASK)
        .args(["--disable-internal-agent", HELPER])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    if let Some(mut pipe) = child.stdin.take()
        && let Err(error) = pipe.write_all(package)
    {
        // A question put away closes the pipe; how the program ended says more than this.
        tracing::debug!(%error, "the installer took only part of the package");
    }
    let output = child.wait_with_output().map_err(failed)?;
    outcome(output.status, &String::from_utf8_lossy(&output.stderr))
}

/// What the end of the installer means, with the last thing it said where it failed.
fn outcome(status: ExitStatus, said: &str) -> Result<(), UpdateError> {
    if status.success() {
        return Ok(());
    }
    match status.code() {
        Some(REFUSED) => Err(UpdateError::Cancelled),
        Some(NOT_ASKED) => Err(UpdateError::Password),
        _ => {
            let last = said.lines().map(str::trim).rfind(|line| !line.is_empty());
            Err(UpdateError::Package(last.unwrap_or_default().to_owned()))
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::process::ExitStatusExt;

    use super::*;

    fn ended(code: i32, said: &str) -> Result<(), UpdateError> {
        outcome(ExitStatus::from_raw(code << 8), said)
    }

    #[test]
    fn a_question_put_away_leaves_the_offer_standing() {
        assert!(ended(0, "").is_ok());
        assert!(matches!(ended(126, ""), Err(UpdateError::Cancelled)));
        assert!(matches!(ended(127, ""), Err(UpdateError::Password)));
    }

    #[test]
    fn a_failed_install_says_the_last_thing_apt_said() {
        let said = "Reading package lists...\nE: Unable to correct problems\n\n";
        let Err(UpdateError::Package(why)) = ended(100, said) else {
            panic!("the package manager refused it");
        };
        assert_eq!(why, "E: Unable to correct problems");
    }

    #[test]
    fn a_copy_outside_usr_came_with_no_package() {
        assert!(!around(Path::new("/home/me/Encrust/encrust-gui")));
    }
}
