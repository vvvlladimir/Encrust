use std::path::PathBuf;

use crate::Kind;

/// Why a profile could not be loaded.
#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    #[error("cannot read {path}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("cannot parse {path}")]
    Parse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },

    #[error("cannot parse {path}")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },

    #[error("{path} is not a file Encrust can import as a {}: {}", kind.label(), imported_from(*kind))]
    UnknownFormat { path: PathBuf, kind: Kind },

    #[error("{path} holds a {}, not a {}: import it as a {0}", holds.label(), wanted.label())]
    WrongKind {
        path: PathBuf,
        holds: Kind,
        wanted: Kind,
    },

    #[error("{path} states no {key}, so it holds no resin")]
    MissingSetting { path: PathBuf, key: &'static str },

    #[error("cannot write {path}")]
    Serialise {
        path: PathBuf,
        #[source]
        source: toml::ser::Error,
    },

    #[error("{field} must be a number greater than zero, got {value}")]
    NonPositive { field: &'static str, value: f32 },

    #[error("{field} must be a number, zero or more, got {value}")]
    Negative { field: &'static str, value: f32 },

    #[error("the plate inset leaves nothing of the plate to stand a model on")]
    InsetLeavesNoPlate,

    #[error("printer {index} on the network has no address")]
    NoAddress { index: usize },

    #[error("display.grey_min is {min}, above display.grey_max of {max}")]
    InvertedGreyRange { min: u8, max: u8 },

    #[error("{field} must be from {low} to {high}, got {value}")]
    OutOfRange {
        field: &'static str,
        value: f32,
        low: f32,
        high: f32,
    },

    #[error("in its table for printer {printer}")]
    Tuning {
        printer: String,
        #[source]
        source: Box<ProfileError>,
    },

    #[error("{path} states {key}, which no such profile has: a misspelled key would do nothing")]
    UnknownKey { path: PathBuf, key: String },

    #[error("the limit on {field} runs out of order: min, warn_min, warn_max, max")]
    DisorderedLimit { field: &'static str },

    #[error("the locked {field} must be greater than zero, got {value}")]
    NonPositiveLocked { field: &'static str, value: f32 },

    #[error("there is no {kind} called {id} in the catalogue")]
    Unknown { kind: &'static str, id: String },

    #[error("{path} holds edits over the shipped printer {id}, which this build does not ship")]
    EditsOverNothing { id: String, path: PathBuf },

    #[error("this platform has nowhere to keep your profiles; set {variable}")]
    NoUserDir { variable: &'static str },

    #[error("this platform gave no randomness to name a profile with")]
    NoRandomness {
        #[source]
        source: getrandom::Error,
    },

    #[error("{id} is not a usable profile name: use letters, digits and dashes")]
    BadId { id: String },

    #[error("{smaller} ({smaller_value}) must not exceed {larger} ({larger_value})")]
    OutOfOrder {
        smaller: &'static str,
        smaller_value: f32,
        larger: &'static str,
        larger_value: f32,
    },

    #[error("cannot carry edits over a saved profile: a value does not read back")]
    Rebase {
        #[source]
        source: serde_json::Error,
    },
}

/// What a profile of `kind` is imported from, as the refusal of any other file says it.
fn imported_from(kind: Kind) -> &'static str {
    match kind {
        Kind::Printer => {
            "a printer comes from a .toml Encrust exported, or is picked from the printers it ships"
        }
        Kind::Resin => {
            "a resin comes from a .toml Encrust exported, a .cfgx or .ini resin profile, or a \
             sliced file printed with it"
        }
        _ => "it comes from a .toml Encrust exported",
    }
}
