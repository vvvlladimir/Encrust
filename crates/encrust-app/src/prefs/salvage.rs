//! Reading a preferences file another version wrote: what this one cannot read goes back to
//! its default, and every other setting stays.

use serde::Deserialize;
use serde_json::{Map, Value};

use super::Preferences;
use crate::network::Network;
use crate::slicing::Slicing;
use crate::state::Tools;
use crate::updates::UpdatePrefs;

/// Every setting of `text` that this version reads; the defaults where it is no object at all.
pub fn salvaged(text: &str) -> Preferences {
    let Ok(stored) = serde_json::from_str::<Map<String, Value>>(text) else {
        return Preferences::default();
    };
    let defaults = Preferences::of(
        &Slicing::default(),
        &Network::default(),
        &UpdatePrefs::default(),
        &Tools::default(),
    );
    let Ok(Value::Object(mut base)) = serde_json::to_value(defaults) else {
        return Preferences::default();
    };
    // A group the file does not hold stays unset, as in a file that reads whole.
    base.retain(|key, _| stored.contains_key(key));
    let reads = |value: &Value| Preferences::deserialize(value).is_ok();
    let merged = merged(Value::Object(base), Value::Object(stored), &reads);
    Preferences::deserialize(merged).unwrap_or_default()
}

/// `stored` with what `reads` refuses taken from `base`, which it accepts.
fn merged(base: Value, stored: Value, reads: &dyn Fn(&Value) -> bool) -> Value {
    if reads(&stored) {
        return stored;
    }
    match (base, stored) {
        (Value::Object(base), Value::Object(stored)) => merged_object(base, stored, reads),
        (Value::Array(base), Value::Array(mut stored)) => {
            stored.retain(|item| reads(&Value::Array(vec![item.clone()])));
            let stored = Value::Array(stored);
            if reads(&stored) {
                stored
            } else {
                Value::Array(base)
            }
        }
        (base, _) => base,
    }
}

fn merged_object(
    mut base: Map<String, Value>,
    stored: Map<String, Value>,
    reads: &dyn Fn(&Value) -> bool,
) -> Value {
    for (key, value) in stored {
        let reads_here = |value: &Value| {
            let mut whole = base.clone();
            whole.insert(key.clone(), value.clone());
            reads(&Value::Object(whole))
        };
        let kept = match base.get(&key) {
            Some(default) => merged(default.clone(), value, &reads_here),
            None if reads_here(&value) => value,
            None => continue,
        };
        base.insert(key, kept);
    }
    Value::Object(base)
}
