use core_geometry::{Scalar, Vec3};

use super::{Drift, JointKind, Joints, Profile};

/// What a front end asks of a joint beyond its kind, each absent one left at the default.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct JointAsked {
    /// Pegs, magnets or rods on each separate piece of the cut face.
    pub per_piece: Option<u32>,
    /// Gap a side between what goes in and what it goes into, mm.
    pub clearance_mm: Option<Scalar>,
    /// Socket depth past what goes into it, mm, where spare glue goes.
    pub glue_mm: Option<Scalar>,
    /// A peg's diameter and length, mm, in place of sizing it from the face.
    pub peg_mm: Option<[Scalar; 2]>,
    /// The outline of pegs.
    pub profile: Option<Profile>,
    /// A frustum's taper, a dovetail's flank or a ball's swing, degrees.
    pub angle_deg: Option<Scalar>,
    /// How far a peg's outline or a dovetail is turned, degrees.
    pub rotation_deg: Option<Scalar>,
    /// A magnet's diameter and thickness, mm.
    pub magnet_mm: Option<[Scalar; 2]>,
    /// A rod's diameter, mm.
    pub rod_mm: Option<Scalar>,
    /// How far a rod goes into each half, mm.
    pub rod_depth_mm: Option<Scalar>,
    /// The tongue's width and height, mm.
    pub key_mm: Option<[Scalar; 2]>,
    /// A dovetail's width and depth, mm.
    pub dovetail_mm: Option<[Scalar; 2]>,
    /// A ball's diameter, mm.
    pub ball_mm: Option<Scalar>,
    /// How much of a ball's height its cup holds, percent.
    pub grip_pct: Option<Scalar>,
    /// Every peg the same width, so the halves go together either way.
    pub unkeyed: bool,
    /// The upper half carries what goes into the lower.
    pub flipped: bool,
    /// Where each fixing stands, in place of spreading them over the face.
    pub at: Vec<Vec3>,
    /// How far the resin's own offsets open a fit.
    pub drift: Drift,
}

fn set<T: Copy>(asked: Option<T>, held: &mut [&mut T]) {
    if let Some(value) = asked {
        for held in held {
            **held = value;
        }
    }
}

impl Joints {
    /// A joint of `kind` sized as `asked`, the window's defaults for the rest.
    pub fn asked(kind: Option<JointKind>, asked: &JointAsked) -> Self {
        let mut joints = Self {
            kind,
            flipped: asked.flipped,
            at: asked.at.clone(),
            drift: asked.drift,
            ..Self::default()
        };
        set(asked.glue_mm, &mut [&mut joints.glue_mm]);
        joints.set_pegs(asked);
        joints.set_sizes(asked);
        for held in joints.clearances() {
            set(asked.clearance_mm, &mut [held]);
        }
        set(
            asked.angle_deg,
            &mut [
                &mut joints.frustum.taper_deg,
                &mut joints.dovetail.flank_deg,
                &mut joints.ball.swing_deg,
            ],
        );
        joints
    }

    fn set_pegs(&mut self, asked: &JointAsked) {
        for pegs in [&mut self.pegs, &mut self.frustum.pegs] {
            set(asked.per_piece, &mut [&mut pegs.per_piece]);
            set(asked.profile, &mut [&mut pegs.profile]);
            set(asked.rotation_deg, &mut [&mut pegs.rotation_deg]);
            if let Some([diameter_mm, length_mm]) = asked.peg_mm {
                (pegs.diameter_mm, pegs.length_mm) = (diameter_mm, length_mm);
                pegs.auto_size = false;
            }
            pegs.keyed &= !asked.unkeyed;
        }
    }

    fn set_sizes(&mut self, asked: &JointAsked) {
        let (magnets, rod) = (&mut self.magnets, &mut self.rod);
        set(
            asked.per_piece,
            &mut [&mut magnets.per_piece, &mut rod.per_piece],
        );
        if let Some([diameter_mm, thickness_mm]) = asked.magnet_mm {
            (magnets.diameter_mm, magnets.thickness_mm) = (diameter_mm, thickness_mm);
        }
        set(asked.rod_mm, &mut [&mut rod.diameter_mm]);
        set(asked.rod_depth_mm, &mut [&mut rod.depth_mm]);
        if let Some([width_mm, height_mm]) = asked.key_mm {
            (self.key.width_mm, self.key.height_mm) = (width_mm, height_mm);
        }
        if let Some([width_mm, depth_mm]) = asked.dovetail_mm {
            (self.dovetail.width_mm, self.dovetail.depth_mm) = (width_mm, depth_mm);
        }
        set(asked.rotation_deg, &mut [&mut self.dovetail.direction_deg]);
        set(asked.ball_mm, &mut [&mut self.ball.diameter_mm]);
        set(asked.grip_pct, &mut [&mut self.ball.grip_pct]);
    }

    fn clearances(&mut self) -> [&mut Scalar; 7] {
        [
            &mut self.pegs.clearance_mm,
            &mut self.frustum.pegs.clearance_mm,
            &mut self.magnets.clearance_mm,
            &mut self.rod.clearance_mm,
            &mut self.key.clearance_mm,
            &mut self.dovetail.clearance_mm,
            &mut self.ball.clearance_mm,
        ]
    }
}
