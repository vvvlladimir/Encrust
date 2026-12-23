//! The cuts a job asks for — across a plane, along a line or into parts — and what joins
//! their sides, each field one or more flags and, for the window, one edit.

use core_edit::{CutLine, Drift, Edit, LineShape, ObjectId, PartCuts, Plane, Vec3};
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

/// A plane cut, as `--cut` or `--cut-plane`: square to `axis` or to `normal` at `at_mm`, or
/// through the three points of `through_mm`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Cut {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub axis: Option<Axis>,
    /// A direction the plane is square to in place of an axis, any length; the upper half is
    /// on the side it points to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normal: Option<[f32; 3]>,
    /// How far the plane stands from the plate's origin along the axis or normal, mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_mm: Option<f32>,
    /// Three plate points the plane passes through, mm, in place of the three fields above.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub through_mm: Option<[[f32; 3]; 3]>,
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
    /// A closed loop round what comes off, cut along the loop itself.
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

impl From<Precision> for core_edit::PartsPrecision {
    fn from(precision: Precision) -> Self {
        match precision {
            Precision::Low => Self::Low,
            Precision::Middle => Self::Middle,
            Precision::High => Self::High,
        }
    }
}

/// A loop a model is cut into parts along, as one of `--parts-loops`; one of the check's
/// `models[].parts_cut.loops` is taken as it stands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PartLoop {
    /// The loop's points on the model, plate mm, walked over its surface.
    pub points_mm: Vec<[f32; 3]>,
    /// What joins this seam alone, its `joint_at_mm` the fixings put by hand, in place of the
    /// joint every seam takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_joint: Option<Box<Joining>>,
}

/// A model cut into parts, as `--parts` or `--parts-loops` and the joint flags: painted at
/// `precision`, middle where unset, or along `loops` given in the order to cut them, not both.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Parts {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub precision: Option<Precision>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub loops: Vec<PartLoop>,
    #[serde(flatten)]
    pub joining: Box<Joining>,
}

impl Parts {
    /// The cut as an edit of `object` on a plate, as the flags make it; none where a joint
    /// is asked and the resin's `drift` is not known yet, or the flags are refused.
    pub fn edit(&self, object: ObjectId, drift: Option<Drift>) -> Option<Edit> {
        if self.refused() {
            return None;
        }
        let cuts = if self.loops.is_empty() {
            let precision = self.precision.unwrap_or(Precision::Middle).into();
            PartCuts::Found { precision }
        } else {
            let ring = |looped: &PartLoop| CutLine {
                points: looped
                    .points_mm
                    .iter()
                    .map(|point| (*point).into())
                    .collect(),
                shape: LineShape::Loop,
            };
            PartCuts::Drawn {
                loops: self.loops.iter().map(|looped| vec![ring(looped)]).collect(),
            }
        };
        let own_joints = (self.loops.iter())
            .map(|looped| match &looped.own_joint {
                Some(own) => own.joints(drift).map(Some),
                None => Some(None),
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Edit::Parts {
            object,
            cuts,
            joints: self.joining.joints(drift)?,
            own_joints,
        })
    }

    pub(in crate::recipe) fn push_flags(&self, flags: &mut Vec<String>) {
        if self.loops.is_empty() || self.precision.is_some() {
            let precision = self.precision.unwrap_or(Precision::Middle);
            flags.push(format!("--parts={}", kebab(&precision)));
        }
        if !self.loops.is_empty() {
            flags.push(format!("--parts-loops={}", self.loops_json()));
        }
        self.joining.push_flags(flags);
    }

    /// Both a precision and loops, or fixings placed by hand for every seam: the command line
    /// refuses either, so the edit is left to it to say why.
    fn refused(&self) -> bool {
        (self.precision.is_some() && !self.loops.is_empty()) || !self.joining.joint_at_mm.is_empty()
    }

    /// `loops` as `--parts-loops` takes them, each own joint's fit left to the resin the run
    /// is on.
    fn loops_json(&self) -> serde_json::Value {
        let looped = self.loops.iter().map(|looped| {
            let rings = serde_json::json!([looped.points_mm]);
            match looped
                .own_joint
                .as_ref()
                .and_then(|own| own.joints(Some(Drift::default())))
            {
                Some(joints) => serde_json::json!({ "rings": rings, "joints": joints }),
                None => rings,
            }
        });
        serde_json::Value::Array(looped.collect())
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
    fn toward(&self) -> [f32; 3] {
        self.toward.unwrap_or([0.0, 0.0, -1.0])
    }

    /// The cut as an edit of `object` on a plate, as the command line's flags make it; none
    /// where a joint is asked and the resin's `drift` is not known yet.
    pub fn edit(&self, object: ObjectId, drift: Option<Drift>) -> Option<Edit> {
        let toward = self.toward().into();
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
        if matches!(self.line, LineKind::Knife | LineKind::Through) {
            flags.push(format!("--cut-toward={}", triple(self.toward())));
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
    /// The cut as an edit of `object`, laid flat unless upright (ADR 0456); none for a joint
    /// while `drift` is unknown, or a plane the command line refuses.
    pub fn edit(&self, object: ObjectId, drift: Option<Drift>) -> Option<Edit> {
        let plane = self.plane()?;
        Some(Edit::Cut {
            object,
            normal: plane.normal,
            at_mm: plane.offset_mm(),
            keep: kept(self.keep),
            joints: self.joining.joints(drift)?,
            lay_flat: !self.upright,
        })
    }

    /// Refuses fields that do not name one plane.
    pub(in crate::recipe) fn check(&self) -> anyhow::Result<()> {
        let sided = self.axis.is_some() != self.normal.is_some() && self.at_mm.is_some();
        let named = match self.through_mm {
            Some(_) => self.axis.is_none() && self.normal.is_none() && self.at_mm.is_none(),
            None => sided,
        };
        anyhow::ensure!(
            named,
            "a cut takes `axis` or `normal`, one of them, with `at_mm`, or `through_mm` alone"
        );
        Ok(())
    }

    /// The plane asked for; none for points on one line, or for fields that do not name one
    /// plane, which the command line refuses and says why.
    fn plane(&self) -> Option<Plane> {
        match (self.through_mm, self.axis, self.normal, self.at_mm) {
            (Some(points), None, None, None) => Plane::through(points.map(Vec3::from)),
            (None, Some(axis), None, Some(at_mm)) => {
                Plane::at(core_edit::Axis::from(axis).unit(), at_mm)
            }
            (None, None, Some(normal), Some(at_mm)) => Plane::at(normal.into(), at_mm),
            _ => None,
        }
    }

    pub(in crate::recipe) fn push_flags(&self, flags: &mut Vec<String>) {
        let at = self
            .at_mm
            .map(|at_mm| format!(":{at_mm}"))
            .unwrap_or_default();
        let mut directions: Vec<String> = (self.axis.map(|axis| kebab(&axis)))
            .into_iter()
            .chain(self.normal.map(triple))
            .collect();
        // A position with no direction, or no plane at all, still goes for the CLI to refuse.
        if directions.is_empty() && (self.at_mm.is_some() || self.through_mm.is_none()) {
            directions.push(String::new());
        }
        for direction in directions {
            flags.push(format!("--cut={direction}{at}"));
        }
        if let Some(points) = self.through_mm {
            let points: Vec<String> = points.map(triple).into();
            flags.push(format!("--cut-plane={}", points.join(" ")));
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

#[cfg(test)]
mod tests;
