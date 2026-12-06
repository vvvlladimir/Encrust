//! After smoothing, each part keeps as many pieces as it had, its largest; the rest are taken
//! over, face by face, by the neighbour across the longest edge.

use std::collections::BTreeMap;

use crate::surface::Surface;

/// The connected pieces of each label, faces in the order reached.
fn pieces(surface: &Surface, label: &[u32]) -> BTreeMap<u32, Vec<Vec<usize>>> {
    let mut seen = vec![false; label.len()];
    let mut all: BTreeMap<u32, Vec<Vec<usize>>> = BTreeMap::new();
    for start in 0..label.len() {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let mut piece = vec![start];
        let mut i = 0;
        while i < piece.len() {
            for link in surface.links_of(piece[i]) {
                let other = link.face as usize;
                if !seen[other] && label[other] == label[start] {
                    seen[other] = true;
                    piece.push(other);
                }
            }
            i += 1;
        }
        all.entry(label[start]).or_default().push(piece);
    }
    all
}

pub(crate) fn mend(surface: &Surface, before: &[u32], mut after: Vec<u32>) -> Vec<u32> {
    let had: BTreeMap<u32, usize> = (pieces(surface, before).into_iter())
        .map(|(label, all)| (label, all.len()))
        .collect();
    let area = |piece: &Vec<usize>| piece.iter().map(|&face| surface.area[face]).sum::<f64>();
    let mut loose = Vec::new();
    for (label, mut all) in pieces(surface, &after) {
        all.sort_by(|a, b| area(b).total_cmp(&area(a)));
        for piece in all.into_iter().skip(had.get(&label).copied().unwrap_or(1)) {
            loose.extend(piece);
        }
    }
    let mut free = vec![false; after.len()];
    for &face in &loose {
        free[face] = true;
    }
    let original = after.clone();
    let mut waiting = loose;
    // Each round settles a face or stops, so it ends within the loose faces' count.
    while !waiting.is_empty() {
        let picks: Vec<(usize, u32)> = (waiting.iter())
            .filter_map(|&face| {
                taker(surface, face, &free, &after, original[face]).map(|label| (face, label))
            })
            .collect();
        for &(face, label) in &picks {
            (after[face], free[face]) = (label, false);
        }
        waiting = beside_free(surface, &picks, &free);
    }
    after
}

/// The free faces beside those just `settled`: only they may find a taker they had not.
fn beside_free(surface: &Surface, settled: &[(usize, u32)], free: &[bool]) -> Vec<usize> {
    let mut beside: Vec<usize> = (settled.iter())
        .flat_map(|(face, _)| surface.links_of(*face).iter())
        .map(|link| link.face as usize)
        .filter(|face| free[*face])
        .collect();
    beside.sort_unstable();
    beside.dedup();
    beside
}

/// The label across the longest edge of `face` to a settled face of another label than `own`.
fn taker(surface: &Surface, face: usize, free: &[bool], after: &[u32], own: u32) -> Option<u32> {
    (surface.links_of(face).iter())
        .map(|link| (surface.edges[link.edge as usize].length, link.face as usize))
        .filter(|&(_, other)| !free[other] && after[other] != own)
        .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
        .map(|(_, other)| after[other])
}
