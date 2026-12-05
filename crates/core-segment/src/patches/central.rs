//! The face the first seed stands on: of the face nearest the centre of area and the faces
//! farthest from it in turn, the one that reaches the most of them, then the nearest to them.

use core_geometry::glam::DVec3;
use rayon::prelude::*;

use super::walk_from;
use crate::surface::Surface;

/// Faces tried for the central one, the face nearest the centre of area among them.
const CANDIDATES: usize = 32;

pub(super) fn central_face(surface: &Surface, walk: &[f64]) -> usize {
    let picked = candidates(surface);
    // Each candidate's walk is a whole-surface pass on its own: they run side by side.
    let scored: Vec<(usize, f64, usize)> = (picked.par_iter())
        .map(|&face| {
            let mut dist = vec![f64::INFINITY; surface.len()];
            walk_from(surface, face, walk, &mut dist, &mut Vec::new());
            let lost = picked
                .iter()
                .filter(|other| dist[**other].is_infinite())
                .count();
            let sum: f64 = (picked.iter().map(|other| dist[*other]))
                .filter(|d| d.is_finite())
                .sum();
            (lost, sum, face)
        })
        .collect();
    (scored.into_iter())
        .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)))
        .map_or(0, |(_, _, face)| face)
}

/// The face nearest the centre of area, then each time the face farthest in a straight line
/// from all those taken; ties to the lower face.
fn candidates(surface: &Surface) -> Vec<usize> {
    let middle = (0..surface.len()).fold(DVec3::ZERO, |sum, face| {
        sum + surface.centre[face] * (surface.area[face] / surface.total_area)
    });
    let nearest = (0..surface.len())
        .map(|face| (surface.centre[face].distance_squared(middle), face))
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
        .map_or(0, |(_, face)| face);
    let mut picked = vec![nearest];
    let mut away = vec![f64::INFINITY; surface.len()];
    while picked.len() < CANDIDATES.min(surface.len()) {
        let last = surface.centre[picked[picked.len() - 1]];
        (away.par_iter_mut().enumerate())
            .for_each(|(face, d)| *d = d.min(surface.centre[face].distance_squared(last)));
        let far = (0..surface.len())
            .max_by(|&a, &b| away[a].total_cmp(&away[b]).then(b.cmp(&a)))
            .unwrap_or(0);
        if away[far] <= 0.0 {
            break;
        }
        picked.push(far);
    }
    picked
}
