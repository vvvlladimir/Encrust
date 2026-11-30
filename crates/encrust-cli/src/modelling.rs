//! The flags of the window's Combine, Text, Cut and Split, which `stage/modelled.rs` folds to
//! edits of the plate after placing and before hollowing (ADR 0312).

use std::path::PathBuf;

use core_edit::{Axis, CutLine, LineShape, PRECISION_WORDS};
use core_geometry::{Scalar, Vec3};
use core_joint::JointKind;
use core_text::{LABEL_DEPTH_MM, LETTER_HEIGHT_MM};
use core_volume::PartSettings;

use crate::hollowing::point;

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

/// What `--joint` joins the halves of a cut by.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum Joint {
    Dowels,
    Pins,
    Magnets,
    Key,
}

impl From<Joint> for JointKind {
    fn from(joint: Joint) -> Self {
        match joint {
            Joint::Dowels => Self::Dowels,
            Joint::Pins => Self::Pins,
            Joint::Magnets => Self::Magnets,
            Joint::Key => Self::Key,
        }
    }
}

/// The modelling half of the command line.
#[derive(Debug, Clone, Default, clap::Args)]
#[command(next_help_heading = "Modelling")]
#[command(group(
    clap::ArgGroup::new("cutting").multiple(false)
        .args(["cut", "cut_loop", "cut_knife", "cut_through", "parts"])
))]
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

    /// Cut the model with a plane square to an axis at a plate coordinate, millimetres:
    /// `z:10` is 10 mm over the plate.
    #[arg(long, value_name = "AXIS:MM", value_parser = cut_at, allow_hyphen_values = true)]
    pub cut: Option<(Axis, Scalar)>,

    /// Cut off what a closed loop of points on the model closes round, along the film
    /// spanned over it: "X,Y,Z X,Y,Z …", plate millimetres, walked over the surface.
    #[arg(long, value_name = "POINTS", value_parser = points, allow_hyphen_values = true)]
    pub cut_loop: Option<Points>,

    /// How far the loop's film domes into the part, as a share of its reach in from the loop;
    /// negative domes it into the rest.
    #[arg(
        long,
        value_name = "SHARE",
        default_value_t = 0.0,
        allow_hyphen_values = true,
        requires = "cut_loop"
    )]
    pub cut_bulge: Scalar,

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
    #[arg(long, value_name = "DX,DY,DZ", value_parser = point, allow_hyphen_values = true)]
    pub cut_toward: Option<Vec3>,

    /// Cut the model into the parts it paints into, each along a loop round where it joins the
    /// rest: low, middle, high, or a precision from 0, the fewest parts, to 1, the most.
    #[arg(long, value_name = "PRECISION", value_parser = precision)]
    pub parts: Option<Scalar>,

    /// Which halves of the cut are kept; across a line, upper is the part it cuts off.
    #[arg(long, value_enum, default_value_t = Keep::Both, requires = "cutting",
          conflicts_with = "parts")]
    pub keep: Keep,

    /// Join the two halves of the cut, at the window's default sizes unless set below; a key
    /// only across a plane.
    #[arg(long, value_enum, requires = "cutting")]
    pub joint: Option<Joint>,

    /// Pegs or magnets on each separate piece of the cut face.
    #[arg(long, value_name = "N", requires = "joint")]
    pub joint_count: Option<u32>,

    /// Gap a side between a peg, magnet or tongue and its socket, millimetres.
    #[arg(long, value_name = "MM", requires = "joint")]
    pub joint_clearance: Option<Scalar>,

    /// A peg's diameter and length, millimetres, in place of sizing it from the face.
    #[arg(long, value_name = "D:L", value_parser = pair, requires = "joint")]
    pub peg_size: Option<[Scalar; 2]>,

    /// A magnet's diameter and thickness, millimetres.
    #[arg(long, value_name = "D:T", value_parser = pair, requires = "joint")]
    pub magnet_size: Option<[Scalar; 2]>,

    /// The tongue's width and height, millimetres.
    #[arg(long, value_name = "W:H", value_parser = pair, requires = "joint")]
    pub key_size: Option<[Scalar; 2]>,

    /// Make every peg the same width, so the halves go together either way.
    #[arg(long, requires = "joint")]
    pub unkeyed: bool,

    /// Leave the halves standing as they were cut rather than lay each on its cut face.
    #[arg(long, requires = "cutting", conflicts_with = "parts")]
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
    /// Whether the models are cut into pieces, which then each stand on their own.
    pub fn makes_pieces(&self) -> bool {
        self.splits()
    }

    /// Whether anything is asked of the models.
    pub fn wanted(&self) -> bool {
        self.combine.is_some() || self.label.is_some() || self.splits()
    }

    /// Whether a model may come out as several pieces, each to be put down on its own.
    pub fn splits(&self) -> bool {
        self.cut.is_some()
            || self.line().is_some()
            || self.parts.is_some()
            || self.split
            || self.part_off.is_some()
    }

    /// The line `--cut-loop`, `--cut-knife` or `--cut-through` cuts along.
    pub fn line(&self) -> Option<CutLine> {
        let toward = self.cut_toward.unwrap_or(Vec3::NEG_Z);
        let (points, shape) = match (&self.cut_loop, &self.cut_knife, &self.cut_through) {
            (Some(points), _, _) => (
                points,
                LineShape::Loop {
                    bulge: self.cut_bulge,
                },
            ),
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

/// A line of points on the plate, millimetres.
#[derive(Debug, Clone, PartialEq)]
pub struct Points(pub Vec<Vec3>);

/// Points apart by spaces, each `x,y,z`, millimetres.
fn points(text: &str) -> Result<Points, String> {
    text.split_whitespace()
        .map(point)
        .collect::<Result<_, _>>()
        .map(Points)
}

/// A precision of `--parts`: a word or a number from 0 to 1.
pub fn precision(text: &str) -> Result<Scalar, String> {
    core_edit::precision_named(text).ok_or_else(|| {
        let words: Vec<&str> = PRECISION_WORDS.iter().map(|(word, _)| *word).collect();
        format!(
            "a precision is {} or a number from 0 to 1, got {text:?}",
            words.join(", ")
        )
    })
}

/// `a:b` as two sizes, millimetres, each above nought.
fn pair(text: &str) -> Result<[Scalar; 2], String> {
    let (a, b) = text
        .split_once(':')
        .ok_or_else(|| format!("two sizes are A:B, such as 4:6, got {text:?}"))?;
    let size = |part: &str| -> Result<Scalar, String> {
        let mm: Scalar = part.trim().parse().map_err(|error| format!("{error}"))?;
        (mm.is_finite() && mm > 0.0)
            .then_some(mm)
            .ok_or_else(|| format!("a size is above nought, got {part:?}"))
    };
    Ok([size(a)?, size(b)?])
}

impl ModelArgs {
    /// What the joint flags ask beyond `--joint`'s kind.
    pub fn joint_asked(&self) -> core_joint::JointAsked {
        core_joint::JointAsked {
            per_piece: self.joint_count,
            clearance_mm: self.joint_clearance,
            peg_mm: self.peg_size,
            magnet_mm: self.magnet_size,
            key_mm: self.key_size,
            unkeyed: self.unkeyed,
        }
    }
}

/// `axis:mm` as the axis of the plate a cut is square to and the coordinate it crosses at.
fn cut_at(text: &str) -> Result<(Axis, Scalar), String> {
    let (axis, at) = text
        .split_once(':')
        .ok_or_else(|| format!("a cut is AXIS:MM, such as z:10, got {text:?}"))?;
    let axis = match axis.trim().to_ascii_lowercase().as_str() {
        "x" => Axis::X,
        "y" => Axis::Y,
        "z" => Axis::Z,
        other => return Err(format!("a cut is across x, y or z, got {other:?}")),
    };
    let at: Scalar = at.trim().parse().map_err(|error| format!("{error}"))?;
    if !at.is_finite() {
        return Err(format!("{text:?} names no plane"));
    }
    Ok((axis, at))
}
