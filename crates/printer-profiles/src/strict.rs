//! Refusing a key a profile's file states and no such profile has: read leniently, a misspelled
//! setting would do nothing and say nothing.

use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;
use toml::{Table, Value};

use crate::ProfileError;

/// Reads `source` as a `T` that writes out every field it has, refusing a key it does not know
/// unless it is one of `retired`, dotted, which a file of an older release may still state.
pub(crate) fn read<T: Serialize + DeserializeOwned>(
    source: &str,
    path: &Path,
    retired: &[&str],
) -> Result<T, ProfileError> {
    let parsed = |source| ProfileError::Parse {
        path: path.to_owned(),
        source,
    };
    let given: Table = toml::from_str(source).map_err(parsed)?;
    let profile: T = toml::from_str(source).map_err(parsed)?;
    let known = Table::try_from(&profile).map_err(|source| ProfileError::Serialise {
        path: path.to_owned(),
        source,
    })?;
    match unknown(&given, &known, "", retired) {
        Some(key) => Err(ProfileError::UnknownKey {
            path: path.to_owned(),
            key,
        }),
        None => Ok(profile),
    }
}

fn unknown(given: &Table, known: &Table, prefix: &str, retired: &[&str]) -> Option<String> {
    given.iter().find_map(|(key, value)| {
        let dotted = format!("{prefix}{key}");
        match (value, known.get(key)) {
            _ if retired.contains(&dotted.as_str()) => None,
            (_, None) => Some(dotted),
            (Value::Table(given), Some(Value::Table(known))) => {
                unknown(given, known, &format!("{dotted}."), retired)
            }
            _ => None,
        }
    })
}
