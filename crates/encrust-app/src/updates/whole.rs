//! How this copy was installed, where a release has a file that replaces it whole rather
//! than its binaries alone. See `docs/design/updates.md`.

use std::path::{Path, PathBuf};

use super::feed::Version;
use super::{bundle, setup};

/// An installed copy that one file of a release replaces whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Whole {
    /// The macOS app bundle.
    Bundle(PathBuf),
    /// The folder the Windows installer filled.
    Setup(PathBuf),
}

impl Whole {
    /// The installed copy the running binary belongs to; none where it was only unpacked.
    pub fn running() -> Option<Self> {
        Self::around(&std::env::current_exe().ok()?)
    }

    pub fn around(exe: &Path) -> Option<Self> {
        bundle::around(exe)
            .map(Self::Bundle)
            .or_else(|| setup::around(exe).map(Self::Setup))
    }

    /// What its file adds to the platform's key in the feed.
    pub fn suffix(&self) -> &'static str {
        match self {
            Self::Bundle(_) => "-app",
            Self::Setup(_) => "-setup",
        }
    }

    /// Whether the release file called `name` is of its kind, not an archive of binaries.
    pub fn is_replaced_by(&self, name: &str) -> bool {
        name.ends_with(match self {
            Self::Bundle(_) => "-app.tar.gz",
            Self::Setup(_) => "-setup.exe",
        })
    }

    /// The version the system was told of when it was installed, older than the binary's
    /// where an update replaced the binaries alone.
    pub fn stated(&self) -> Option<Version> {
        match self {
            Self::Bundle(bundle) => bundle::version(bundle),
            Self::Setup(_) => setup::version(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_takes_its_own_file_and_never_the_loose_binaries() {
        let bundle = Whole::Bundle(PathBuf::from("Encrust.app"));
        let setup = Whole::Setup(PathBuf::from("Encrust"));
        assert!(bundle.is_replaced_by("encrust-macos-aarch64-app.tar.gz"));
        assert!(setup.is_replaced_by("Encrust-windows-x86_64-setup.exe"));
        for whole in [bundle, setup] {
            for loose in ["encrust-macos-aarch64.tar.gz", "encrust-windows-x86_64.zip"] {
                assert!(!whole.is_replaced_by(loose), "{whole:?} takes {loose}");
            }
        }
    }

    #[test]
    fn a_copy_only_unpacked_is_not_an_installed_one() {
        assert_eq!(Whole::around(Path::new("/nonexistent/encrust-gui")), None);
    }
}
