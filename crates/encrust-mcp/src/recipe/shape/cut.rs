//! The cuts a job asks for — across a plane, along a line or into parts — and what joins
//! their sides, each field one or more flags and, for the window, one edit.

use core_edit::{CutLine, Drift, Edit, LineShape, ObjectId, PartCuts};
use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};

use super::Axis;
use super::joint::Joining;
use crate::recipe::{kebab, triple};

/// Which halves of a cut stay, as `--keep`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Keep {
    Both,
    Lower,
    Upper,
}

/// A plane cut square to an axis, as `--cut`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Cut {
    pub axis: Axis,
    /// The plate coordinate along the axis, mm.
    pub at_mm: f32,
    pub keep: Option<Keep>,
    #[serde(flatten)]
    pub joining: Box<Joining>,
    /// Leaves the halves standing as cut rather than each laid on its cut face.
    #[serde(default)]
    pub upright: bool,
}

/// What a line of points cuts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum LineKind {
    /// A closed loop round what comes off, cut along a smooth sheet spanned over it.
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
    /// The way a knife's or a cut through's line is seen and pressed; straight down where unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toward: Option<[f32; 3]>,
    /// `upper` keeps the part the line cuts off, `lower` the rest.
    pub keep: Option<Keep>,
    #[serde(flatten)]
    pub joining: Box<Joining>,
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
    pub joining: Box<Joining>,
}

impl Parts {
    /// The cut as an edit of `object` on a plate, as `--parts` makes it; none where a joint
    /// is asked and the resin's `drift` is not known yet.
    pub fn edit(&self, object: ObjectId, drift: Option<Drift>) -> Option<Edit> {
        let precision = match self.precision {
            Precision::Low => core_edit::PartsPrecision::Low,
            Precision::Middle => core_edit::PartsPrecision::Middle,
            Precision::High => core_edit::PartsPrecision::High,
        };
        Some(Edit::Parts {
            object,
            cuts: PartCuts::Found { precision },
            joints: self.joining.joints(drift)?,
            own_joints: Vec::new(),
        })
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
    /// The cut as an edit of `object` on a plate, as the command line's flags make it; none
    /// where a joint is asked and the resin's `drift` is not known yet.
    pub fn edit(&self, object: ObjectId, drift: Option<Drift>) -> Option<Edit> {
        let toward = self.toward.unwrap_or([0.0, 0.0, -1.0]).into();
        let shape = match self.line {
            LineKind::Loop => LineShape::Loop,
            LineKind::Knife => LineShape::Knife { toward },
            LineKind::Through => LineShape::Through { toward },
        };
        Some(Edit::CutAlong {
            object,
            line: CutLine {
                points: self.points_mm.iter().map(|point| (*point).into()).collect(),
                shape,
            },
            keep: kept(self.keep),
            joints: self.joining.joints(drift)?,
            lay_flat: !self.upright,
        })
    }

    pub(in crate::recipe) fn push_flags(&self, flags: &mut Vec<String>) {
        let points: Vec<String> = self.points_mm.iter().map(|point| triple(*point)).collect();
        flags.push(format!("--cut-{}={}", kebab(&self.line), points.join(" ")));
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
    /// left upright, as `--cut` does (ADR 0456); none where a joint is asked and the resin's
    /// `drift` is not known yet.
    pub fn edit(&self, object: ObjectId, drift: Option<Drift>) -> Option<Edit> {
        Some(Edit::Cut {
            object,
            axis: self.axis.into(),
            at_mm: self.at_mm,
            keep: kept(self.keep),
            joints: self.joining.joints(drift)?,
            lay_flat: !self.upright,
        })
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
