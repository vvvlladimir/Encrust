//! A model cut along a line drawn on it: a knife, a loop or a loop pressed through; see
//! `docs/design/cutting.md`, "Cut along a line".

mod preview;

use std::ops::ControlFlow;

use core_csg::CsgError;
use core_geometry::{
    Aabb, Adjacency, Bvh, CutLine, CutLineError, Cutter, DEFAULT_WELD_TOLERANCE, LineShape, Mat4,
    Mesh, Scalar, SeverError, Severed, SurfacePathError, SurfacePoint, Vec3, in_canonical_order,
    knife_cutter, severed, surface_path, through_cutter, weld,
};

use crate::cancel::Cancel;
use crate::error::VolumeError;

use super::cutter::{PartedOff, parted, solid_of, split_by};

pub use preview::{LinePreview, preview_along};

/// A model cut in two along a line, and the way its part comes off.
#[derive(Debug, Clone, Default)]
pub struct LineCut {
    pub parted: PartedOff,
    /// Unit, from the rest across the seam into the part; none for a cut through.
    pub toward_part: Option<Vec3>,
    /// How far a loop's cap passes through the model at most, mm: its sides overlap there.
    pub proud_mm: Scalar,
    /// The surface the cut ran along: a loop's seam itself, any other line's sheet carried
    /// out past the model.
    pub seam: Mesh,
}

/// Cuts `mesh` along `line`, in the coordinates `mesh` is in, a loop walked over its surface
/// from point to point first.
///
/// [`VolumeError::CutLine`] where the line cannot cut, [`VolumeError::CutMissed`] where it
/// leaves nothing on one side, [`VolumeError::Csg`] where the model is open on the cut, or no
/// solid the exact cut reads, and [`VolumeError::Cancelled`] when `cancel` gives up.
pub fn cut_along(mesh: &Mesh, line: &CutLine, cancel: Cancel<'_>) -> Result<LineCut, VolumeError> {
    // A joint built on a piece reorders all of it, and the cut breaks ties by index; see
    // docs/design/segmentation.md, "In the window".
    let welded = weld(&in_canonical_order(mesh), DEFAULT_WELD_TOLERANCE).mesh;
    let bounds = welded.aabb().ok_or(VolumeError::EmptyMesh)?;
    if let LineShape::Loop = line.shape {
        let (cut, _) = cut_round(&welded, &line.points, cancel)?;
        return Ok(LineCut {
            parted: PartedOff {
                part: cut.part,
                rest: cut.rest,
            },
            toward_part: Some(cut.toward_part),
            proud_mm: cut.proud_mm,
            seam: cut.seam,
        });
    }
    let (body, cutter) = rayon::join(
        || solid_of(&welded),
        || swept(line, &bounds).map_err(VolumeError::from),
    );
    let (body, cutter) = (body?, cutter?);
    if cancel.asked() {
        return Err(VolumeError::Cancelled);
    }
    let (part, rest) = split_by(&body, &solid_of(&cutter.mesh)?)?;
    Ok(LineCut {
        parted: parted(part, rest, &VolumeError::CutMissed)?,
        toward_part: cutter.toward_part,
        proud_mm: 0.0,
        seam: cutter.seam,
    })
}

/// The cutter of a line swept along the view.
fn swept(line: &CutLine, bounds: &Aabb) -> Result<Cutter, CutLineError> {
    match line.shape {
        LineShape::Knife { toward } => knife_cutter(&line.points, toward, bounds),
        LineShape::Through { toward } => through_cutter(&line.points, toward, bounds),
        // Cut by its own sheet: it sweeps nothing along the view.
        LineShape::Loop => Err(CutLineError::NoDirection),
    }
}

/// `welded` cut along the closed line through `points`, and that line as walked over it.
fn cut_round(
    welded: &Mesh,
    points: &[Vec3],
    cancel: Cancel<'_>,
) -> Result<(Severed, Vec<Vec3>), VolumeError> {
    let bvh = Bvh::build(welded);
    let walked = walked_along((welded, &Adjacency::of(welded), &bvh), points, true, cancel)?;
    if cancel.asked() {
        return Err(VolumeError::Cancelled);
    }
    let cut =
        severed(welded, &bvh, &walked.points, &walked.crossed).map_err(|error| match error {
            SeverError::Line(why) => VolumeError::CutLine(why),
            SeverError::Missed => VolumeError::CutMissed,
            SeverError::Open => CsgError::NotSolid(error.to_string()).into(),
        })?;
    Ok((cut, walked.points))
}

/// A line walked over a mesh's surface.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WalkedLine {
    pub points: Vec<Vec3>,
    /// The edge of the mesh each point lies on where the walk crossed one, lower corner first.
    pub crossed: Vec<Option<[u32; 2]>>,
}

/// The line through `points` walked over the mesh's surface from each to the next, round to
/// the first where `closed`; a step between surfaces no edge joins is taken straight.
///
/// [`VolumeError::Cancelled`] when `cancel` gives up.
pub fn walked_along(
    (mesh, adjacency, bvh): (&Mesh, &Adjacency, &Bvh),
    points: &[Vec3],
    closed: bool,
    cancel: Cancel<'_>,
) -> Result<WalkedLine, VolumeError> {
    let on_surface: Vec<SurfacePoint> = points
        .iter()
        .filter_map(|point| bvh.closest(*point))
        .map(|closest| SurfacePoint {
            face: closest.face,
            point: closest.point,
        })
        .collect();
    let count = on_surface.len();
    let mut walked = WalkedLine::default();
    for (index, from) in on_surface.iter().enumerate() {
        walked.points.push(from.point);
        walked.crossed.push(None);
        if !closed && index + 1 == count {
            break;
        }
        let to = on_surface[(index + 1) % count];
        let mut watch = |_: Scalar| {
            if cancel.asked() {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        };
        let path = match surface_path(mesh, adjacency, Mat4::IDENTITY, *from, to, &mut watch) {
            Ok(path) => path,
            Err(SurfacePathError::Stopped) => return Err(VolumeError::Cancelled),
            Err(SurfacePathError::Unreachable { .. } | SurfacePathError::FaceOutOfRange { .. }) => {
                continue;
            }
        };
        let between = path.points.len().saturating_sub(1).max(1);
        walked.points.extend(&path.points[1..between]);
        walked.crossed.extend(path.crossed.into_iter().map(Some));
    }
    Ok(walked)
}
