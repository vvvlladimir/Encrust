//! The keys of `project.json` read before the rest: the format it is in, the oldest format a
//! reader must know to open it, and the build that wrote it (ADR 0496).

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{Manifest, ProjectError, manifest_text};

/// The format this build writes and reads up to.
pub const VERSION: u32 = 9;

/// The oldest format whose reader opens what this build writes. Raised only when an older
/// reader would misread it; see `docs/formats/encrust-project.md`.
pub const MIN_READER: u32 = 9;

/// The oldest format still read: older ones hold no built geometry or diagnostics.
const OLDEST: u32 = 4;

/// The last format that carried its printer and resin whole rather than by id.
const WHOLE_PROFILES: u32 = 4;

/// The last format that named one printer and resin for every plate (ADR 0498).
const ONE_MACHINE: u32 = 8;

/// The Encrust release that writes, named in a file so a reader too old can say which.
const WRITTEN_BY: &str = env!("CARGO_PKG_VERSION");

/// A step bringing a manifest of an older format up, on its JSON.
type Upgrade = fn(&mut serde_json::Value);

/// Each step bringing an older manifest up, by the last format it applies to, oldest first.
/// What serde's defaults and aliases already read needs none.
const UPGRADES: [(u32, Upgrade); 2] = [
    (WHOLE_PROFILES, profiles_by_id),
    (ONE_MACHINE, machine_per_plate),
];

#[derive(Deserialize)]
struct Header {
    version: u32,
    /// Absent before format 8, whose readers took their own version alone.
    #[serde(default)]
    min_reader: Option<u32>,
    #[serde(default)]
    written_by: Option<String>,
}

/// The manifest as written: this build's header, whatever format it was read in.
#[derive(Serialize)]
pub(super) struct Stamped<'a> {
    version: u32,
    min_reader: u32,
    written_by: &'a str,
    #[serde(flatten)]
    manifest: &'a Manifest,
}

impl<'a> Stamped<'a> {
    pub(super) fn new(manifest: &'a Manifest) -> Self {
        Self {
            version: VERSION,
            min_reader: MIN_READER,
            written_by: WRITTEN_BY,
            manifest,
        }
    }
}

impl Header {
    fn check(&self) -> Result<(), ProjectError> {
        let min_reader = self.min_reader.unwrap_or(self.version);
        if min_reader > VERSION {
            return Err(ProjectError::TooNew {
                written_by: self.written_by.clone(),
            });
        }
        if self.version < OLDEST {
            return Err(ProjectError::TooOld {
                found: self.version,
            });
        }
        Ok(())
    }
}

/// `text` as a manifest of this build, upgraded from an older format; one of a newer
/// format its reader may open is read past what this build does not know.
pub(super) fn manifest(text: &str) -> Result<Manifest, ProjectError> {
    let header: Header = serde_json::from_str(text)?;
    header.check()?;
    let mut manifest: Manifest = if UPGRADES.iter().any(|(last, _)| header.version <= *last) {
        let mut value = serde_json::from_str(text)?;
        for (last, upgrade) in UPGRADES {
            if header.version <= last {
                upgrade(&mut value);
            }
        }
        serde_json::from_value(value)?
    } else {
        serde_json::from_str(text)?
    };
    manifest.version = header.version;
    manifest.written_by = header.written_by;
    // Before any edit: supports saved unmarked were made on their plate's resin as opened.
    manifest.mark_supports_made_on();
    Ok(manifest)
}

impl Manifest {
    /// The release that wrote the file this was read from, where its format is newer than this
    /// build's: what this build does not know of it is left out, so it is saved as a copy.
    pub fn newer_release(&self) -> Option<&str> {
        (self.version > VERSION).then(|| self.written_by.as_deref().unwrap_or_default())
    }
}

/// The release that wrote the project at `path`, where it is of a newer format than this
/// build's and so holds what writing over it would lose; `None` for any other file.
pub fn newer_at(path: &Path) -> Option<String> {
    let file = std::fs::File::open(path).ok()?;
    let mut zip = zip::ZipArchive::new(std::io::BufReader::new(file)).ok()?;
    let header: Header = serde_json::from_str(&manifest_text(&mut zip).ok()?).ok()?;
    (header.version > VERSION).then(|| header.written_by.unwrap_or_default())
}

/// The printer and resin a format 4 manifest carried whole, by their ids alone; one that had
/// none is not named.
fn profiles_by_id(manifest: &mut serde_json::Value) {
    for key in ["printer", "resin"] {
        if let Some(chosen) = manifest.get_mut(key) {
            *chosen = chosen.get("id").cloned().unwrap_or_default();
        }
    }
}

/// The one printer and resin an older manifest named, given to each of its plates, which it
/// named alone.
fn machine_per_plate(manifest: &mut serde_json::Value) {
    let mut machine = |key: &str| {
        manifest
            .as_object_mut()
            .and_then(|fields| fields.remove(key))
            .unwrap_or_default()
    };
    let (printer, resin) = (machine("printer"), machine("resin"));
    if let Some(plates) = manifest
        .get_mut("plates")
        .and_then(serde_json::Value::as_array_mut)
    {
        for plate in plates {
            let name = plate.take();
            *plate = serde_json::json!({ "name": name, "printer": printer, "resin": resin });
        }
    }
}

#[cfg(test)]
mod tests;
