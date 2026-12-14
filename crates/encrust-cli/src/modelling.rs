//! The flags of the window's Combine, Text, Cut and Split, which `stage/modelled.rs` folds to
//! edits of the plate after placing and before hollowing (ADR 0312).

use std::path::PathBuf;

use core_edit::{Axis, CutLine, LineShape, PartsPrecision};
use core_geometry::{Plane, Scalar, Vec3};
use core_joint::{Drift, Joints};
use core_text::{LABEL_DEPTH_MM, LETTER_HEIGHT_MM};
use core_volume::PartSettings;

use crate::hollowing::point;
use crate::joint_args::{Joint, JointArgs};

/// How `--combine` joins the models.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum Op {
    Union,
    /// The first model less every other.
    Difference,
    Intersection,
}

impl From<Op> for core_edit::Op {
    fn from(op: Op) -> Self {
        match op {
            Op::Union => Self::Union,
            Op::Difference => Self::Difference,
            Op::Intersection => Self::Intersection,
        }
    }
}

/// Which halves `--cut` keeps.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Keep {
    #[default]
    Both,
    Lower,
    Upper,
}

impl From<Keep> for core_edit::Keep {
    fn from(keep: Keep) -> Self {
        match keep {
            Keep::Both => Self::Both,
            Keep::Lower => Self::Below,
            Keep::Upper => Self::Above,
        }
    }
}

/// The modelling half of the command line.
#[derive(Debug, Clone, Default, clap::Args)]
#[command(next_help_heading = "Modelling")]
#[command(group(
    clap::ArgGroup::new("cutting").multiple(false)
        .args(["cut", "cut_plane", "cut_loop", "cut_knife", "cut_through", "parts", "parts_loops"])
))]
#[command(group(clap::ArgGroup::new("pressed").args(["cut_knife", "cut_through"])))]
pub struct ModelArgs {
    /// Combine every model on the command line into one.
    #[arg(long, value_enum, value_name = "OP")]
    pub combine: Option<Op>,

    /// Write this text on the model, on the surface nearest --label-at.
    #[arg(long, value_name = "TEXT", requires = "label_at")]
    pub label: Option<String>,

    /// The point on the plate, millimetres, the label is written nearest to.
    #[arg(long, value_name = "X,Y,Z", value_parser = point, allow_hyphen_values = true,
          requires = "label")]
    pub label_at: Option<Vec3>,

    /// How tall the label's capitals stand, millimetres.
    #[arg(long, value_name = "MM", default_value_t = LETTER_HEIGHT_MM, requires = "label")]
    pub label_height: Scalar,

    /// How far the letters stand out of the surface, or into it, millimetres.
    #[arg(long, value_name = "MM", default_value_t = LABEL_DEPTH_MM, requires = "label")]
    pub label_depth: Scalar,

    /// Sink the letters into the surface rather than raise them out of it.
    #[arg(long, requires = "label")]
    pub label_sunk: bool,

    /// Bend every letter onto the surface under it rather than stand it flat.
    #[arg(long, requires = "label")]
    pub label_follow: bool,

    /// How far the line of text is turned about the surface's normal, degrees anticlockwise.
    #[arg(
        long,
        value_name = "DEG",
        default_value_t = 0.0,
        allow_hyphen_values = true,
        requires = "label"
    )]
    pub label_angle: Scalar,

    /// A font file to write the label in, in place of the bundled IBM Plex Sans.
    #[arg(long, value_name = "PATH", requires = "label")]
    pub label_font: Option<PathBuf>,

    /// Cut the model with a plane square to an axis or a direction, millimetres from the
    /// plate's origin along it: `z:10` is 10 mm over the plate, `1,0,1:10` leans 45° to X.
    #[arg(long, value_name = "AXIS|DX,DY,DZ:MM", value_parser = cut_at, allow_hyphen_values = true)]
    pub cut: Option<PlaneCut>,

    /// Cut the model with the plane through three points: "X,Y,Z X,Y,Z X,Y,Z", plate
    /// millimetres.
    #[arg(long, value_name = "POINTS", value_parser = three_points, allow_hyphen_values = true)]
    pub cut_plane: Option<PlaneCut>,

    /// Cut off what a closed loop of points on the model closes round, along the loop itself
    /// and capped: "X,Y,Z X,Y,Z …", plate millimetres, walked over the surface.
    #[arg(long, value_name = "POINTS", value_parser = points, allow_hyphen_values = true)]
    pub cut_loop: Option<Points>,

    /// Cut along an open line of points as a knife does, through the whole model along
    /// --cut-toward: "X,Y,Z X,Y,Z …", plate millimetres.
    #[arg(long, value_name = "POINTS", value_parser = points, allow_hyphen_values = true,
          requires = "cut_toward")]
    pub cut_knife: Option<Points>,

    /// Cut out what a closed loop of points marks, straight through the model along
    /// --cut-toward: "X,Y,Z X,Y,Z …", plate millimetres.
    #[arg(long, value_name = "POINTS", value_parser = points, allow_hyphen_values = true,
          requires = "cut_toward")]
    pub cut_through: Option<Points>,

    /// The way the line of --cut-knife or --cut-through is seen and pressed through.
    #[arg(long, value_name = "DX,DY,DZ", value_parser = point, allow_hyphen_values = true,
          requires = "pressed")]
    pub cut_toward: Option<Vec3>,

    /// Cut the model into the parts it paints into, each along a loop round where it joins the
    /// rest: low, the fewest parts, middle or high, the most.
    #[arg(long, value_name = "PRECISION", value_parser = precision)]
    pub parts: Option<PartsPrecision>,

    /// Cut the model into parts along the loops in a JSON list, given or in a file, in the
    /// order to cut them: each its rings, or {"rings", "joints"} with a joint of its own.
    #[arg(long, value_name = "PATH|JSON")]
    pub parts_loops: Option<String>,

    /// Write the loops --parts cuts along to FILE, in the form --parts-loops takes.
    #[arg(long, value_name = "FILE", requires = "parts")]
    pub parts_loops_out: Option<PathBuf>,

    /// Which halves of the cut are kept; across a line, upper is the part it cuts off.
    #[arg(long, value_enum, default_value_t = Keep::Both, requires = "cutting",
          conflicts_with_all = ["parts", "parts_loops"])]
    pub keep: Keep,

    /// Join the two halves of the cut, at the window's default sizes unless set below.
    #[arg(long, value_enum, requires = "cutting")]
    pub joint: Option<Joint>,

    #[command(flatten)]
    pub joint_sizes: JointArgs,

    /// Leave the halves standing as they were cut rather than lay each on its cut face.
    #[arg(long, requires = "cutting", conflicts_with_all = ["parts", "parts_loops"])]
    pub cut_upright: bool,

    /// Break each model into the bodies it is made of.
    #[arg(long, conflicts_with = "part_off")]
    pub split: bool,

    /// A piece holding less than this is a scrap, not a part of its own, cubic millimetres.
    #[arg(long, value_name = "MM3", default_value_t = PartSettings::default().smallest_mm3,
          requires = "split")]
    pub split_smallest: Scalar,

    /// Cut off the part of the model this point on the plate is on, flat where it narrows
    /// into the rest.
    #[arg(long, value_name = "X,Y,Z", value_parser = point, allow_hyphen_values = true)]
    pub part_off: Option<Vec3>,
}

impl ModelArgs {
    /// What joins the halves of a cut, on a resin whose offsets open a fit by `drift`.
    pub fn joints(&self, drift: Drift) -> Joints {
        self.joint_sizes.joints(self.joint, drift)
    }

    /// Whether anything is asked of the models.
    pub fn wanted(&self) -> bool {
        self.combine.is_some() || self.label.is_some() || self.splits()
    }

    /// The plane `--cut` or `--cut-plane` cuts across.
    pub fn plane_cut(&self) -> Option<PlaneCut> {
        self.cut.or(self.cut_plane)
    }

    /// Whether a model may come out as several pieces, each to be put down on its own.
    pub fn splits(&self) -> bool {
        self.plane_cut().is_some()
            || self.line().is_some()
            || self.parts.is_some()
            || self.parts_loops.is_some()
            || self.split
            || self.part_off.is_some()
    }

    /// The line `--cut-loop`, `--cut-knife` or `--cut-through` cuts along.
    pub fn line(&self) -> Option<CutLine> {
        let toward = self.cut_toward.unwrap_or(Vec3::NEG_Z);
        let (points, shape) = match (&self.cut_loop, &self.cut_knife, &self.cut_through) {
            (Some(points), _, _) => (points, LineShape::Loop),
            (_, Some(points), _) => (points, LineShape::Knife { toward }),
            (_, _, Some(points)) => (points, LineShape::Through { toward }),
            _ => return None,
        };
        Some(CutLine {
            points: points.0.clone(),
            shape,
        })
    }
}

/// A plane cut asked for: square to `normal`, `at_mm` from the plate's origin along it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaneCut {
    pub normal: Vec3,
    pub at_mm: Scalar,
}

/// A line of points on the plate, millimetres.
#[derive(Debug, Clone, PartialEq)]
pub struct Points(pub Vec<Vec3>);

/// Points apart by spaces, each `x,y,z`, millimetres.
pub fn points(text: &str) -> Result<Points, String> {
    text.split_whitespace()
        .map(point)
        .collect::<Result<_, _>>()
        .map(Points)
}

/// A precision of `--parts`, by its word.
pub fn precision(text: &str) -> Result<PartsPrecision, String> {
    PartsPrecision::named(text).ok_or_else(|| {
        let words: Vec<&str> = PartsPrecision::ALL.iter().map(|p| p.word()).collect();
        format!("a precision is {}, got {text:?}", words.join(", "))
    })
}

/// `axis:mm` or `dx,dy,dz:mm` as the direction a cut is square to and how far along it the
/// plane stands from the plate's origin.
fn cut_at(text: &str) -> Result<PlaneCut, String> {
    let (direction, at) = text.split_once(':').ok_or_else(|| {
        format!("a cut is AXIS:MM or DX,DY,DZ:MM, such as z:10 or 1,0,1:10, got {text:?}")
    })?;
    let direction = direction.trim();
    let normal = match direction.to_ascii_lowercase().as_str() {
        "x" => Axis::X.unit(),
        "y" => Axis::Y.unit(),
        "z" => Axis::Z.unit(),
        _ if direction.contains(',') => point(direction)?,
        other => {
            return Err(format!(
                "a cut is across x, y, z or DX,DY,DZ, got {other:?}"
            ));
        }
    };
    let at: Scalar = at.trim().parse().map_err(|error| format!("{error}"))?;
    let normal = (normal.try_normalize())
        .filter(|_| at.is_finite())
        .ok_or_else(|| format!("{text:?} names no plane"))?;
    Ok(PlaneCut { normal, at_mm: at })
}

/// Three points apart by spaces, each `x,y,z`, as the plane through them.
fn three_points(text: &str) -> Result<PlaneCut, String> {
    let Points(points) = points(text)?;
    let points: [Vec3; 3] = points
        .try_into()
        .map_err(|points: Vec<Vec3>| format!("a plane is three points, got {}", points.len()))?;
    let plane = Plane::through(points).ok_or("the three points lie on one line")?;
    Ok(PlaneCut {
        normal: plane.normal,
        at_mm: plane.offset_mm(),
    })
}
