use std::sync::{Arc, OnceLock};

use core_csg::Solid;
use core_geometry::{Cut, Mesh, Plane, Scalar, Vec3};

use crate::error::JointError;
use crate::fit::{Fit, Joinable};
use crate::nearby::Nearby;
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
pub struct Work {
    pub pillars: Mesh,
    pub pegs: Mesh,
    pub sockets: Mesh,
    /// Taken out one after another, as two of them may cross.
    pub cups: Vec<Mesh>,
}

/// The work on both halves and the dowels to print beside them.
#[derive(Debug, Default)]
pub struct Planned {
    pub below: Work,
    pub above: Work,
    pub loose: Vec<Dowel>,
}

/// Joins the two halves of a cut as `joints` asks, so they go back together true. A plain
/// cut, or a face with no room for any fixing, hands the halves back as they were; sizes that
/// cannot be built are [`Joints::check`]'s errors, a dovetail on a curved seam
/// [`JointError::NotFlat`], a key taller than the assembly travel [`JointError::Blocked`].
///
/// See `docs/design/joints.md` for where fixings go and how big they are.
pub fn join(halves: Halves<'_>, joints: &Joints) -> Result<Joined, JointError> {
    joints.check()?;
    let (seam, free_mm) = halves.seam.for_joint(&halves.cut, joints, &OnceLock::new());
    let (probes, nearby) = (Probes::default(), Nearby::default());
    let face = Face {
        cut: &halves.cut,
        seam: &seam,
        printed: halves.printed,
        solid: halves.solid,
        probes: &probes,
        nearby: &nearby,
        free_mm,
    };
    let (planned, fit) = planned_on(face, joints)?;
    Ok(Joined {
        below: worked(halves.cut.below, &planned.below)?,
        above: worked(halves.cut.above, &planned.above)?,
        loose: planned.loose,
        fit,
    })
}

/// What `joints` builds into `face`'s halves, its pillars cut to the model's outside, and what
/// fits; `joints` checked and `face` read the side it asks.
pub(crate) fn planned_on(face: Face<'_>, joints: &Joints) -> Result<(Planned, Fit), JointError> {
    let outside = face.solid.unwrap_or(face.printed);
    let (mut planned, mut fit) = match Site::of(face, joints)? {
        None => Default::default(),
        Some(site) => {
            let found = site.find(joints);
            (site.built(&found), site.fit(joints, &found))
        }
    };
    if joints.kind.is_some() {
        // A cut face that shows no piece still leaves out the joint asked of it.
        fit.asked = fit.asked.max(1);
    }
    if joints.is_flipped() {
        std::mem::swap(&mut planned.below, &mut planned.above);
    }
    if !planned.below.pillars.faces.is_empty() || !planned.above.pillars.faces.is_empty() {
        let outside = Solid::new(outside)?;
        planned.below.clip_pillars(&outside)?;
        planned.above.clip_pillars(&outside)?;
    }
    Ok((planned, fit))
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

/// `below` and `above` of `printed`, cut along `surface` and coming apart along `toward`, joined
/// as `joints` asks; [`JointError::NotRelief`] where the seam does not come apart that way.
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
        assembled: OnceLock::new(),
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
        assembled: OnceLock::new(),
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
fn worked(half: Mesh, work: &Work) -> Result<Mesh, JointError> {
    if work.is_idle() {
        return Ok(half);
    }
    let added = work.added()?;
    Ok(work.done_to(&Solid::new(&half)?, Some(&added))?.mesh())
}
