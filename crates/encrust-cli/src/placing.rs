//! The window's Position moves the other placing flags leave out: a mirror, a move by a
//! distance, copies, a mirrored copy and a grid, each an edit `stage/placed.rs` makes (ADR 0459,
//! 0489).

use core_edit::Axis;
use core_geometry::Vec3;

use crate::hollowing::point;

/// Mirror, move and copies of one model.
#[derive(Debug, Clone, Default, clap::Args)]
pub struct PlacingArgs {
    /// Mirror the model across this axis of its own, where its middle stays.
    #[arg(long, value_enum, value_name = "AXIS")]
    pub mirror: Option<MirrorAxis>,

    /// Move the model by this much once placed, millimetres along X, Y and Z.
    #[arg(long = "move", value_name = "X,Y,Z", value_parser = point, allow_hyphen_values = true)]
    pub move_by: Option<Vec3>,

    /// Print this many more of the model, each a copy of it as prepared; --arrange spreads
    /// them over the plate.
    #[arg(long, value_name = "N")]
    pub copies: Option<u32>,

    /// Lay a copy of the model beside it, mirrored across this axis of its own, on the free
    /// room nearest, as the window's mirrored copy.
    #[arg(long, value_enum, value_name = "AXIS")]
    pub mirror_copy: Option<MirrorAxis>,

    /// Lay the model out as a grid of this many columns and rows, it in the first cell, as the
    /// window's Array.
    #[arg(long, value_name = "COLUMNSxROWS", value_parser = grid)]
    pub array: Option<(usize, usize)>,
}

impl PlacingArgs {
    /// Whether a flag makes more of the model than the one: copies, a mirrored copy or a grid.
    pub fn copies_it(&self) -> bool {
        self.copies.is_some() || self.mirror_copy.is_some() || self.array.is_some()
    }
}

/// `COLUMNSxROWS`, each at least one.
fn grid(text: &str) -> Result<(usize, usize), String> {
    let (columns, rows) = (text.split_once(['x', 'X']))
        .ok_or_else(|| format!("{text} is not COLUMNSxROWS, such as 3x2"))?;
    let count = |part: &str| match part.trim().parse::<usize>() {
        Ok(count) if count > 0 => Ok(count),
        _ => Err(format!("{part} in {text} is not a count of one or more")),
    };
    Ok((count(columns)?, count(rows)?))
}

/// An axis `--mirror` turns a model across.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum MirrorAxis {
    X,
    Y,
    Z,
}

impl From<MirrorAxis> for Axis {
    fn from(axis: MirrorAxis) -> Self {
        match axis {
            MirrorAxis::X => Self::X,
            MirrorAxis::Y => Self::Y,
            MirrorAxis::Z => Self::Z,
        }
    }
}
