use std::ops::Range;

use core_csg::Solid;
use core_geometry::{Aabb, BoundingVolume, Components, Mesh, Scalar, Vec3, cuboid, split};
use rayon::prelude::*;

use super::chain::rim_hash;
use super::meets;
use super::site::{Cut, Site};
use crate::boolean::{CLEARANCE_MM, Whole, outward_shells, solid_of};
use crate::cancel::{Cancel, Step};

/// Past this share of the model's faces near its cuts, cutting there saves too little.
const MOST_NEAR: Scalar = 0.5;

/// Past this many sites, each a pass over the model's faces, the whole costs about as much:
/// 64 of them on two million faces take 1.1 s against its 1.6 s.
const MOST_SITES: usize = 64;

/// `mesh` less `cuts`, outward bodies, only the faces near each going through the engine and
/// the rest kept as they are, and where `cavity` then lies; see `docs/design/csg.md`.
pub(super) fn cut_near(
    mesh: &Mesh,
    cavity: Option<&Range<usize>>,
    cuts: &Mesh,
    cancel: Cancel<'_>,
) -> Result<(Mesh, Option<Range<usize>>), Whole> {
    if cavity.is_some_and(|faces| mesh.faces.get(faces.clone()).is_none()) {
        return Err(Whole::Cavity);
    }
    let sites = local_sites(mesh, cuts)?;
    cancel.begin(Step::Combining, sites.len());
    let cut = each(&sites, cancel, |site| site.cut(mesh, cavity))?;
    cancel.begin(Step::Finishing, 0);
    put_back(mesh, cavity, &cut)
}

/// What of `mesh` lies in any of `boxes`, only the faces near each going through the engine:
/// what a crop of the whole model read comes to, its shells unioned as that read unions them.
pub(crate) fn held_in(mesh: &Mesh, boxes: &[Aabb], cancel: Cancel<'_>) -> Result<Solid, Whole> {
    let mut bodies = Mesh::default();
    for region in boxes {
        bodies.append(&cuboid(region.mins, region.maxs));
    }
    let Some(shells) = outward_shells(mesh) else {
        return held_near(mesh, &bodies, cancel);
    };
    let is_part =
        |shell: &Mesh| shell.faces.len() as Scalar <= MOST_NEAR * mesh.faces.len() as Scalar;
    let held = shells
        .par_iter()
        .filter(|shell| {
            (shell.aabb()).is_some_and(|bounds| boxes.iter().any(|region| meets(&bounds, region)))
        })
        .map(|shell| match held_near(shell, &bodies, cancel) {
            // A small part beside a hole lies near it whole, and costs little to read so.
            Err(Whole::NotLocal) if is_part(shell) => {
                Ok(Solid::new(shell)?.intersection(&solid_of(&bodies)?)?)
            }
            held => held,
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Solid::union_all(&held)?)
}

/// What of `mesh`, its shells not crossing, lies in `bodies`.
fn held_near(mesh: &Mesh, bodies: &Mesh, cancel: Cancel<'_>) -> Result<Solid, Whole> {
    let sites = local_sites(mesh, bodies)?;
    // Told to nobody: the shells of one model run at once, each with sites of its own.
    let held = each(&sites, cancel.unwatched(), |site| site.held(mesh))?;
    Ok(Solid::union_all(&held)?)
}

/// `work` done on each of `sites`, none begun once the run is given up.
fn each<T: Send>(
    sites: &[Site],
    cancel: Cancel<'_>,
    work: impl Fn(&Site) -> Result<T, Whole> + Sync,
) -> Result<Vec<T>, Whole> {
    sites
        .par_iter()
        .map(|site| {
            if cancel.asked() {
                return Err(Whole::Cancelled);
            }
            let done = work(site)?;
            cancel.advance(1);
            Ok(done)
        })
        .collect()
}

/// [`sites`], where `mesh` is closed and they reach little enough of it.
fn local_sites(mesh: &Mesh, cuts: &Mesh) -> Result<Vec<Site>, Whole> {
    let sites = sites(mesh, cuts).ok_or(Whole::NotLocal)?;
    let near: usize = sites.iter().map(|site| site.near.len()).sum();
    if mesh.is_empty() || near as Scalar > MOST_NEAR * mesh.faces.len() as Scalar {
        return Err(Whole::NotLocal);
    }
    if rim_hash(mesh.faces.par_iter()) != 0 {
        return Err(Whole::Torn);
    }
    Ok(sites)
}

/// The bodies of `cuts` gathered where their boxes meet or one face of `mesh` reaches two;
/// `None` where they stand in more places than are worth cutting one by one.
fn sites(mesh: &Mesh, cuts: &Mesh) -> Option<Vec<Site>> {
    let mut sites: Vec<Site> = Vec::new();
    for body in split(cuts) {
        if let Some(bounds) = body.aabb() {
            let site = Site {
                bounds,
                bodies: body,
                near: Vec::new(),
            };
            take_in(&mut sites, site);
        }
    }
    if sites.len() > MOST_SITES {
        return None;
    }
    // Each round leaves fewer sites or is the last.
    loop {
        let reaching = reaching(mesh, &sites);
        let mut groups = Components::new(sites.len());
        for pair in reaching.windows(2).filter(|pair| pair[0].0 == pair[1].0) {
            groups.union(pair[0].1, pair[1].1);
        }
        let (labels, count) = groups.labels();
        if count == sites.len() {
            for (face, site) in reaching {
                sites[site as usize].near.push(face);
            }
            return Some(sites);
        }
        sites = gathered(sites, &labels, count);
    }
}

/// The sites of each label as one, and any two whose boxes then meet.
fn gathered(sites: Vec<Site>, labels: &[u32], count: usize) -> Vec<Site> {
    let mut groups: Vec<Option<Site>> = (0..count).map(|_| None).collect();
    for (site, label) in sites.into_iter().zip(labels) {
        let group = &mut groups[*label as usize];
        *group = Some(match group.take() {
            Some(one) => both(one, &site),
            None => site,
        });
    }
    let mut apart = Vec::new();
    for site in groups.into_iter().flatten() {
        take_in(&mut apart, site);
    }
    apart
}

/// Adds `site` to `sites`, as one with every one its box meets.
fn take_in(sites: &mut Vec<Site>, mut site: Site) {
    while let Some(met) = (sites.iter()).position(|other| meets(&around(other), &around(&site))) {
        site = both(sites.swap_remove(met), &site);
    }
    sites.push(site);
}

fn both(mut one: Site, other: &Site) -> Site {
    one.bounds = one.bounds.merged(&other.bounds);
    one.bodies.append(&other.bodies);
    one
}

/// The box a face near `site` reaches.
fn around(site: &Site) -> Aabb {
    site.bounds.loosened(CLEARANCE_MM)
}

/// Each face of `mesh` whose box meets a site's, with that site, in the faces' order.
fn reaching(mesh: &Mesh, sites: &[Site]) -> Vec<(u32, u32)> {
    let boxes: Vec<Aabb> = sites.iter().map(around).collect();
    (0..mesh.faces.len())
        .into_par_iter()
        .flat_map_iter(|face| {
            let bounds = mesh.face_aabb(face);
            (boxes.iter().enumerate())
                .filter(move |(_, site)| meets(&bounds, site))
                .map(move |(at, _)| (face as u32, at as u32))
        })
        .collect()
}

/// `mesh` with what each of `cuts` left in place of the faces it took, laid out as it was.
fn put_back(
    mesh: &Mesh,
    cavity: Option<&Range<usize>>,
    cuts: &[Cut],
) -> Result<(Mesh, Option<Range<usize>>), Whole> {
    let mut kept = vec![true; mesh.faces.len()];
    for face in cuts.iter().flat_map(|cut| &cut.instead_of) {
        // A rim that grew into another site's faces would put them back twice.
        if !std::mem::replace(&mut kept[*face as usize], false) {
            return Err(Whole::Seam);
        }
    }
    let count = mesh.faces.len();
    let inner = cavity.cloned().unwrap_or(count..count);
    let mut vertices = mesh.vertices.clone();
    let mut parts = [0..inner.start, inner.clone(), inner.end..count].map(|of| {
        let there = mesh.faces[of.clone()].iter().zip(&kept[of]);
        there
            .filter_map(|(face, kept)| kept.then_some(*face))
            .collect::<Vec<_>>()
    });
    let own = mesh.vertices.len() as u32;
    for cut in cuts {
        let offset = vertices.len() as u32 - own;
        let placed = |corner: u32| {
            if corner < own {
                corner
            } else {
                corner + offset
            }
        };
        for (part, added) in parts.iter_mut().zip(&cut.parts) {
            part.extend(added.iter().map(|face| face.map(placed)));
        }
        vertices.extend(&cut.added);
    }
    let start = parts[0].len();
    let cavity = cavity.map(|_| start..start + parts[1].len());
    Ok((packed(vertices, parts.concat()), cavity))
}

/// The mesh of `faces` on those of `vertices` they use, in their order.
fn packed(mut vertices: Vec<Vec3>, mut faces: Vec<[u32; 3]>) -> Mesh {
    let mut place = vec![u32::MAX; vertices.len()];
    for corner in faces.iter().flatten() {
        place[*corner as usize] = 0;
    }
    let mut next = 0;
    for at in 0..place.len() {
        if place[at] == 0 {
            vertices[next as usize] = vertices[at];
            place[at] = next;
            next += 1;
        }
    }
    vertices.truncate(next as usize);
    faces
        .par_iter_mut()
        .for_each(|face| *face = face.map(|corner| place[corner as usize]));
    Mesh::new(vertices, faces)
}

#[cfg(test)]
mod tests;
