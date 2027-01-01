//! How this copy was installed, where a release has a file that replaces it whole rather
//! than its binaries alone. See `docs/design/updates.md`.

use std::path::{Path, PathBuf};

use super::feed::Version;
use super::{bundle, package, setup};

/// An installed copy that one file of a release replaces whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Whole {
    /// The macOS app bundle.
    Bundle(PathBuf),
    /// The folder the Windows installer filled.
    Setup(PathBuf),
    /// The Linux `.AppImage` file, which the binary runs from a mount of.
    AppImage(PathBuf),
    /// What the `.deb` put under `/usr`.
    Package,
}

impl Whole {
    /// The installed copy the running binary belongs to; none where it was only unpacked.
    pub fn running() -> Option<Self> {
        Self::around(&std::env::current_exe().ok()?)
    }

    /// The file to start `exe` by, which for an AppImage is not the binary in its mount.
    pub fn starts_from(exe: PathBuf) -> PathBuf {
        match Self::around(&exe) {
            Some(Self::AppImage(file)) => file,
            _ => exe,
        }
    }

    pub fn around(exe: &Path) -> Option<Self> {
        bundle::around(exe)
            .map(Self::Bundle)
            .or_else(|| setup::around(exe).map(Self::Setup))
            .or_else(|| package::around(exe).then_some(Self::Package))
            .or_else(|| {
                let [file, mount] = ["APPIMAGE", "APPDIR"].map(std::env::var_os);
                app_image(exe, file?.into(), Path::new(&mount?)).map(Self::AppImage)
            })
    }

    /// Whether an update may put the loose binaries in it instead, where a release has no
    /// file of its kind: a mounted AppImage is read-only, and `/usr` is the system's.
    pub fn takes_binaries(&self) -> bool {
        !matches!(self, Self::AppImage(_) | Self::Package)
    }

    /// What its file adds to the platform's key in the feed.
    pub fn suffix(&self) -> &'static str {
        match self {
            Self::Bundle(_) => "-app",
            Self::Setup(_) => "-setup",
            Self::AppImage(_) => "-appimage",
            Self::Package => "-deb",
        }
    }

    /// Whether the release file called `name` is of its kind, not an archive of binaries.
    pub fn is_replaced_by(&self, name: &str) -> bool {
        name.ends_with(match self {
            Self::Bundle(_) => "-app.tar.gz",
            Self::Setup(_) => "-setup.exe",
            Self::AppImage(_) => ".AppImage",
            Self::Package => ".deb",
        })
    }

    /// The version the system was told of when it was installed, older than the binary's
    /// where an update replaced the binaries alone.
    pub fn stated(&self) -> Option<Version> {
        match self {
            Self::Bundle(bundle) => bundle::version(bundle),
            Self::Setup(_) => setup::version(),
            // Replaced only ever whole, so the binary is never newer than the rest.
            Self::AppImage(_) | Self::Package => None,
        }
    }
}

/// The AppImage `file` when `exe` runs from its `mount`: a program started from another
/// AppImage inherits both variables without being in it.
fn app_image(exe: &Path, file: PathBuf, mount: &Path) -> Option<PathBuf> {
    (!mount.as_os_str().is_empty() && exe.starts_with(mount)).then_some(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_takes_its_own_file_and_never_the_loose_binaries() {
        let bundle = Whole::Bundle(PathBuf::from("Encrust.app"));
        let setup = Whole::Setup(PathBuf::from("Encrust"));
        assert!(bundle.is_replaced_by("encrust-macos-aarch64-app.tar.gz"));
        let app_image = Whole::AppImage(PathBuf::from("Encrust.AppImage"));
        assert!(setup.is_replaced_by("encrust-windows-x86_64-setup.exe"));
        assert!(app_image.is_replaced_by("encrust-linux-x86_64.AppImage"));
        assert!(Whole::Package.is_replaced_by("encrust-linux-x86_64.deb"));
        for whole in [bundle, setup, app_image, Whole::Package] {
            for loose in ["encrust-macos-aarch64.tar.gz", "encrust-windows-x86_64.zip"] {
                assert!(!whole.is_replaced_by(loose), "{whole:?} takes {loose}");
            }
        }
    }

    #[test]
    fn a_window_in_the_mount_belongs_to_the_app_image_and_one_outside_does_not() {
        let file = PathBuf::from("/home/me/Encrust.AppImage");
        let mount = Path::new("/tmp/.mount_x");
        let inside = mount.join("usr/bin/encrust-gui");
        assert_eq!(app_image(&inside, file.clone(), mount), Some(file.clone()));
        let outside = Path::new("/home/me/Encrust/encrust-gui");
        assert_eq!(app_image(outside, file.clone(), mount), None);
        assert_eq!(app_image(outside, file, Path::new("")), None);
    }

    #[test]
    fn a_copy_only_unpacked_is_not_an_installed_one() {
        assert_eq!(Whole::around(Path::new("/nonexistent/encrust-gui")), None);
    }
}
