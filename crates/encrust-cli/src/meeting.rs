//! Which models of a staged plate meet another, said once before the plate is cut
//! (ADR 0392).

use anyhow::Result;
use core_engine::Model;
use core_geometry::Transform;
use core_plate::{Body, BodyKind, Known, crossings_until};

use crate::exit::Cancelled;
use crate::pipeline::Watch;
use crate::stage::Part;

/// Notes in each of `parts` the others it meets; `owners` names the part each of `models`,
/// a model, a piece or a plug, is of. Fails with [`Cancelled`] once a stop is asked for.
pub fn mark(parts: &mut [Part], models: &[Model], owners: &[usize], watch: &Watch) -> Result<()> {
    let bodies: Vec<Body<'_>> = models
        .iter()
        .zip(owners)
        .flat_map(|(model, &owner)| bodies_of(model, owner))
        .collect();
    let stop = watch.stop;
    let (found, _) =
        crossings_until(&bodies, &Known::default(), &|| stop.requested()).map_err(|_| Cancelled)?;
    let met: Vec<[usize; 2]> = found.iter().map(|meeting| meeting.owners).collect();
    for &[one, other] in &met {
        let (one_input, other_input) = (parts[one].input.clone(), parts[other].input.clone());
        parts[one].meets.push(other_input);
        parts[other].meets.push(one_input);
    }
    if watch.talk && !met.is_empty() {
        println!("Plate");
        for [one, other] in met {
            let (one, other) = (parts[one].input.display(), parts[other].input.display());
            println!("  meeting        {one} and {other}");
        }
        println!();
    }
    Ok(())
}

/// `model` and the supports standing under it, as bodies of `owner`.
fn bodies_of(model: &Model, owner: usize) -> impl Iterator<Item = Body<'_>> {
    let itself = Body {
        owner,
        kind: BodyKind::Model,
        mesh: &model.mesh,
        bvh: None,
        transform: model.transform,
        key: None,
    };
    let supports = model.support_meshes().map(move |mesh| Body {
        owner,
        kind: BodyKind::Supports,
        mesh,
        bvh: None,
        transform: Transform::default(),
        key: None,
    });
    std::iter::once(itself).chain(supports)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exit::{Stop, is_cancelled};

    #[test]
    fn a_stop_ends_the_search_for_models_that_meet() {
        let stop = Stop::default();
        assert!(mark(&mut [], &[], &[], &Watch::quiet(&stop)).is_ok());
        stop.request();
        let error = mark(&mut [], &[], &[], &Watch::quiet(&stop)).expect_err("stopped");
        assert!(is_cancelled(&error), "{error:#}");
    }
}
