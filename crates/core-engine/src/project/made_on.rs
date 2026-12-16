//! The resin a model's supports were made on, so a model moved to a plate printing another, or
//! a plate put on another resin, is named by the check (ADR 0500).

use core_supports::{SupportPoint, SupportTree};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::{Manifest, ObjectState};

/// The catalogue id of the resin a model's supports were made on, and the supports it was
/// taken for, as [`supports_key`] gives it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupportsMadeOn {
    pub resin: String,
    pub supports: u64,
}

/// What tells one set of supports from another across runs; `None` for a model without any.
pub fn supports_key(points: &[SupportPoint], frozen: &[SupportTree]) -> Option<u64> {
    if points.is_empty() && frozen.is_empty() {
        return None;
    }
    let mut hash = Sha256::new();
    // Serialising cannot fail for plain numbers; an empty write only weakens the key.
    hash.update(serde_json::to_vec(&(points, frozen)).unwrap_or_default());
    let digest = hash.finalize();
    let mut head = [0u8; 8];
    head.copy_from_slice(&digest[..8]);
    Some(u64::from_le_bytes(head))
}

/// The resin supports were made on, where the plate they stand on prints another.
pub fn other_resin<'a>(made_on: Option<&'a str>, plate_resin: Option<&str>) -> Option<&'a str> {
    made_on.filter(|made| plate_resin.is_some_and(|plate| plate != *made))
}

impl SupportsMadeOn {
    /// `was` while the supports keyed `key` are the ones it was taken for, else the plate's
    /// resin for supports made since; `None` for a model without supports.
    pub fn refreshed(
        was: Option<Self>,
        key: Option<u64>,
        plate_resin: Option<&str>,
    ) -> Option<Self> {
        let key = key?;
        match was {
            Some(was) if was.supports == key => Some(was),
            _ => plate_resin.map(|resin| Self {
                resin: resin.to_owned(),
                supports: key,
            }),
        }
    }

    /// The resin it names, where the supports keyed `key` are still the ones it was taken for.
    pub fn resin_of(made_on: Option<&Self>, key: Option<u64>) -> Option<&str> {
        made_on
            .filter(|made| key == Some(made.supports))
            .map(|made| made.resin.as_str())
    }
}

impl Manifest {
    /// Each object's supports marked with the resin of the plate they were made on, as it
    /// is written; supports kept since they were marked keep their mark.
    pub fn mark_supports_made_on(&mut self) {
        let resins: Vec<Option<String>> = (self.objects.iter())
            .map(|object| self.machine_of(object.plate).1.map(str::to_owned))
            .collect();
        for (object, resin) in self.objects.iter_mut().zip(resins) {
            let supports = &mut object.supports;
            let key = supports_key(&supports.points, &supports.frozen);
            supports.made_on =
                SupportsMadeOn::refreshed(supports.made_on.take(), key, resin.as_deref());
        }
    }

    /// The resin `object`'s supports were made on, where its plate prints another.
    pub fn supports_on_other_resin<'a>(&self, object: &'a ObjectState) -> Option<&'a str> {
        let supports = &object.supports;
        let key = supports_key(&supports.points, &supports.frozen);
        let made_on = SupportsMadeOn::resin_of(supports.made_on.as_ref(), key);
        other_resin(made_on, self.machine_of(object.plate).1)
    }
}

#[cfg(test)]
mod tests {
    use core_geometry::Vec3;
    use core_supports::SupportPoint;

    use super::{SupportsMadeOn, other_resin, supports_key};

    fn point(x: f32) -> SupportPoint {
        SupportPoint::new(Vec3::new(x, 0.0, 0.0))
    }

    #[test]
    fn supports_kept_keep_their_resin_and_new_ones_take_the_plates() {
        let key = supports_key(&[point(1.0)], &[]);
        let made = SupportsMadeOn::refreshed(None, key, Some("grey"));
        let kept = SupportsMadeOn::refreshed(made.clone(), key, Some("clear"));
        assert_eq!(kept, made, "moved, they were still made on grey");
        let regrown = supports_key(&[point(2.0)], &[]);
        let remade = SupportsMadeOn::refreshed(kept, regrown, Some("clear"));
        assert_eq!(remade.map(|made| made.resin).as_deref(), Some("clear"));
    }

    #[test]
    fn a_model_without_supports_is_made_on_nothing() {
        assert_eq!(supports_key(&[], &[]), None);
        assert_eq!(SupportsMadeOn::refreshed(None, None, Some("grey")), None);
    }

    #[test]
    fn only_another_resin_than_the_plates_is_named() {
        assert_eq!(other_resin(Some("grey"), Some("clear")), Some("grey"));
        assert_eq!(other_resin(Some("grey"), Some("grey")), None);
        assert_eq!(
            other_resin(Some("grey"), None),
            None,
            "no resin, nothing to compare"
        );
        assert_eq!(
            other_resin(None, Some("clear")),
            None,
            "made before marks were kept"
        );
    }

    #[test]
    fn a_mark_taken_for_other_supports_names_no_resin() {
        let key = supports_key(&[point(1.0)], &[]);
        let made = SupportsMadeOn::refreshed(None, key, Some("grey"));
        let other = supports_key(&[point(2.0)], &[]);
        assert_eq!(SupportsMadeOn::resin_of(made.as_ref(), key), Some("grey"));
        assert_eq!(SupportsMadeOn::resin_of(made.as_ref(), other), None);
    }
}
