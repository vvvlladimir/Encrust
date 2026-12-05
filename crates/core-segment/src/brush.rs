//! A painting changed by hand: parts painted as one, and faces brushed off a part onto those
//! beside it. Each answers the faces that change, with their new part.

use std::collections::VecDeque;

use core_geometry::{Adjacency, FastMap, Region};

/// The faces of `parts` not painted `into`, each with `into`: the parts painted as one.
pub fn merged(part_of_face: &[u32], into: u32, parts: &[u32]) -> Vec<(usize, u32)> {
    (part_of_face.iter().enumerate())
        .filter(|(_, part)| **part != into && parts.contains(part))
        .map(|(face, _)| (face, into))
        .collect()
}

/// The faces of `part` in `under`, each with the part that reaches it first from beside it,
/// across the edges `adjacency` joins.
pub fn given_away(
    adjacency: &Adjacency,
    part_of_face: &[u32],
    under: &Region,
    part: u32,
) -> Vec<(usize, u32)> {
    let neighbours = |face: usize| adjacency.neighbours(face).iter().map(|at| *at as usize);
    let mine = |face: usize| under.contains(face) && part_of_face[face] == part;
    let mut given: FastMap<usize, u32> = FastMap::default();
    let mut queue = VecDeque::new();
    for face in under.faces().filter(|face| mine(*face)) {
        let beside = neighbours(face).map(|other| part_of_face[other]);
        if let Some(to) = { beside }.find(|other| *other != part) {
            given.insert(face, to);
            queue.push_back((face, to));
        }
    }
    while let Some((face, to)) = queue.pop_front() {
        for other in neighbours(face) {
            if mine(other) && !given.contains_key(&other) {
                given.insert(other, to);
                queue.push_back((other, to));
            }
        }
    }
    given.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use core_geometry::{Vec3, cuboid};

    use super::*;

    #[test]
    fn parts_merged_take_the_first_parts_label() {
        let changed = merged(&[0, 1, 2, 1], 2, &[2, 1]);
        assert_eq!(changed, vec![(1, 2), (3, 2)]);
    }

    #[test]
    fn a_part_brushed_off_goes_to_the_part_beside_it() {
        let block = cuboid(Vec3::ZERO, Vec3::ONE);
        let top = |face: usize| {
            let corners = block.faces[face].map(|at| block.vertices[at as usize].z);
            corners.iter().all(|z| *z > 0.5)
        };
        let painted: Vec<u32> = (0..block.faces.len())
            .map(|face| u32::from(top(face)))
            .collect();
        let under: Region = (0..block.faces.len()).filter(|face| top(*face)).collect();
        let given = given_away(&Adjacency::of(&block), &painted, &under, 1);
        assert_eq!(given.len(), 2, "both faces of the top: {given:?}");
        assert!(
            given.iter().all(|(face, to)| top(*face) && *to == 0),
            "{given:?}"
        );
    }
}
