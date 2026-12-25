use crate::mend::wrong;
use crate::orient::Winding;
use crate::{
    DEFAULT_SEAM_TOLERANCE, Mesh, Orientation, Stitched, diagnose, remove_duplicate_faces,
    stitch_seams,
};

/// What [`settle`] changed on a welded mesh.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settled {
    /// Faces laid over others that went, by their index before any did.
    pub doubled: Vec<u32>,
    pub stitched: Stitched,
    /// Counted on the faces as they were before any was split.
    pub orientation: Orientation,
    /// The faces turned, by index: only for a `mapped` mesh, whose map turns with them.
    pub turned: Vec<u32>,
}

/// Every change import makes unasked to a welded mesh: doubled faces dropped, seams stitched,
/// winding fixed. A `mapped` mesh keeps its seams, since a split face has no place in its map.
pub fn settle(mesh: &mut Mesh, mapped: bool) -> Settled {
    let doubled = remove_duplicate_faces(mesh);
    let winding = Winding::agreed(mesh);
    // Between the two steps: a seam's sides walk it opposite ways, and an open shell round a
    // cavity does not hold it.
    let stitched = if mapped || !winding.has_open_edge() {
        Stitched::default()
    } else {
        stitch_unless_worse(mesh)
    };
    let (orientation, flipped) = if stitched.edges_split == 0 {
        winding.outward(mesh)
    } else {
        outward_once_stitched(mesh, &winding.into_turned())
    };
    let turned = if mapped {
        (0..)
            .zip(&flipped)
            .filter(|(_, turned)| **turned)
            .map(|(face, _)| face)
            .collect()
    } else {
        Vec::new()
    };
    Settled {
        doubled,
        stitched,
        orientation,
        turned,
    }
}

/// Turns a stitched mesh outward. `before` is which faces were turned ahead of the split,
/// whose first piece keeps its face's index.
fn outward_once_stitched(mesh: &mut Mesh, before: &[bool]) -> (Orientation, Vec<bool>) {
    let (orientation, after) = Winding::agreed(mesh).outward(mesh);
    let flipped: Vec<bool> = before
        .iter()
        .zip(&after)
        .map(|(was, is)| was ^ is)
        .collect();
    let orientation = Orientation {
        flipped_faces: flipped.iter().filter(|flipped| **flipped).count(),
        ..orientation
    };
    (orientation, flipped)
}

fn stitch_unless_worse(mesh: &mut Mesh) -> Stitched {
    let found = mesh.faces.clone();
    let stitched = stitch_seams(mesh, DEFAULT_SEAM_TOLERANCE);
    if stitched.edges_split == 0 {
        return stitched;
    }
    let after = wrong(&diagnose(mesh));
    let faces = std::mem::replace(&mut mesh.faces, found);
    if after > wrong(&diagnose(mesh)) {
        return Stitched::default();
    }
    mesh.faces = faces;
    stitched
}

#[cfg(test)]
mod tests;
