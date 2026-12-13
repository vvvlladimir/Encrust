use std::hash::Hash;
use std::sync::Mutex;

use core_geometry::{FastMap, Scalar, Vec3};
use printer_profiles::SupportProfile;

use crate::clear::Beam;
use crate::pad::PAD_SECTORS;
use crate::placed::Placed;

/// How many locks the answers are split over, so the threads of one growth seldom wait on
/// each other; a power of two.
const SHARDS: usize = 16;

/// The most answers one shard keeps before it forgets them all: 16 shards of this hold
/// half a million beams, about 20 MB, more than a dense model's forest asks about.
const MAX_ANSWERS_PER_SHARD: usize = 1 << 15;

/// The same for whether a pad stands clear: a column tries up to 25, so 16 shards of this
/// hold a dense plate's, about 5 MB.
const MAX_PADS_PER_SHARD: usize = 1 << 13;

/// The same for a pad's reach round it, asked only of a pad that fits nowhere whole: about 3 MB.
const MAX_ROOMS_PER_SHARD: usize = 1 << 11;

/// Whether a beam clears the model and how much room a pad has beside it, as last answered,
/// kept between growths of one model: grown again after one edit, a forest re-asks only new ones.
#[derive(Debug, Default)]
pub struct Clearances {
    shards: [Mutex<Shard>; SHARDS],
}

#[derive(Debug, Default)]
struct Shard {
    against: Option<Against>,
    answers: FastMap<[u32; 8], bool>,
    pads_clear: FastMap<[u32; 6], bool>,
    pad_rooms: FastMap<[u32; 6], [Scalar; PAD_SECTORS]>,
}

/// What the answers hold for: the surface, by address and size, and the placement on the plate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Against {
    pub surface: usize,
    pub faces: usize,
    pub matrix: [u32; 16],
}

impl Clearances {
    /// Whether `beam` clears `placed`, from what is kept, or by `sweep` once and kept from then on;
    /// answers kept against another surface or placement are forgotten first.
    pub(crate) fn answer(
        &self,
        placed: &Placed,
        beam: &Beam,
        sweep: impl FnOnce() -> bool,
    ) -> bool {
        let key = key_of(beam);
        let kept = Kept {
            placed,
            shard: shard_of(&key),
            most: MAX_ANSWERS_PER_SHARD,
        };
        self.kept(&kept, key, |shard| &mut shard.answers, sweep)
    }

    /// Whether a pad of `profile` at `base` keeps its clearance all round, kept as [`Self::answer`].
    pub(crate) fn pad_clear(
        &self,
        placed: &Placed,
        (base, profile): (Vec3, &SupportProfile),
        look: impl FnOnce() -> bool,
    ) -> bool {
        let key = pad_key(base, profile);
        let kept = Kept {
            placed,
            shard: shard_of(&key),
            most: MAX_PADS_PER_SHARD,
        };
        self.kept(&kept, key, |shard| &mut shard.pads_clear, look)
    }

    /// How far a pad of `profile` at `base` reaches in each sector, kept as [`Self::answer`].
    pub(crate) fn pad_room(
        &self,
        placed: &Placed,
        (base, profile): (Vec3, &SupportProfile),
        look: impl FnOnce() -> [Scalar; PAD_SECTORS],
    ) -> [Scalar; PAD_SECTORS] {
        let key = pad_key(base, profile);
        let kept = Kept {
            placed,
            shard: shard_of(&key),
            most: MAX_ROOMS_PER_SHARD,
        };
        self.kept(&kept, key, |shard| &mut shard.pad_rooms, look)
    }

    /// The answer kept under `key` in the map `map` picks, or `work`'s, kept from then on.
    fn kept<K: Hash + Eq, V: Copy>(
        &self,
        kept: &Kept<'_, '_>,
        key: K,
        map: impl Fn(&mut Shard) -> &mut FastMap<K, V>,
        work: impl FnOnce() -> V,
    ) -> V {
        let against = kept.placed.against();
        let shard = &self.shards[kept.shard];
        {
            let mut held = shard
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if held.against != Some(against) {
                *held = Shard {
                    against: Some(against),
                    ..Shard::default()
                };
            }
            if let Some(answer) = map(&mut held).get(&key) {
                return *answer;
            }
        }
        let answer = work();
        let mut held = shard
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if held.against == Some(against) {
            let answers = map(&mut held);
            if answers.len() >= kept.most {
                answers.clear();
            }
            answers.insert(key, answer);
        }
        answer
    }
}

/// Where one answer is kept: for which placement, in which shard, and how many that shard's map holds.
struct Kept<'p, 'a> {
    placed: &'p Placed<'a>,
    shard: usize,
    most: usize,
}

fn key_of(beam: &Beam) -> [u32; 8] {
    [
        beam.from.x.to_bits(),
        beam.from.y.to_bits(),
        beam.from.z.to_bits(),
        beam.to.x.to_bits(),
        beam.to.y.to_bits(),
        beam.to.z.to_bits(),
        beam.from_radius_mm.to_bits(),
        beam.to_radius_mm.to_bits(),
    ]
}

/// What a pad's answer depends on besides the model: where it stands, how wide and tall it is,
/// and the clearance it keeps.
fn pad_key(base: Vec3, profile: &SupportProfile) -> [u32; 6] {
    [
        base.x.to_bits(),
        base.y.to_bits(),
        base.z.to_bits(),
        profile.base_radius_mm().to_bits(),
        profile.bottom.platform_thickness_mm.to_bits(),
        profile.clearance_mm.to_bits(),
    ]
}

/// Which shard `key` is kept in: its words mixed so neighbouring beams spread out.
fn shard_of(key: &[u32]) -> usize {
    let mixed = key.iter().fold(0_u32, |hash, word| {
        (hash.rotate_left(5) ^ word).wrapping_mul(0x9E37_79B9)
    });
    (mixed >> 28) as usize % SHARDS
}

#[cfg(test)]
mod tests;
