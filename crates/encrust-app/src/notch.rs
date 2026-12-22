//! Which side of a phone on its side its notch is on.

/// What the side without the notch still keeps clear for the screen's round corners, points.
const ROUND_CORNER: f32 = 16.0;

/// How much of each side, left and right, the cards keep clear. iOS reports the notch on both
/// sides alike; `turned`, its `window.orientation`, tells which has it: 90 the left, -90 the
/// right.
pub fn one_side([left, right]: [f32; 2], turned: Option<i16>) -> [f32; 2] {
    let alike = left > ROUND_CORNER && left == right;
    match turned {
        Some(90) if alike => [left, ROUND_CORNER],
        Some(-90) if alike => [ROUND_CORNER, right],
        _ => [left, right],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// BUG: a phone on its side kept its cards off the side with nothing on it as well.
    #[test]
    fn only_the_side_with_the_notch_gives_it_room() {
        let both = [62.0, 62.0];
        assert_eq!(one_side(both, Some(90)), [62.0, ROUND_CORNER]);
        assert_eq!(one_side(both, Some(-90)), [ROUND_CORNER, 62.0]);
    }

    #[test]
    fn sides_told_apart_or_not_known_are_kept_as_they_are() {
        assert_eq!(one_side([48.0, 0.0], Some(90)), [48.0, 0.0]);
        assert_eq!(one_side([62.0, 62.0], None), [62.0, 62.0]);
        assert_eq!(one_side([0.0, 0.0], Some(90)), [0.0, 0.0]);
    }
}
