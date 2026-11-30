//! The cuts a job asks for — across a plane, along a line or into parts — and what joins
//! their sides, each field one or more flags and, for the window, one edit.

use core_edit::{CutLine, Edit, JointAsked, JointKind, Joints, LineShape, ObjectId, PartCuts};
use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};

use super::Axis;
use crate::recipe::{kebab, triple};

/// Which halves of a cut stay, as `--keep`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Keep {
    Both,
    Lower,
    Upper,
}

/// What joins the halves of a cut, as `--joint`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Joint {
    Dowels,
    Pins,
    Magnets,
    Key,
}

/// What joins the two sides of a cut, as `--joint` and its flags.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Joining {
    /// A key only across a plane.
    pub joint: Option<Joint>,
    /// Pegs or magnets on each separate piece of the cut face.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint_count: Option<u32>,
    /// Gap a side between a peg, magnet or tongue and its socket, mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clearance_mm: Option<f32>,
    /// A peg's diameter and length, mm, in place of sizing it from the face.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peg_mm: Option<[f32; 2]>,
    /// A magnet's diameter and thickness, mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magnet_mm: Option<[f32; 2]>,
    /// The tongue's width and height, mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_mm: Option<[f32; 2]>,
    /// Every peg the same width, so the halves go together either way.
    #[serde(default)]
    pub unkeyed: bool,
}

impl Joining {
    fn joints(&self) -> Joints {
        let kind = self.joint.map(|joint| match joint {
            Joint::Dowels => JointKind::Dowels,
            Joint::Pins => JointKind::Pins,
            Joint::Magnets => JointKind::Magnets,
            Joint::Key => JointKind::Key,
        });
        let asked = JointAsked {
            per_piece: self.joint_count,
            clearance_mm: self.clearance_mm,
            peg_mm: self.peg_mm,
            magnet_mm: self.magnet_mm,
            key_mm: self.key_mm,
            unkeyed: self.unkeyed,
        };
        Joints::asked(kind, &asked)
    }

    fn push_flags(&self, flags: &mut Vec<String>) {
        let Some(joint) = self.joint else {
            return;
        };
        flags.push(format!("--joint={}", kebab(&joint)));
        if let Some(count) = self.joint_count {
            flags.push(format!("--joint-count={count}"));
        }
        if let Some(mm) = self.clearance_mm {
            flags.push(format!("--joint-clearance={mm}"));
        }
        for (flag, sizes) in [
            ("--peg-size", self.peg_mm),
            ("--magnet-size", self.magnet_mm),
            ("--key-size", self.key_mm),
        ] {
            if let Some([a, b]) = sizes {
                flags.push(format!("{flag}={a}:{b}"));
            }
        }
        if self.unkeyed {
            flags.push("--unkeyed".into());
        }
    }
}

/// A plane cut square to an axis, as `--cut`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Cut {
    pub axis: Axis,
    /// The plate coordinate along the axis, mm.
    pub at_mm: f32,
    pub keep: Option<Keep>,
    #[serde(flatten)]
    pub joining: Joining,
    /// Leaves the halves standing as cut rather than each laid on its cut face.
    #[serde(default)]
    pub upright: bool,
}

/// What a line of points cuts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum LineKind {
    /// A closed loop round what comes off, cut along the film spanned over it.
    Loop,
    /// An open line, cut through the whole model along `toward` as a knife does.
    Knife,
    /// A closed loop pressed through the whole model along `toward`.
    Through,
}

/// A cut along a line of plate points, as `--cut-loop`, `--cut-knife` or `--cut-through`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CutAlong {
    pub line: LineKind,
    /// The points on the model, mm; a loop's are walked over its surface.
    pub points_mm: Vec<[f32; 3]>,
    /// How far a loop's film domes into the part, a share of its reach in; negative into the rest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bulge: Option<f32>,
    /// The way a knife's or a cut through's line is seen and pressed; straight down where unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toward: Option<[f32; 3]>,
    /// `upper` keeps the part the line cuts off, `lower` the rest.
    pub keep: Option<Keep>,
    #[serde(flatten)]
    pub joining: Joining,
    /// Leaves both sides standing as cut rather than each laid on its seam.
    #[serde(default)]
    pub upright: bool,
}

/// How many parts a model is cut into: low the fewest, high the most.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Precision {
    Low,
    Middle,
    High,
}

/// A model cut into the parts it paints into, as `--parts` and the joint flags.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Parts {
    pub precision: Precision,
    #[serde(flatten)]
    pub joining: Joining,
}

impl Parts {
    /// The cut as an edit of `object` on a plate, as `--parts` makes it.
    pub fn edit(&self, object: ObjectId) -> Edit {
        let precision = core_edit::precision_named(&kebab(&self.precision)).unwrap_or(0.5);
        Edit::Parts {
            object,
            cuts: PartCuts::Found { precision },
            joints: self.joining.joints(),
            own_joints: Vec::new(),
        }
    }

    pub(in crate::recipe) fn push_flags(&self, flags: &mut Vec<String>) {
        flags.push(format!("--parts={}", kebab(&self.precision)));
        self.joining.push_flags(flags);
    }
}

/// What `keep` keeps of a cut: both sides where unset.
fn kept(keep: Option<Keep>) -> core_edit::Keep {
    match keep {
        None | Some(Keep::Both) => core_edit::Keep::Both,
        Some(Keep::Lower) => core_edit::Keep::Below,
        Some(Keep::Upper) => core_edit::Keep::Above,
    }
}

impl CutAlong {
    /// The cut as an edit of `object` on a plate, as the command line's flags make it.
    pub fn edit(&self, object: ObjectId) -> Edit {
        let toward = self.toward.unwrap_or([0.0, 0.0, -1.0]).into();
        let shape = match self.line {
            LineKind::Loop => LineShape::Loop {
                bulge: self.bulge.unwrap_or(0.0),
            },
            LineKind::Knife => LineShape::Knife { toward },
            LineKind::Through => LineShape::Through { toward },
        };
        Edit::CutAlong {
            object,
            line: CutLine {
                points: self.points_mm.iter().map(|point| (*point).into()).collect(),
                shape,
            },
            keep: kept(self.keep),
            joints: self.joining.joints(),
            lay_flat: !self.upright,
        }
    }

    pub(in crate::recipe) fn push_flags(&self, flags: &mut Vec<String>) {
        let points: Vec<String> = self.points_mm.iter().map(|point| triple(*point)).collect();
        flags.push(format!("--cut-{}={}", kebab(&self.line), points.join(" ")));
        if let (LineKind::Loop, Some(bulge)) = (self.line, self.bulge) {
            flags.push(format!("--cut-bulge={bulge}"));
        }
        if let (LineKind::Knife | LineKind::Through, Some(toward)) = (self.line, self.toward) {
            flags.push(format!("--cut-toward={}", triple(toward)));
        }
        if let Some(keep) = self.keep {
            flags.push(format!("--keep={}", kebab(&keep)));
        }
        if self.upright {
            flags.push("--cut-upright".into());
        }
        self.joining.push_flags(flags);
    }
}

impl Cut {
    /// The cut as an edit of `object` on a plate, its halves laid on their cut faces unless
    /// left upright, as `--cut` does (ADR 0456).
    pub fn edit(&self, object: ObjectId) -> Edit {
        Edit::Cut {
            object,
            axis: self.axis.into(),
            at_mm: self.at_mm,
            keep: kept(self.keep),
            joints: self.joining.joints(),
            lay_flat: !self.upright,
        }
    }

    pub(in crate::recipe) fn push_flags(&self, flags: &mut Vec<String>) {
        flags.push(format!("--cut={}:{}", kebab(&self.axis), self.at_mm));
        if let Some(keep) = self.keep {
            flags.push(format!("--keep={}", kebab(&keep)));
        }
        if self.upright {
            flags.push("--cut-upright".into());
        }
        self.joining.push_flags(flags);
    }
}
