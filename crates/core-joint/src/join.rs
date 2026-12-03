use std::sync::{Arc, OnceLock};

use core_csg::Solid;
use core_geometry::{Cut, Mesh, Plane, Scalar, Vec3};

use crate::error::JointError;
use crate::fit::{Fit, Joinable};
use crate::probe::Probes;
use crate::seam::Seam;
use crate::settings::Joints;
use crate::site::{Face, Site};

/// A model cut in two, with what `join` needs to read its material on either side.
#[derive(Debug)]
pub struct Halves<'a> {
    /// The halves of what prints, closed over the cut, the lower's cap faces last.
    pub cut: Cut,
    pub seam: Seam,
    /// What prints, uncut, in the same space as the halves.
    pub printed: &'a Mesh,
    /// The model's outside alone, uncut, where what prints is a hollowed shell of it: a
    /// socket over the cavity then stands on a pillar of it.
    pub solid: Option<&'a Mesh>,
}

/// The halves joined: one carrying what goes into the other, both their sockets.
#[derive(Debug, Clone, Default)]
pub struct Joined {
    pub below: Mesh,
    pub above: Mesh,
    /// Dowels to print beside the halves.
    pub loose: Vec<Dowel>,
    /// What of the joint asked went in.
    pub fit: Fit,
}

/// A loose dowel standing on the plate at the origin, round the z axis.
#[derive(Debug, Clone)]
pub struct Dowel {
    pub mesh: Mesh,
    pub radius_mm: Scalar,
}

/// What one half gains and loses, in the order it is done: pillars and rails cut to the
/// model's outside, then pegs, then sockets.
#[derive(Debug, Default)]
pub(crate) struct Work {
    pub pillars: Mesh,
    pub pegs: Mesh,
    pub sockets: Mesh,
    /// Taken out one after another, as two of them may cross.
    pub cups: Vec<Mesh>,
}

/// The work on both halves and the dowels to print beside them.
#[derive(Debug, Default)]
pub(crate) struct Planned {
    pub below: Work,
    pub above: Work,
    pub loose: Vec<Dowel>,
}

/// Joins the two halves of a cut as `joints` asks, so they go back together true. A plain
/// cut, or a face with no room for any fixing, hands the halves back as they were; sizes that
/// cannot be built are [`Joints::check`]'s errors, a dovetail on a curved seam
/// [`JointError::NotFlat`].
///
/// See `docs/design/joints.md` for where fixings go and how big they are.
pub fn join(halves: Halves<'_>, joints: &Joints) -> Result<Joined, JointError> {
    joints.check()?;
    let flipped = joints.is_flipped();
    let seam = halves.seam.seen(flipped);
    let probes = Probes::default();
    let (mut planned, fit) = match Site::of(Face::of(&halves, &seam, &probes), joints.kind)? {
        None => Default::default(),
        Some(site) => {
            let found = site.find(joints);
            (site.built(&found), site.fit(joints, &found))
        }
    };
    if flipped {
        std::mem::swap(&mut planned.below, &mut planned.above);
    }
    let needs_solid =
        !planned.below.pillars.faces.is_empty() || !planned.above.pillars.faces.is_empty();
    let outside = if needs_solid {
        Some(Solid::new(halves.solid.unwrap_or(halves.printed))?)
    } else {
        None
    };
    Ok(Joined {
        below: worked(halves.cut.below, &planned.below, outside.as_ref())?,
        above: worked(halves.cut.above, &planned.above, outside.as_ref())?,
        loose: planned.loose,
        fit,
    })
}

/// A model cut in two and its halves joined, as [`cut_and_join`] leaves them.
#[derive(Debug, Clone)]
pub struct CutJoined {
    pub joined: Joined,
    /// Cut loops that did not close, and were left uncapped.
    pub open_loops: usize,
    /// Why the halves were left plain when they were to be joined.
    pub unjoined: Option<JointError>,
}

/// `printed` cut by `plane` and its halves joined as `joints` asks, or `None` where the
/// plane misses it. `solid` is the model's outside where `printed` is a hollowed shell of it.
/// A joint that cannot be built leaves the halves plain, with the reason.
pub fn cut_and_join(
    printed: &Mesh,
    solid: Option<&Mesh>,
    plane: Plane,
    joints: Option<&Joints>,
) -> Option<CutJoined> {
    let halves = core_geometry::cut(printed, plane);
    if halves.below.is_empty() || halves.above.is_empty() {
        return None;
    }
    let open_loops = halves.open_loops;
    let on = (Seam::flat(plane), printed, solid);
    Some(joined_or_plain(halves, on, joints, open_loops))
}

/// `below` and `above` of `printed`, cut apart along `surface` and pulling apart along
/// `toward` into `above`, joined as `joints` asks. A seam that is not one height over the
/// plane square to `toward`, or no such way at all, leaves them plain with
/// [`JointError::NotRelief`].
pub fn join_along(
    printed: &Mesh,
    (below, above): (Mesh, Mesh),
    (toward, surface): (Option<Vec3>, &Mesh),
    joints: Option<&Joints>,
) -> CutJoined {
    let seam = toward
        .ok_or(JointError::NotRelief)
        .and_then(|toward| Seam::curved(toward, surface));
    match seam {
        Ok(seam) => {
            let halves = seam.halves(below, above);
            joined_or_plain(halves, (seam, printed, None), joints, 0)
        }
        Err(error) => CutJoined {
            joined: Joined {
                below,
                above,
                ..Joined::default()
            },
            open_loops: 0,
            unjoined: joints.filter(|joints| joints.kind.is_some()).map(|_| error),
        },
    }
}

/// `printed` cut by `plane`, whose outside is `solid`, to be asked what it takes of a joint;
/// `None` where the plane misses it.
pub fn joinable(printed: Mesh, solid: Option<Mesh>, plane: Plane) -> Option<Joinable> {
    let cut = core_geometry::cut(&printed, plane);
    let parted = !cut.below.is_empty() && !cut.above.is_empty();
    parted.then(|| Joinable {
        cut,
        seam: Seam::flat(plane),
        printed: Arc::new(printed),
        solid,
        face: OnceLock::new(),
        probes: Probes::default(),
    })
}

/// [`join_along`]'s halves, to be asked what they take of a joint; [`JointError::NotRelief`]
/// where they would be left plain.
pub fn joinable_along(
    printed: Arc<Mesh>,
    (below, above): (Mesh, Mesh),
    (toward, surface): (Option<Vec3>, &Mesh),
) -> Result<Joinable, JointError> {
    let seam = Seam::curved(toward.ok_or(JointError::NotRelief)?, surface)?;
    Ok(Joinable {
        cut: seam.halves(below, above),
        seam,
        printed,
        solid: None,
        face: OnceLock::new(),
        probes: Probes::default(),
    })
}

fn plain(halves: Cut) -> Joined {
    Joined {
        below: halves.below,
        above: halves.above,
        ..Joined::default()
    }
}

/// `halves` cut along `seam` of `printed`, whose outside is `solid`, joined as `joints` asks,
/// or left plain with the reason where a joint was asked and could not be built.
fn joined_or_plain(
    halves: Cut,
    (seam, printed, solid): (Seam, &Mesh, Option<&Mesh>),
    joints: Option<&Joints>,
    open_loops: usize,
) -> CutJoined {
    let Some(joints) = joints.filter(|joints| joints.kind.is_some()) else {
        return CutJoined {
            joined: plain(halves),
            open_loops,
            unjoined: None,
        };
    };
    let joining = Halves {
        cut: halves.clone(),
        seam,
        printed,
        solid,
    };
    let (joined, unjoined) = match join(joining, joints) {
        Ok(joined) => (joined, None),
        Err(error) => (plain(halves), Some(error)),
    };
    CutJoined {
        joined,
        open_loops,
        unjoined,
    }
}

/// `half` with `work` done to it, left as it is where there is none.
fn worked(half: Mesh, work: &Work, outside: Option<&Solid>) -> Result<Mesh, JointError> {
    let idle = [&work.pillars, &work.pegs, &work.sockets]
        .iter()
        .all(|mesh| mesh.faces.is_empty());
    if idle && work.cups.is_empty() {
        return Ok(half);
    }
    let mut solid = Solid::new(&half)?;
    if let Some(outside) = outside.filter(|_| !work.pillars.faces.is_empty()) {
        solid = solid.union(&Solid::new(&work.pillars)?.intersection(outside)?)?;
    }
    if !work.pegs.faces.is_empty() {
        solid = solid.union(&Solid::new(&work.pegs)?)?;
    }
    if !work.sockets.faces.is_empty() {
        solid = solid.difference(&Solid::new(&work.sockets)?)?;
    }
    for cup in &work.cups {
        solid = solid.difference(&Solid::new(cup)?)?;
    }
    Ok(solid.mesh())
}
