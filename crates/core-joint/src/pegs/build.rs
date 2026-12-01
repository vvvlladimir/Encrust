//! What fixings found room for add to the halves and take out of them.

use core_geometry::{Mesh, Vec3};

use super::Placed;
use crate::fixing::{CLEAR_MM, LOWER, SINK_MM, UPPER, WALL_MM};
use crate::join::{Dowel, Planned, Work};
use crate::settings::JointKind;
use crate::shapes;

/// The fixings of `placed` as they stand across the seam.
pub(super) fn bodies(placed: &[Placed], normal: Vec3) -> Mesh {
    let mut mesh = Mesh::default();
    for peg in placed {
        let (fixing, stand) = (&peg.fixing, peg.stand(normal));
        let length = fixing.length_mm;
        mesh.append(&match fixing.kind {
            JointKind::Pins | JointKind::Frustum => shapes::pin(stand, fixing, SINK_MM),
            JointKind::Ball => fixing.ball.ball(stand, peg.rise_mm),
            JointKind::Dowels | JointKind::Rod => {
                shapes::body(stand, fixing, length / 2.0, length / 2.0)
            }
            _ => shapes::body(stand, fixing, length, length),
        });
    }
    mesh
}

/// The pegs, sockets, pillars and loose dowels for what was placed.
pub(super) fn built(placed: &[Placed], normal: Vec3) -> Planned {
    let mut planned = Planned::default();
    for peg in placed {
        for (side, work) in [(LOWER, &mut planned.below), (UPPER, &mut planned.above)] {
            work_on(work, peg, (side, normal));
        }
        if peg.fixing.kind == JointKind::Dowels {
            planned.loose.push(Dowel {
                mesh: shapes::dowel(&peg.fixing),
                radius_mm: peg.fixing.radius_mm,
            });
        }
    }
    planned
}

fn work_on(work: &mut Work, peg: &Placed, (side, normal): (usize, Vec3)) {
    let (fixing, stand) = (&peg.fixing, peg.stand(normal));
    if let Some(length) = peg.pillars[side] {
        let into = if side == LOWER { -normal } else { normal };
        let radius = fixing.socket_radius() + WALL_MM;
        (work.pillars).append(&shapes::bar(peg.at, into, radius, length));
    }
    match (fixing.kind, side) {
        (JointKind::Pins | JointKind::Frustum, LOWER) => {
            let sink = SINK_MM + peg.rise_mm;
            work.pegs.append(&shapes::pin(stand, fixing, sink));
        }
        (JointKind::Ball, LOWER) => work.pegs.append(&fixing.ball.ball(stand, peg.rise_mm)),
        (JointKind::Ball, _) => {
            let cup = fixing.ball.cup(stand, fixing, peg.rise_mm, peg.out_mm);
            work.cups.push(cup);
        }
        _ => {
            let depth = fixing.socket_depth(side, fixing.length_mm, peg.rise_mm);
            let reach = (depth, CLEAR_MM + peg.rise_mm);
            let socket = shapes::socket(stand, fixing, reach, side == LOWER);
            work.sockets.append(&socket);
        }
    }
}
