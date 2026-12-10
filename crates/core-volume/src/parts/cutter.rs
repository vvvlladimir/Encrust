//! A model cut by a closed body, the cutter, into the part it marks and the rest; see
//! `docs/design/parts.md`.

use core_csg::Solid;
use core_geometry::Mesh;

use crate::error::VolumeError;

use super::pieces::{nest, shells};

/// A model cut in two where the part a point is on joins the rest.
#[derive(Debug, Clone, Default)]
pub struct PartedOff {
    /// The side the point is on.
    pub part: Mesh,
    pub rest: Mesh,
}

pub(super) fn solid_of(mesh: &Mesh) -> Result<Solid, VolumeError> {
    Ok(Solid::new(mesh)?)
}

/// What of `body` is inside `cutter` and what is outside it.
pub(super) fn split_by(body: &Solid, cutter: &Solid) -> Result<(Mesh, Mesh), VolumeError> {
    let (inside, outside) = rayon::join(|| body.intersection(cutter), || body.difference(cutter));
    Ok((inside?.mesh(), outside?.mesh()))
}

/// `body` cut by `cutter`, each body of what is inside it and outside it given to the part
/// where `is_part` says so, and each side made whole again where the cutter went through it.
/// `missed` is the error where either side comes to nothing.
pub(super) fn cut_sorted(
    body: &Solid,
    cutter: &Mesh,
    is_part: impl Fn(&Mesh, bool) -> bool + Sync,
    missed: &VolumeError,
) -> Result<PartedOff, VolumeError> {
    let (inside, outside) = split_by(body, &solid_of(cutter)?)?;
    let ((part_in, rest_in), (part_out, rest_out)) = rayon::join(
        || sorted(&inside, true, &is_part),
        || sorted(&outside, false, &is_part),
    );
    let (part, rest) = rayon::join(
        || whole(body, [&part_in, &part_out], [&rest_in, &rest_out], missed),
        || whole(body, [&rest_in, &rest_out], [&part_in, &part_out], missed),
    );
    parted(part?, rest?, missed)
}

/// One side from its pieces inside and outside the cutter: the one piece where the other is
/// empty, otherwise `body` less the other side's pieces.
///
/// Never their union: the two meet across a face of the cutter, and an exact union of solids
/// touching over a face can keep both copies of it inside the side.
fn whole(
    body: &Solid,
    pieces: [&Mesh; 2],
    other: [&Mesh; 2],
    missed: &VolumeError,
) -> Result<Mesh, VolumeError> {
    match pieces {
        [inside, outside] if inside.faces.is_empty() => return Ok(outside.clone()),
        [inside, outside] if outside.faces.is_empty() => return Ok(inside.clone()),
        _ => {}
    }
    let mut other = other.into_iter().filter(|piece| !piece.faces.is_empty());
    let Some(first) = other.next() else {
        return Err(missed.clone());
    };
    let mut left = body.difference(&solid_of(first)?)?;
    for piece in other {
        left = left.difference(&solid_of(piece)?)?;
    }
    Ok(left.mesh())
}

/// The two sides, or `missed` where either is empty.
pub(super) fn parted(
    part: Mesh,
    rest: Mesh,
    missed: &VolumeError,
) -> Result<PartedOff, VolumeError> {
    if part.faces.is_empty() || rest.faces.is_empty() {
        return Err(missed.clone());
    }
    Ok(PartedOff { part, rest })
}

/// The bodies of `mesh` split into those of the part and those of the rest.
fn sorted(
    mesh: &Mesh,
    in_cutter: bool,
    is_part: &(impl Fn(&Mesh, bool) -> bool + Sync),
) -> (Mesh, Mesh) {
    let (mut part, mut rest) = (Mesh::default(), Mesh::default());
    for body in nest(shells(mesh)) {
        if is_part(&body.mesh, in_cutter) {
            part.append(&body.mesh);
        } else {
            rest.append(&body.mesh);
        }
    }
    (part, rest)
}
