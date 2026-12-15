//! The manifests of earlier builds, read as this build's.

use serde::Deserialize;
use serde_json::Value;

use super::{Manifest, ProjectError, VERSION};

/// The last version that named one printer and resin for every plate (ADR 0496).
pub(super) const ONE_MACHINE: u32 = 7;
/// The last version that kept the print settings, which this build ignores (ADR 0380).
pub(super) const PRINT_SETTINGS_KEPT: u32 = 6;
/// The last version whose lattice took one size for its cells and walls, which this build
/// reads as the cell's.
pub(super) const ONE_LATTICE_SIZE: u32 = 5;
/// The last version that carried its printer and resin whole rather than by id.
pub(super) const WHOLE_PROFILES: u32 = 4;

/// `text`, a `project.json`, as this build's manifest. A file of another format version is
/// refused whole: reading as far as the manifest parses would drop what it does not have.
pub(super) fn manifest_of(text: &str) -> Result<Manifest, ProjectError> {
    let version: Version = serde_json::from_str(text)?;
    match version.version {
        VERSION => Ok(serde_json::from_str(text)?),
        ONE_LATTICE_SIZE | PRINT_SETTINGS_KEPT | ONE_MACHINE => {
            current(serde_json::from_str(text)?)
        }
        WHOLE_PROFILES => current(by_ids(serde_json::from_str(text)?)),
        found => Err(ProjectError::WrongVersion { found }),
    }
}

/// A manifest of version 5 to 7 as this build's: every plate prints on the one printer and
/// resin the project named.
fn current(mut manifest: Value) -> Result<Manifest, ProjectError> {
    let machine = |key: &str| manifest.get(key).cloned().unwrap_or(Value::Null);
    let (printer, resin) = (machine("printer"), machine("resin"));
    if let Some(plates) = manifest.get_mut("plates").and_then(Value::as_array_mut) {
        for plate in plates.iter_mut() {
            let name = plate.take();
            *plate = serde_json::json!({ "name": name, "printer": printer, "resin": resin });
        }
    }
    manifest["version"] = VERSION.into();
    Ok(serde_json::from_value(manifest)?)
}

/// A version 4 manifest's printer and resin, carried whole, kept by their ids alone; one
/// that had none is not named.
fn by_ids(mut manifest: Value) -> Value {
    for key in ["printer", "resin"] {
        if let Some(chosen) = manifest.get_mut(key) {
            *chosen = chosen.get("id").cloned().unwrap_or_default();
        }
    }
    manifest
}

/// The version alone, read before the rest so that a manifest of another format is
/// refused by its number rather than by a field it happens to have renamed.
#[derive(Deserialize)]
struct Version {
    version: u32,
}
