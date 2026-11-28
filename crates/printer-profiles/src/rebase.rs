//! A three-way merge of two edits of one profile, field by field; see `docs/decisions/0468`.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::ProfileError;

/// `mine` carried over onto `theirs`: every field `mine` left as `base` has takes `theirs`'s
/// value, every field it changed keeps its own. A list is one field.
pub fn rebase<T: Serialize + DeserializeOwned>(
    base: &T,
    mine: &T,
    theirs: &T,
) -> Result<T, ProfileError> {
    let value = |profile: &T| serde_json::to_value(profile);
    let (base, mine, theirs) = (|| Ok((value(base)?, value(mine)?, value(theirs)?)))()
        .map_err(|source| ProfileError::Rebase { source })?;
    serde_json::from_value(merged(base, mine, theirs))
        .map_err(|source| ProfileError::Rebase { source })
}

fn merged(base: Value, mine: Value, theirs: Value) -> Value {
    match (base, mine, theirs) {
        (Value::Object(mut base), Value::Object(mine), Value::Object(mut theirs)) => {
            let fields = mine.into_iter().map(|(key, mine)| {
                let base = base.remove(&key).unwrap_or(Value::Null);
                let theirs = theirs.remove(&key).unwrap_or(Value::Null);
                let value = merged(base, mine, theirs);
                (key, value)
            });
            Value::Object(fields.collect())
        }
        (base, mine, theirs) => {
            if mine == base {
                theirs
            } else {
                mine
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::{ContactShape, SupportProfile};

    fn medium() -> SupportProfile {
        SupportProfile::shipped("medium").expect("the medium preset ships")
    }

    #[test]
    fn a_field_left_alone_takes_the_saved_value() {
        let base = medium();
        let mine = base.clone();
        let mut theirs = base.clone();
        theirs.tip.shape = ContactShape::Sphere;
        theirs.tip.contact_diameter_mm = 2.0;
        let merged = rebase(&base, &mine, &theirs).expect("a profile reads back");
        assert_eq!(merged, theirs, "nothing edited, so the saved profile whole");
    }

    #[test]
    fn a_field_edited_keeps_its_own_value_beside_the_saved_ones() {
        let base = medium();
        let mut mine = base.clone();
        mine.density = 1.5;
        let mut theirs = base.clone();
        theirs.tip.contact_diameter_mm = 2.0;
        theirs.density = 0.8;
        let merged = rebase(&base, &mine, &theirs).expect("a profile reads back");
        assert_eq!(merged.density, 1.5, "the edited density 1.5 stays");
        assert_eq!(
            merged.tip.contact_diameter_mm, 2.0,
            "the saved 2.0 mm contact comes through"
        );
    }

    #[test]
    fn a_list_is_taken_whole_from_whichever_side_changed_it() {
        let base = medium();
        let mut mine = base.clone();
        mine.islands.area_mm2[0] = 9.0;
        let mut theirs = base.clone();
        theirs.islands.area_mm2[1] = 7.0;
        let merged = rebase(&base, &mine, &theirs).expect("a profile reads back");
        assert_eq!(merged.islands.area_mm2, mine.islands.area_mm2);
    }

    #[test]
    fn a_value_that_does_not_read_back_is_refused() {
        let unkeyed = BTreeMap::from([((1, 2), 3)]);
        let refused = rebase(&unkeyed, &unkeyed, &unkeyed);
        assert!(matches!(refused, Err(ProfileError::Rebase { .. })));
    }
}
