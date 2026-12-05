//! Where `Edit::Parts` cuts: along the loops a painting into parts finds, or along those given.

use core_engine::project::PartsPrecision;
use core_geometry::CutLine;
use serde::{Deserialize, Serialize};

/// The loops an object is cut into parts along.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PartCuts {
    /// Found by painting the object into parts at `precision`.
    Found { precision: PartsPrecision },
    /// Given, in the order to cut them, plate mm: each a loop cut along its first ring, any
    /// after it kept from a project that tried them in turn (ADR 0478).
    Drawn { loops: Vec<Vec<CutLine>> },
}
