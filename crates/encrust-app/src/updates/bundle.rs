//! The macOS app bundle the window runs from, replaced whole so what its `Info.plist` tells
//! the system never lags the binary. See `docs/design/updates.md`.

use std::fs;
use std::path::{Path, PathBuf};

use super::UpdateError;
use super::feed::Version;

/// What follows the platform in the name and feed key of an archive holding the whole bundle.
pub const SUFFIX: &str = "-app";
/// The bundle's directory inside that archive, as `release.yml` packs it.
const PACKED: &str = "Encrust.app";
const CONTENTS: &str = "Contents";
const APP: &str = "MacOS/encrust-gui";
/// Inside the bundle, so a swap is a rename on one volume and needs no right to its folder.
const STAGING: &str = ".update";

/// Whether the archive called `name` holds the whole bundle rather than loose binaries.
pub fn is_packed(name: &str) -> bool {
    name.strip_suffix(".tar.gz")
        .is_some_and(|stem| stem.ends_with(SUFFIX))
}

/// The bundle `exe` is the window of, if it runs from one.
pub fn around(exe: &Path) -> Option<PathBuf> {
    let bundle = exe.ancestors().nth(3)?;
    let is_bundle = bundle
        .extension()
        .is_some_and(|extension| extension == "app")
        && exe.starts_with(bundle.join(CONTENTS).join("MacOS"));
    is_bundle.then(|| bundle.to_path_buf())
}

/// The version the `Info.plist` of `bundle` states, older than the binary's where an update
/// replaced the binaries alone.
#[cfg(target_os = "macos")]
#[expect(deprecated, reason = "its successor only adds why a file did not read")]
pub fn version(bundle: &Path) -> Option<Version> {
    use objc2::runtime::AnyObject;
    use objc2_foundation::{NSDictionary, NSString, NSURL, ns_string};

    let plist = bundle.join(CONTENTS).join("Info.plist");
    let url = NSURL::fileURLWithPath(&NSString::from_str(plist.to_str()?));
    // SAFETY: a property list's top dictionary is keyed by strings, its values any object.
    let facts: objc2::rc::Retained<NSDictionary<NSString, AnyObject>> =
        unsafe { NSDictionary::dictionaryWithContentsOfURL(&url) }?;
    let stated = facts.objectForKey(ns_string!("CFBundleShortVersionString"))?;
    Version::parse(&stated.downcast::<NSString>().ok()?.to_string()).ok()
}

#[cfg(not(target_os = "macos"))]
pub fn version(_: &Path) -> Option<Version> {
    None
}

/// Puts the contents of the bundle packed in `archive` in place of those of `bundle`.
pub fn replace(bundle: &Path, archive: &[u8]) -> Result<(), UpdateError> {
    let staging = bundle.join(STAGING);
    let _ = fs::remove_dir_all(&staging);
    let placed = unpack(archive, &staging).and_then(|()| swap(bundle, &staging));
    // The old contents wait in the staging directory and are all there is if neither went back.
    if bundle.join(CONTENTS).exists() {
        let _ = fs::remove_dir_all(&staging);
    }
    placed
}

fn unpack(archive: &[u8], staging: &Path) -> Result<(), UpdateError> {
    fs::create_dir(staging).map_err(|source| UpdateError::Replace {
        path: staging.to_path_buf(),
        source,
    })?;
    tar::Archive::new(flate2::read::GzDecoder::new(archive))
        .unpack(staging)
        .map_err(UpdateError::Archive)
}

fn swap(bundle: &Path, staging: &Path) -> Result<(), UpdateError> {
    let fresh = staging.join(PACKED).join(CONTENTS);
    if !fresh.join(APP).is_file() {
        return Err(UpdateError::Missing(APP.to_owned()));
    }
    let current = bundle.join(CONTENTS);
    let old = staging.join("old");
    let failed = |source| UpdateError::Replace {
        path: current.clone(),
        source,
    };
    fs::rename(&current, &old).map_err(failed)?;
    if let Err(error) = fs::rename(&fresh, &current) {
        let _ = fs::rename(&old, &current);
        return Err(failed(error));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
