//! The flags that set a joint, for a cut and for a fit gauge of it (ADR 0459, 0475).

use core_geometry::Scalar;
use core_joint::{Drift, JointAsked, JointKind, Joints};

use crate::modelling::{Points, points};

/// What `--joint` joins the halves of a cut by.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum Joint {
    /// Sockets in both halves and loose dowels printed beside them.
    Dowels,
    /// Pins on one half, sockets in the other.
    Pins,
    /// Pins that narrow to their tips, so the halves find their own place.
    Frustum,
    /// A socket in each half for every disc magnet.
    Magnets,
    /// A hole in each half for a length of metal rod.
    Rod,
    /// A tongue round the cut face and a groove for it.
    Key,
    /// A rail across a flat cut that the other half slides along.
    Dovetail,
    /// A ball and a cup it turns in.
    Ball,
}

impl From<Joint> for JointKind {
    fn from(joint: Joint) -> Self {
        match joint {
            Joint::Dowels => Self::Dowels,
            Joint::Pins => Self::Pins,
            Joint::Frustum => Self::Frustum,
            Joint::Magnets => Self::Magnets,
            Joint::Rod => Self::Rod,
            Joint::Key => Self::Key,
            Joint::Dovetail => Self::Dovetail,
            Joint::Ball => Self::Ball,
        }
    }
}

/// The outline `--joint-profile` gives a peg.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum Profile {
    Round,
    /// Round with one side cut flat.
    D,
    #[value(alias = "hex")]
    Hexagon,
    Square,
    Triangle,
}

impl From<Profile> for core_joint::Profile {
    fn from(profile: Profile) -> Self {
        match profile {
            Profile::Round => Self::Round,
            Profile::D => Self::D,
            Profile::Hexagon => Self::Hexagon,
            Profile::Square => Self::Square,
            Profile::Triangle => Self::Triangle,
        }
    }
}

/// How a joint is set beyond its kind, each at the window's default unless given.
#[derive(Debug, Clone, Default, clap::Args)]
pub struct JointArgs {
    /// Pegs, magnets or rods on each separate piece of the cut face.
    #[arg(long, value_name = "N", requires = "joint")]
    pub joint_count: Option<u32>,

    /// Gap a side between what goes in and what it goes into, millimetres. A resin whose
    /// tolerance compensation is off takes its hole and outer offsets off this.
    #[arg(long, value_name = "MM", requires = "joint")]
    pub joint_clearance: Option<Scalar>,

    /// Socket depth past what goes into it, where spare glue goes, millimetres.
    #[arg(long, value_name = "MM", requires = "joint")]
    pub joint_glue: Option<Scalar>,

    /// Stand pins, cones, a key, a dovetail or a ball on the upper half in place of the lower.
    #[arg(long, requires = "joint")]
    pub joint_flip: bool,

    /// The outline of pins, dowels and cones; all but the round one keep a single peg from
    /// turning.
    #[arg(long, value_enum, value_name = "PROFILE", requires = "joint")]
    pub joint_profile: Option<Profile>,

    /// How far the profile, or a dovetail from the long way of the face, is turned, degrees.
    #[arg(
        long,
        value_name = "DEG",
        allow_hyphen_values = true,
        requires = "joint"
    )]
    pub joint_rotation: Option<Scalar>,

    /// How far a cone's sides lean in, a dovetail's flanks lean out, or a half leans over on
    /// its ball, degrees.
    #[arg(long, value_name = "DEG", requires = "joint")]
    pub joint_angle: Option<Scalar>,

    /// Where each fixing stands, "X,Y,Z X,Y,Z …", plate millimetres, set down on the cut, in
    /// place of spreading them over the face.
    #[arg(long, value_name = "POINTS", value_parser = points, allow_hyphen_values = true,
          requires = "joint")]
    pub joint_at: Option<Points>,

    /// A peg's diameter and length, or a cone's and its height, millimetres, in place of
    /// sizing it from the face.
    #[arg(long, value_name = "D:L", value_parser = pair, requires = "joint")]
    pub peg_size: Option<[Scalar; 2]>,

    /// A magnet's diameter and thickness, millimetres: 5:2 or 5x2.
    #[arg(long, visible_alias = "magnet", value_name = "D:T", value_parser = pair,
          requires = "joint")]
    pub magnet_size: Option<[Scalar; 2]>,

    /// A metal rod's diameter, millimetres.
    #[arg(long, value_name = "MM", requires = "joint")]
    pub joint_rod: Option<Scalar>,

    /// How far a metal rod goes into each half, millimetres.
    #[arg(long, value_name = "MM", requires = "joint")]
    pub rod_depth: Option<Scalar>,

    /// The tongue's width and height, millimetres.
    #[arg(long, value_name = "W:H", value_parser = pair, requires = "joint")]
    pub key_size: Option<[Scalar; 2]>,

    /// A dovetail's width at the cut and depth, millimetres.
    #[arg(long, value_name = "W:D", value_parser = pair, requires = "joint")]
    pub dovetail_size: Option<[Scalar; 2]>,

    /// A ball's diameter, millimetres.
    #[arg(long, value_name = "MM", requires = "joint")]
    pub ball_size: Option<Scalar>,

    /// How much of a ball's height its cup holds, percent.
    #[arg(long, value_name = "PCT", requires = "joint")]
    pub ball_grip: Option<Scalar>,

    /// Make every peg the same width, so the halves go together either way.
    #[arg(long, requires = "joint")]
    pub unkeyed: bool,
}

impl JointArgs {
    /// A joint of `kind` set by the flags, on a resin whose offsets open a fit by `drift`.
    pub fn joints(&self, kind: Option<Joint>, drift: Drift) -> Joints {
        let asked = JointAsked {
            per_piece: self.joint_count,
            clearance_mm: self.joint_clearance,
            glue_mm: self.joint_glue,
            peg_mm: self.peg_size,
            profile: self.joint_profile.map(core_joint::Profile::from),
            angle_deg: self.joint_angle,
            rotation_deg: self.joint_rotation,
            magnet_mm: self.magnet_size,
            rod_mm: self.joint_rod,
            rod_depth_mm: self.rod_depth,
            key_mm: self.key_size,
            dovetail_mm: self.dovetail_size,
            ball_mm: self.ball_size,
            grip_pct: self.ball_grip,
            unkeyed: self.unkeyed,
            flipped: self.joint_flip,
            at: (self.joint_at.as_ref()).map_or_else(Vec::new, |at| at.0.clone()),
            drift,
        };
        Joints::asked(kind.map(JointKind::from), &asked)
    }
}

/// How far `resin` opens a fit drawn for it.
pub fn drift_of(resin: &printer_profiles::MaterialProfile) -> Drift {
    Drift {
        hole_mm: resin.compensation.hole_drift_mm(),
        fit_mm: resin.compensation.fit_drift_mm(),
    }
}

/// `a:b` or `axb` as two sizes, millimetres, each above nought.
fn pair(text: &str) -> Result<[Scalar; 2], String> {
    let (a, b) = text
        .split_once([':', 'x', '×'])
        .ok_or_else(|| format!("two sizes are A:B, such as 4:6 or 4x6, got {text:?}"))?;
    let size = |part: &str| -> Result<Scalar, String> {
        let mm: Scalar = part.trim().parse().map_err(|error| format!("{error}"))?;
        (mm.is_finite() && mm > 0.0)
            .then_some(mm)
            .ok_or_else(|| format!("a size is above nought, got {part:?}"))
    };
    Ok([size(a)?, size(b)?])
}
