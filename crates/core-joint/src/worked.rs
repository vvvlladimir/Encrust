//! A joint planned on a seam and done later to the pieces its halves were cut into, so that a
//! model cut into parts is joined on the seams its plain cut read; see `docs/design/joints.md`.

use std::sync::Arc;

use core_csg::Solid;
use core_geometry::{Aabb, BoundingVolume, Mesh, split};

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

/// Where one half's work goes among its pieces. `base` has priority where several pieces
/// can carry an addition. Every reached piece loses what the work takes out.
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
        touched.retain(|at| *at != reach.base);
        touched.insert(0, reach.base);
        for at in &touched {
            pieces[*at].read()?;
        }
        let additions = assigned(work, pieces, &touched)?;
        for (at, added) in touched.into_iter().zip(additions) {
            let Some(solid) = pieces[at].solid.as_ref() else {
                continue;
            };
            done.push((at, work.done_to(solid, added.as_ref())?));
        }
    }
    for (at, solid) in done {
        pieces[at].solid = Some(solid);
    }
    Ok(())
}

/// The connected additions of `work`, each assigned to a part it joins.
fn assigned(
    work: &Work,
    pieces: &[Workpiece],
    touched: &[usize],
) -> Result<Vec<Option<Solid>>, JointError> {
    let mut additions = vec![None; touched.len()];
    let added = work.added()?;
    if added.is_empty() {
        return Ok(additions);
    }
    if let [only] = additions.as_mut_slice() {
        *only = Some(added);
        return Ok(additions);
    }
    for shell in split(&added.mesh()) {
        let mut adding = Solid::new(&shell)?;
        let bounds = adding.aabb();
        let nearby = touched.iter().enumerate().filter_map(|(index, at)| {
            let solid = pieces[*at].solid.as_ref()?;
            bounds
                .zip(solid.aabb())
                .is_some_and(|(bounds, part)| bounds.intersects(&part))
                .then_some((index, solid))
        });
        let mut owner = None;
        for (index, solid) in nearby {
            if owner.is_none() && !adding.intersection(solid)?.is_empty() {
                owner = Some(index);
            } else {
                adding = adding.difference(solid)?;
            }
        }
        let index = owner.ok_or(JointError::Detached)?;
        additions[index] = Some(match &additions[index] {
            Some(existing) => adding.union(existing)?,
            None => adding,
        });
    }
    Ok(additions)
}

#[cfg(test)]
mod tests {
    use core_geometry::{Vec3, cuboid, signed_volume, split};

    use super::*;

    #[test]
    fn two_pins_on_different_parts_stay_attached_to_their_own_parts() {
        let body = |x: f32| {
            Workpiece::new(Arc::new(cuboid(
                Vec3::new(x, 0.0, 0.0),
                Vec3::new(x + 10.0, 10.0, 5.0),
            )))
        };
        let pin = |x: f32| cuboid(Vec3::new(x, 4.0, 4.0), Vec3::new(x + 2.0, 6.0, 8.0));
        let mut pieces = [body(0.0), body(10.0)];
        let mut pegs = pin(4.0);
        pegs.append(&pin(14.0));
        let planned = Planned {
            below: Work {
                pegs,
                ..Work::default()
            },
            ..Planned::default()
        };
        let reach = Reach {
            base: 0,
            reached: vec![0, 1],
        };
        work_planned(&mut pieces, &planned, &[reach.clone(), reach])
            .expect("the pins and half blocks are solids");
        for mesh in pieces.map(Workpiece::into_mesh) {
            assert_eq!(split(&mesh).len(), 1, "both pins have an attached foot");
            let volume = signed_volume(&mesh);
            assert!(
                (volume - 512.0).abs() < 0.01,
                "500 mm³ of body and 12 mm³ of pin, got {volume}"
            );
        }
    }

    #[test]
    fn a_detached_fixing_leaves_the_parts_unchanged() {
        let body = |x: f32| cuboid(Vec3::new(x, 0.0, 0.0), Vec3::new(x + 2.0, 2.0, 2.0));
        let mut pieces = [0.0, 8.0].map(|x| Workpiece::new(Arc::new(body(x))));
        let planned = Planned {
            below: Work {
                pegs: body(4.0),
                ..Work::default()
            },
            ..Planned::default()
        };
        let reach = Reach {
            base: 0,
            reached: vec![0, 1],
        };
        assert_eq!(
            work_planned(&mut pieces, &planned, &[reach.clone(), reach]),
            Err(JointError::Detached),
            "a 2 mm block in the gap attaches to neither part"
        );
        for mesh in pieces.map(Workpiece::into_mesh) {
            assert!(
                (signed_volume(&mesh) - 8.0).abs() < 0.01,
                "the 2 mm cubes keep their volume"
            );
        }
    }
}
