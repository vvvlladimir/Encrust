//! What joins the sides of a cut, each field one flag and, for the window, one size of a joint.

use core_edit::{Drift, JointAsked, JointKind, Joints};
use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};

use crate::recipe::{kebab, triple};

/// What joins the halves of a cut, as `--joint`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Joint {
    /// Sockets in both halves and loose dowels printed beside them: both faces stay flat.
    Dowels,
    /// Pins on the lower half into sockets in the upper.
    Pins,
    /// Pins that narrow to their tips: the halves find their own place.
    Frustum,
    /// A socket in each half for every disc magnet.
    Magnets,
    /// A hole in each half for a metal rod: the strongest for a thin limb. The report's
    /// `joint.rods_mm` says how long to cut each rod.
    Rod,
    /// A tongue round the cut face into a groove, for hollow walls too thin for a peg.
    Key,
    /// A rail across a flat cut that the other half slides along.
    Dovetail,
    /// A ball in a cup it turns in. An ordinary resin cracks as it goes in: tell the user it
    /// takes a tough one.
    Ball,
}

/// The outline a peg has down its axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Profile {
    Round,
    /// Round with one side cut flat.
    D,
    Hexagon,
    Square,
    Triangle,
}

/// What joins the two sides of a cut, as `--joint` and its flags.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Joining {
    pub joint: Option<Joint>,
    /// Pegs, magnets or rods on each separate piece of the cut face.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint_count: Option<u32>,
    /// Gap a side between what goes in and what it goes into, mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clearance_mm: Option<f32>,
    /// Socket depth past what goes into it, where spare glue goes, mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint_glue_mm: Option<f32>,
    /// Stands pins, cones, a key, a dovetail or a ball on the upper half in place of the lower.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub joint_flip: bool,
    /// The outline of pins, dowels and cones; all but the round one keep a single peg from
    /// turning.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint_profile: Option<Profile>,
    /// How far the profile, or a dovetail from the long way of the face, is turned, degrees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint_rotation_deg: Option<f32>,
    /// How far a cone's sides lean in, a dovetail's flanks lean out, or a half leans over on
    /// its ball, degrees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint_angle_deg: Option<f32>,
    /// Where each fixing stands, plate mm, set down on the cut, in place of spreading them.
    /// The report's `joint.spots` says which fit and why the others do not. Not with parts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub joint_at_mm: Vec<[f32; 3]>,
    /// A peg's diameter and length, or a cone's and its height, mm, in place of sizing it from
    /// the face.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peg_mm: Option<[f32; 2]>,
    /// A magnet's diameter and thickness, mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magnet_mm: Option<[f32; 2]>,
    /// A metal rod's diameter, mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rod_mm: Option<f32>,
    /// How far a metal rod goes into each half, mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rod_depth_mm: Option<f32>,
    /// The tongue's width and height, mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_mm: Option<[f32; 2]>,
    /// A dovetail's width at the cut and depth, mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dovetail_mm: Option<[f32; 2]>,
    /// A ball's diameter, mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ball_mm: Option<f32>,
    /// How much of a ball's height its cup holds, percent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ball_grip_pct: Option<f32>,
    /// Every peg the same width, so the halves go together either way.
    #[serde(default)]
    pub unkeyed: bool,
}

impl Joining {
    /// The joint on a resin whose offsets open a fit by `drift`; none where one is asked and
    /// that is not known yet.
    pub(super) fn joints(&self, drift: Option<Drift>) -> Option<Joints> {
        let Some(joint) = self.joint else {
            return Some(Joints::default());
        };
        let kind = match joint {
            Joint::Dowels => JointKind::Dowels,
            Joint::Pins => JointKind::Pins,
            Joint::Frustum => JointKind::Frustum,
            Joint::Magnets => JointKind::Magnets,
            Joint::Rod => JointKind::Rod,
            Joint::Key => JointKind::Key,
            Joint::Dovetail => JointKind::Dovetail,
            Joint::Ball => JointKind::Ball,
        };
        let profile = self.joint_profile.map(|profile| match profile {
            Profile::Round => core_edit::Profile::Round,
            Profile::D => core_edit::Profile::D,
            Profile::Hexagon => core_edit::Profile::Hexagon,
            Profile::Square => core_edit::Profile::Square,
            Profile::Triangle => core_edit::Profile::Triangle,
        });
        let asked = JointAsked {
            per_piece: self.joint_count,
            clearance_mm: self.clearance_mm,
            glue_mm: self.joint_glue_mm,
            peg_mm: self.peg_mm,
            profile,
            angle_deg: self.joint_angle_deg,
            rotation_deg: self.joint_rotation_deg,
            magnet_mm: self.magnet_mm,
            rod_mm: self.rod_mm,
            rod_depth_mm: self.rod_depth_mm,
            key_mm: self.key_mm,
            dovetail_mm: self.dovetail_mm,
            ball_mm: self.ball_mm,
            grip_pct: self.ball_grip_pct,
            unkeyed: self.unkeyed,
            flipped: self.joint_flip,
            at: self.joint_at_mm.iter().map(|at| (*at).into()).collect(),
            drift: drift?,
        };
        Some(Joints::asked(Some(kind), &asked))
    }

    /// The flags that ask the same of the command line.
    pub(crate) fn push_flags(&self, flags: &mut Vec<String>) {
        let Some(joint) = self.joint else {
            return;
        };
        flags.push(format!("--joint={}", kebab(&joint)));
        if let Some(count) = self.joint_count {
            flags.push(format!("--joint-count={count}"));
        }
        if let Some(profile) = self.joint_profile {
            flags.push(format!("--joint-profile={}", kebab(&profile)));
        }
        for (flag, number) in [
            ("--joint-clearance", self.clearance_mm),
            ("--joint-glue", self.joint_glue_mm),
            ("--joint-rotation", self.joint_rotation_deg),
            ("--joint-angle", self.joint_angle_deg),
            ("--joint-rod", self.rod_mm),
            ("--rod-depth", self.rod_depth_mm),
            ("--ball-size", self.ball_mm),
            ("--ball-grip", self.ball_grip_pct),
        ] {
            if let Some(number) = number {
                flags.push(format!("{flag}={number}"));
            }
        }
        for (flag, sizes) in [
            ("--peg-size", self.peg_mm),
            ("--magnet-size", self.magnet_mm),
            ("--key-size", self.key_mm),
            ("--dovetail-size", self.dovetail_mm),
        ] {
            if let Some([a, b]) = sizes {
                flags.push(format!("{flag}={a}:{b}"));
            }
        }
        if !self.joint_at_mm.is_empty() {
            let at: Vec<String> = self.joint_at_mm.iter().map(|at| triple(*at)).collect();
            flags.push(format!("--joint-at={}", at.join(" ")));
        }
        for (flag, on) in [
            ("--joint-flip", self.joint_flip),
            ("--unkeyed", self.unkeyed),
        ] {
            if on {
                flags.push(flag.into());
            }
        }
    }
}
