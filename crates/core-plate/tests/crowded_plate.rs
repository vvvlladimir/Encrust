//! Models crowding one another: what has to hold is that the search for where they meet ends,
//! however many pairs ask for the same model at once.
use std::sync::mpsc;
use std::time::Duration;

use core_geometry::{Mesh, Scalar, Transform, Vec3, ball};
use core_plate::{Body, BodyKind, crossings};

/// Far past what the searches take, a few seconds.
const LONGEST: Duration = Duration::from_secs(120);
const BALLS: usize = 12;
/// A search may or may not run into itself; of this many one does, where any can.
const SEARCHES: usize = 12;

#[test]
fn a_crowd_of_models_touching_one_another_is_searched_to_the_end() {
    let (done, waiting) = mpsc::channel();
    std::thread::spawn(move || {
        let meshes: Vec<Mesh> = (0..BALLS)
            .map(|at| ball(Vec3::X * at as Scalar, 20.0, 64, 96))
            .collect();
        let bodies: Vec<Body<'_>> = (meshes.iter().enumerate())
            .map(|(owner, mesh)| Body {
                owner,
                kind: BodyKind::Model,
                mesh,
                bvh: None,
                transform: Transform::default(),
                key: None,
            })
            .collect();
        let met: Vec<usize> = (0..SEARCHES).map(|_| crossings(&bodies).len()).collect();
        done.send(met).expect("the test waits for it");
    });
    let met = waiting.recv_timeout(LONGEST).expect("the search ends");
    assert_eq!(
        met,
        [BALLS * (BALLS - 1) / 2; SEARCHES],
        "each ball of 20 mm, 1 mm on from the last, meets every other"
    );
}
