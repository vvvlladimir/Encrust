//! The numbers a support profile takes, millimetres and degrees unless the name says otherwise.

use std::ops::RangeInclusive;

/// Times the supports placement reckons enough: a tenth is a support where the part cannot do
/// without one, four is a bed of them.
pub const DENSITY: RangeInclusive<f32> = 0.1..=4.0;
/// How far a surface leans before it is held, degrees from vertical: a right angle is a ceiling,
/// and no surface of a print leans further.
pub const OVERHANG_DEG: RangeInclusive<f32> = 1.0..=90.0;
/// Sides of a pillar: past a hundred odd they are finer than any panel's pixel.
pub const FACETS: RangeInclusive<u32> = 3..=128;
/// Between two contacts: under half a millimetre they are one on any panel Encrust writes for.
pub const CONTACT_SPACING: RangeInclusive<f32> = 0.5..=20.0;
/// Between two supports that only steady a part.
pub const STEADY_SPACING: RangeInclusive<f32> = 0.5..=40.0;
/// Share of the contact spacing an island is held at.
pub const ISLAND_SHARE: RangeInclusive<f32> = 0.05..=10.0;
/// Square millimetres of the least island a wider share starts at.
pub const ISLAND_MM2: RangeInclusive<f32> = 0.0..=100.0;
/// Cubic millimetres of the model above one contact, where a heavier shape starts: a bust.
pub const SHARE_MM3: RangeInclusive<f32> = 0.0..=100_000.0;
/// Cubic millimetres a step puts out in its layer, where a heavier shape starts.
pub const STEP_MM3: RangeInclusive<f32> = 0.0..=1_000.0;
/// How far above a step its neighbourhood is held: past a model's own tip, nothing.
pub const STEP_HEIGHT: RangeInclusive<f32> = 0.0..=20.0;
pub const LIFT: RangeInclusive<f32> = 0.0..=30.0;
pub const CLEARANCE: RangeInclusive<f32> = 0.0..=3.0;
pub const CONTACT_DIAMETER: RangeInclusive<f32> = 0.05..=2.0;
/// How far an end sinks into the surface it meets.
pub const BITE: RangeInclusive<f32> = 0.0..=1.0;
pub const TOP_LENGTH: RangeInclusive<f32> = 0.2..=10.0;
pub const PILLAR_DIAMETER: RangeInclusive<f32> = 0.3..=6.0;
pub const TRUNK_DIAMETER: RangeInclusive<f32> = 0.3..=10.0;
pub const FOOT_DIAMETER: RangeInclusive<f32> = 1.0..=30.0;
pub const FOOT_THICKNESS: RangeInclusive<f32> = 0.2..=5.0;
pub const FLARE_DIAMETER: RangeInclusive<f32> = 0.1..=15.0;
pub const SMALL_PILLAR_DIAMETER: RangeInclusive<f32> = 0.1..=3.0;
pub const SMALL_PILLAR_LENGTH: RangeInclusive<f32> = 0.5..=50.0;
/// How far a branch leans, from vertical; see `docs/decisions/0040`.
pub const BRANCH_DEG: RangeInclusive<f32> = 5.0..=80.0;
/// The power trunks widen by where they merge.
pub const TRUNK_EXPONENT: RangeInclusive<f32> = 1.0..=10.0;
pub const MERGE_DISTANCE: RangeInclusive<f32> = 1.0..=40.0;
pub const STRUT_LENGTH: RangeInclusive<f32> = 1.0..=40.0;
/// Tips one trunk carries: past the most a profile merges without a limit in all but name.
pub const TIPS_PER_TRUNK: RangeInclusive<u32> = 1..=64;
pub const RAFT_MARGIN: RangeInclusive<f32> = 0.0..=20.0;
pub const RAFT_THICKNESS: RangeInclusive<f32> = 0.2..=6.0;
pub const RAFT_SLOPE_DEG: RangeInclusive<f32> = 0.0..=75.0;
pub const BRACE_DIAMETER: RangeInclusive<f32> = 0.1..=3.0;
pub const BRACE_SPACING: RangeInclusive<f32> = 1.0..=40.0;
pub const BRACE_START: RangeInclusive<f32> = 0.0..=40.0;
pub const BRACE_RISE: RangeInclusive<f32> = 1.0..=40.0;
pub const BRACE_LEVELS: RangeInclusive<u32> = 0..=6;
/// How tall a trunk stands free before it is propped.
pub const BUTTRESS_ABOVE: RangeInclusive<f32> = 1.0..=200.0;
