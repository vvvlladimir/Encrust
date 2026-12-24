use serde::{Deserialize, Serialize};

/// How the printer waits around a layer: one light-off delay before the exposure, or
/// rests at the three points of a peel. See docs/formats/goo.md.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WaitMode {
    #[default]
    LightOff,
    Rest,
}

/// The rests of `WaitMode::Rest`, seconds each; the bottom block takes its own where the
/// resin states them, and every other layer's where not (ADR 0479).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Waits {
    pub mode: WaitMode,
    pub before_lift_s: f32,
    pub after_lift_s: f32,
    pub after_retract_s: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bottom: Option<Rests>,
}

/// The three rests of one block of layers, seconds each.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rests {
    pub before_lift_s: f32,
    pub after_lift_s: f32,
    pub after_retract_s: f32,
}

impl Rests {
    /// Before lift, after lift and after retract.
    pub fn from_s([before_lift_s, after_lift_s, after_retract_s]: [f32; 3]) -> Self {
        Self {
            before_lift_s,
            after_lift_s,
            after_retract_s,
        }
    }

    /// Before lift, after lift and after retract.
    pub fn as_s(&self) -> [f32; 3] {
        [self.before_lift_s, self.after_lift_s, self.after_retract_s]
    }
}

impl Waits {
    /// Whether the printer rests rather than holding the light off.
    pub fn resting(&self) -> bool {
        self.mode == WaitMode::Rest
    }

    /// The rests every layer past the bottom block takes: before lift, after lift, after
    /// retract, zero each unless the resin waits by resting.
    pub fn rests_s(&self) -> [f32; 3] {
        self.rests_of_block_s(false)
    }

    /// The rests of the bottom block, or of every other layer.
    pub fn rests_of_block_s(&self, bottom: bool) -> [f32; 3] {
        match self.mode {
            WaitMode::LightOff => [0.0; 3],
            WaitMode::Rest => match self.bottom {
                Some(rests) if bottom => rests.as_s(),
                _ => self.normal().as_s(),
            },
        }
    }

    /// Whether the bottom block rests otherwise than every other layer.
    pub fn bottom_differs(&self) -> bool {
        Rests::from_s(self.rests_of_block_s(true)) != Rests::from_s(self.rests_s())
    }

    /// These waits with `bottom` as the bottom block's rests, kept only where they differ.
    #[must_use]
    pub fn with_bottom(self, bottom: Rests) -> Self {
        Self {
            bottom: (bottom != self.normal()).then_some(bottom),
            ..self
        }
    }

    /// Each rest a profile states, named by its TOML key.
    pub(crate) fn fields(&self) -> impl Iterator<Item = (&'static str, f32)> {
        let [before, after_lift, after_retract] = self.normal().as_s();
        let normal = [
            ("waits.before_lift_s", before),
            ("waits.after_lift_s", after_lift),
            ("waits.after_retract_s", after_retract),
        ];
        let bottom = self.bottom.map(|rests| {
            let [before, after_lift, after_retract] = rests.as_s();
            [
                ("waits.bottom.before_lift_s", before),
                ("waits.bottom.after_lift_s", after_lift),
                ("waits.bottom.after_retract_s", after_retract),
            ]
        });
        normal.into_iter().chain(bottom.into_iter().flatten())
    }

    fn normal(&self) -> Rests {
        Rests::from_s([self.before_lift_s, self.after_lift_s, self.after_retract_s])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resting(bottom: Option<Rests>) -> Waits {
        Waits {
            mode: WaitMode::Rest,
            before_lift_s: 4.0,
            after_lift_s: 5.0,
            after_retract_s: 6.0,
            bottom,
        }
    }

    #[test]
    fn the_bottom_block_rests_as_the_rest_without_its_own() {
        let waits = resting(None);
        assert_eq!(waits.rests_of_block_s(true), [4.0, 5.0, 6.0]);
        assert!(!waits.bottom_differs());
    }

    #[test]
    fn the_bottom_block_takes_its_own_rests() {
        let waits = resting(Some(Rests::from_s([1.0, 2.0, 3.0])));
        assert_eq!(waits.rests_of_block_s(true), [1.0, 2.0, 3.0]);
        assert_eq!(waits.rests_s(), [4.0, 5.0, 6.0]);
        assert!(waits.bottom_differs());
    }

    #[test]
    fn a_light_off_resin_rests_nowhere() {
        let waits = Waits {
            mode: WaitMode::LightOff,
            ..resting(Some(Rests::from_s([1.0, 2.0, 3.0])))
        };
        assert_eq!(waits.rests_of_block_s(true), [0.0; 3]);
        assert_eq!(waits.rests_s(), [0.0; 3]);
    }

    #[test]
    fn bottom_rests_equal_to_the_others_are_not_kept() {
        let same = resting(None).with_bottom(Rests::from_s([4.0, 5.0, 6.0]));
        assert_eq!(same.bottom, None);
        let other = resting(None).with_bottom(Rests::from_s([1.0, 5.0, 6.0]));
        assert_eq!(other.bottom, Some(Rests::from_s([1.0, 5.0, 6.0])));
    }

    #[test]
    fn bottom_rests_read_from_their_own_table() {
        let waits: Waits = toml::from_str(
            "mode = \"rest\"\nbefore_lift_s = 4.0\n[bottom]\nbefore_lift_s = 1.0\n\
             after_lift_s = 2.0\nafter_retract_s = 3.0",
        )
        .expect("valid waits");
        assert_eq!(waits.rests_of_block_s(true), [1.0, 2.0, 3.0]);
        assert_eq!(waits.rests_s(), [4.0, 0.0, 0.0]);
    }

    #[test]
    fn a_bottom_table_stating_one_rest_leaves_the_others_zero() {
        let waits: Waits = toml::from_str("mode = \"rest\"\n[bottom]\nbefore_lift_s = 2.0")
            .expect("a partial bottom table loads as a partial [waits] does");
        assert_eq!(waits.rests_of_block_s(true), [2.0, 0.0, 0.0]);
    }
}
