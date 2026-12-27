//! The `.deb` as the update of a copy it installed: `apt` puts it in place once the system has
//! asked for the password. See `docs/design/updates.md`.

use std::io::Write;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

use super::feed::{self, Version};
use super::{UpdateError, verify};

/// The files the package manager put there with the `encrust` package, a path a line.
const RECORD: &str = "/var/lib/dpkg/info/encrust.list";
/// Asks for the password and runs a program as root.
const ASK: &str = "/usr/bin/pkexec";
/// Our part run as root, out of the package itself.
const HELPER: &str = "/usr/lib/encrust/install-update";
/// How `pkexec` ends when the user puts its question away, and when it got no leave: a wrong
/// password, or nothing to ask for one.
const REFUSED: i32 = 126;
const NOT_ALLOWED: i32 = 127;

/// Whether `exe` came with the package and the system can take the next one from the window.
pub fn around(exe: &Path) -> bool {
    cfg!(target_os = "linux")
        && exe.starts_with("/usr")
        && [ASK, HELPER].iter().all(|path| Path::new(path).is_file())
        && std::fs::read_to_string(RECORD).is_ok_and(|record| lists(&record, exe))
}

/// Whether `record` names `exe`: a copy put under `/usr/local` by hand is not the package's.
fn lists(record: &str, exe: &Path) -> bool {
    record.lines().any(|line| Path::new(line) == exe)
}

/// Refuses `package` unless the release key signed it as this system's `.deb` of `version`.
/// The helper asks this as root, where the word of whoever started it counts for nothing.
pub fn verify_package(package: &[u8], version: &str, signature: &str) -> Result<(), UpdateError> {
    let archive = format!("encrust-{}.deb", feed::platform().unwrap_or_default());
    let expected = verify::trusted_comment(Version::parse(version)?, &archive);
    verify::verify_release(package, signature, &expected)
}

/// Hands `package` to the helper by a pipe, with the `signature` it checks once more as root.
pub fn install(package: &[u8], version: Version, signature: &str) -> Result<(), UpdateError> {
    let failed = |error: std::io::Error| UpdateError::Package(error.to_string());
    let mut child = Command::new(ASK)
        .args(["--disable-internal-agent", HELPER])
        .args([&version.to_string(), signature])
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
        Some(NOT_ALLOWED) => Err(UpdateError::Password),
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
    fn only_a_window_the_package_lists_is_the_packages() {
        let record = "/.\n/usr\n/usr/bin\n/usr/bin/encrust\n/usr/bin/encrust-gui\n";
        assert!(lists(record, Path::new("/usr/bin/encrust-gui")));
        assert!(!lists(record, Path::new("/usr/local/bin/encrust-gui")));
    }

    #[test]
    fn the_helper_refuses_a_package_the_release_key_did_not_sign() {
        let stranger = include_str!("../../tests/fixtures/update/encrust-test.tar.gz.minisig");
        let package = include_bytes!("../../tests/fixtures/update/encrust-test.tar.gz");
        for signature in ["", stranger] {
            let verified = verify_package(package, "0.2.0", signature);
            assert!(matches!(verified, Err(UpdateError::Signature(_))));
        }
        let verified = verify_package(package, "latest", stranger);
        assert!(matches!(verified, Err(UpdateError::Version(_))));
    }

    #[test]
    fn a_copy_outside_usr_came_with_no_package() {
        assert!(!around(Path::new("/home/me/Encrust/encrust-gui")));
    }
}
