//! The order parts come off in: a part with one neighbour left first, the smallest first, then
//! what that leaves with one; parts on a ring, with none such, smallest first.

use core_geometry::Scalar;

/// Every part bordering another, in the order to take them off; `neighbours` lists each
/// part's, `areas_mm2` each one's surface. One pass per part: the parts are few.
pub(crate) fn cutting_order(neighbours: &[Vec<u32>], areas_mm2: &[Scalar]) -> Vec<u32> {
    let mut gone = vec![false; neighbours.len()];
    let mut ordered = Vec::new();
    while let Some(part) = next_off(neighbours, &gone, areas_mm2) {
        gone[part as usize] = true;
        ordered.push(part);
    }
    ordered
}

/// The part to take off next: of those still bordering another, the smallest with one such
/// neighbour, or the smallest of all where none has one.
fn next_off(neighbours: &[Vec<u32>], gone: &[bool], areas_mm2: &[Scalar]) -> Option<u32> {
    let left = |part: usize| {
        (neighbours[part].iter())
            .filter(|other| !gone[**other as usize])
            .count()
    };
    let smallest = |leaves_only: bool| {
        (0..neighbours.len())
            .filter(|part| !gone[*part] && left(*part) > 0)
            .filter(|part| !leaves_only || left(*part) == 1)
            .min_by(|a, b| areas_mm2[*a].total_cmp(&areas_mm2[*b]).then(a.cmp(b)))
    };
    smallest(true)
        .or_else(|| smallest(false))
        .map(|part| part as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chain_comes_apart_from_its_ends_inward_smallest_first() {
        // 0 — 1 — 2 — 3, part 3 the smallest end.
        let neighbours = [vec![1], vec![0, 2], vec![1, 3], vec![2]];
        let ordered = cutting_order(&neighbours, &[10.0, 40.0, 30.0, 5.0]);
        assert_eq!(ordered, vec![3, 0, 2]);
    }

    #[test]
    fn a_ring_with_no_end_is_cut_from_its_smallest_part() {
        let neighbours = [vec![1, 2], vec![0, 2], vec![0, 1]];
        let ordered = cutting_order(&neighbours, &[10.0, 20.0, 30.0]);
        assert_eq!(ordered, vec![0, 1]);
    }
}
