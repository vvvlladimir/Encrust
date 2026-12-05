//! A joint planned on a seam and done later to the pieces its halves were cut into, so that a
//! model cut into parts is joined on the seams its plain cut read; see `docs/design/joints.md`.

use std::sync::Arc;

use core_csg::Solid;
use core_geometry::{Aabb, BoundingVolume, Mesh};

use crate::error::JointError;
use crate::join::{Planned, Work};

impl Work {
    /// Whether it changes nothing.
    pub fn is_idle(&self) -> bool {
        let meshes = [&self.pillars, &self.pegs, &self.sockets];
        meshes.iter().all(|mesh| mesh.faces.is_empty()) && self.cups.is_empty()
    }

    /// The box everything it puts on or takes out fills.
    pub fn aabb(&self) -> Option<Aabb> {
        let meshes = [&self.pillars, &self.pegs, &self.sockets];
        (meshes.into_iter().chain(&self.cups))
            .filter_map(Mesh::aabb)
            .reduce(|all, one| all.merged(&one))
    }

    /// Its pillars cut to `outside`, the model's outside.
    pub(crate) fn clip_pillars(&mut self, outside: &Solid) -> Result<(), JointError> {
        if !self.pillars.faces.is_empty() {
            self.pillars = Solid::new(&self.pillars)?.intersection(outside)?.mesh();
        }
        Ok(())
    }

    /// What it puts on: its pillars and pegs.
    pub(crate) fn added(&self) -> Result<Solid, JointError> {
        Ok(Solid::new(&self.pillars)?.union(&Solid::new(&self.pegs)?)?)
    }

    /// `solid` with `added` put on, then its sockets and cups taken out.
    pub(crate) fn done_to(
        &self,
        solid: &Solid,
        added: Option<&Solid>,
    ) -> Result<Solid, JointError> {
        let mut solid = match added {
            Some(added) => solid.union(added)?,
            None => solid.clone(),
        };
        if !self.sockets.faces.is_empty() {
            solid = solid.difference(&Solid::new(&self.sockets)?)?;
        }
        for cup in &self.cups {
            solid = solid.difference(&Solid::new(cup)?)?;
        }
        Ok(solid)
    }
}

/// A piece the joints of the seams it holds are done to, one seam after another.
#[derive(Debug)]
pub struct Workpiece {
    mesh: Arc<Mesh>,
    /// Read on the first joint done to it.
    solid: Option<Solid>,
}

impl Workpiece {
    /// `mesh`, as cut, to be worked.
    pub fn new(mesh: Arc<Mesh>) -> Self {
        Self { mesh, solid: None }
    }

    /// The piece as cut, before any joint.
    pub fn plain(&self) -> &Mesh {
        &self.mesh
    }

    /// The piece with every joint done to it.
    pub fn into_mesh(self) -> Mesh {
        match self.solid {
            Some(solid) => solid.mesh(),
            None => Arc::unwrap_or_clone(self.mesh),
        }
    }

    fn read(&mut self) -> Result<(), JointError> {
        if self.solid.is_none() {
            self.solid = Some(Solid::new(&self.mesh)?);
        }
        Ok(())
    }
}

/// Where one half's work goes among the pieces that half was cut into: `base` takes what it
/// puts on, less what the others of `reached` hold of it, and every one loses what it takes out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reach {
    pub base: usize,
    pub reached: Vec<usize>,
}

/// `planned` done to `pieces`, its below then its above half's work where `reach` says; a
/// failure leaves every piece as it was.
pub fn work_planned(
    pieces: &mut [Workpiece],
    planned: &Planned,
    reach: &[Reach; 2],
) -> Result<(), JointError> {
    let mut done: Vec<(usize, Solid)> = Vec::new();
    for (work, reach) in [&planned.below, &planned.above].into_iter().zip(reach) {
        if work.is_idle() {
            continue;
        }
        let mut touched = reach.reached.clone();
        if !touched.contains(&reach.base) {
            touched.push(reach.base);
        }
        for at in &touched {
            pieces[*at].read()?;
        }
        let added = held_back(work, pieces, reach)?;
        for at in touched {
            let Some(solid) = pieces[at].solid.as_ref() else {
                continue;
            };
            let added = added.as_ref().filter(|_| at == reach.base);
            done.push((at, work.done_to(solid, added)?));
        }
    }
    for (at, solid) in done {
        pieces[at].solid = Some(solid);
    }
    Ok(())
}

/// What `work` puts on, less what the pieces it reaches besides its base hold of it; none
/// where it puts nothing on.
fn held_back(
    work: &Work,
    pieces: &[Workpiece],
    reach: &Reach,
) -> Result<Option<Solid>, JointError> {
    if work.pillars.faces.is_empty() && work.pegs.faces.is_empty() {
        return Ok(None);
    }
    let mut added = work.added()?;
    let others = (reach.reached.iter()).filter(|at| **at != reach.base);
    for solid in others.filter_map(|at| pieces[*at].solid.as_ref()) {
        added = added.difference(solid)?;
    }
    Ok(Some(added))
}
