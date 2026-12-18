use core_geometry::{FastMap, FastSet, Mesh};
use rayon::prelude::*;

/// Times the faces round an unclean rim are taken in before the patch is given up.
const GROWTHS: usize = 4;

/// Every directed edge of a set of faces summed as one hash, an edge and its reverse
/// cancelling: zero for a closed surface, and equal for two patches with one rim.
pub(super) fn rim_hash<'a>(faces: impl ParallelIterator<Item = &'a [u32; 3]>) -> u64 {
    faces
        .map(|[a, b, c]| {
            hashed(*a, *b)
                .wrapping_add(hashed(*b, *c))
                .wrapping_add(hashed(*c, *a))
        })
        .reduce(|| 0, u64::wrapping_add)
}

/// The edge from `from` to `to` by the `SplitMix64` finaliser, its reverse the negative.
fn hashed(from: u32, to: u32) -> u64 {
    if from == to {
        return 0;
    }
    let mut x = (u64::from(from.min(to)) << 32 | u64::from(from.max(to)))
        .wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    if from < to { x } else { x.wrapping_neg() }
}

/// `near`, faces of `mesh` in order, grown until its rim is plain loops, and those loops as
/// the faces walk them; `None` where a few growths leave it tangled.
pub(super) fn clean_rim(mesh: &Mesh, mut near: Vec<u32>) -> Option<(Vec<u32>, Vec<Vec<u32>>)> {
    for _ in 0..=GROWTHS {
        let tangled = match rim(mesh, &near) {
            Ok(loops) => return Some((near, loops)),
            Err(tangled) => tangled,
        };
        near = mesh
            .faces
            .par_iter()
            .enumerate()
            .filter(|(at, face)| {
                near.binary_search(&(*at as u32)).is_ok()
                    || face.iter().any(|corner| tangled.contains(corner))
            })
            .map(|(at, _)| at as u32)
            .collect();
    }
    None
}

/// The loops round the faces `near`, or the vertices where the rim meets itself or an edge
/// more than two faces use.
fn rim(mesh: &Mesh, near: &[u32]) -> Result<Vec<Vec<u32>>, FastSet<u32>> {
    let mut edges: Vec<(u32, u32, bool)> = near
        .par_iter()
        .flat_map_iter(|face| {
            let [a, b, c] = mesh.faces[*face as usize];
            [(a, b), (b, c), (c, a)]
        })
        .filter(|(from, to)| from != to)
        .map(|(from, to)| (from.min(to), from.max(to), from < to))
        .collect();
    edges.par_sort_unstable();

    let mut branching: FastSet<u32> = FastSet::default();
    let mut tangled: FastSet<u32> = FastSet::default();
    let mut starts = Vec::new();
    let mut next: FastMap<u32, u32> = FastMap::default();
    for run in edges.chunk_by(|one, other| (one.0, one.1) == (other.0, other.1)) {
        let (low, high, _) = run[0];
        match run {
            [(.., forward)] => {
                let (from, to) = if *forward { (low, high) } else { (high, low) };
                starts.push(from);
                if next.insert(from, to).is_some() {
                    tangled.insert(from);
                }
            }
            [(.., one), (.., other)] if one != other => {}
            _ => branching.extend([low, high]),
        }
    }
    tangled.extend(branching.into_iter().filter(|at| next.contains_key(at)));
    if tangled.is_empty() {
        Ok(traced(&starts, next))
    } else {
        Err(tangled)
    }
}

/// The loops `next` walks, begun at each of `starts` not walked yet.
fn traced(starts: &[u32], mut next: FastMap<u32, u32>) -> Vec<Vec<u32>> {
    let mut loops = Vec::new();
    for start in starts {
        let mut walked = Vec::new();
        let mut at = *start;
        while let Some(to) = next.remove(&at) {
            walked.push(at);
            at = to;
        }
        if !walked.is_empty() {
            loops.push(walked);
        }
    }
    loops
}
