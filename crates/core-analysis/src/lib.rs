//! Reading the stack as it is written: what each layer cures, how hard it pulls on the
//! film as the plate lifts it, and where a print is likely to fail.

mod carry;
mod contact;
mod cups;
mod layer;
mod neck;
mod pull;
mod stack;

pub use carry::{
    CURED_N_PER_MM3, Footing, GREEN_MODULUS_MPA, Load, SHIFT_LIMIT_MM, Spring, Tip, TipLoads,
};
pub use contact::{MIN_ISLAND_MM2, island_runs, islands, standing_on};
pub use cups::{CUP_LIMIT_N, MIN_CUP_MM2, MIN_CUP_MM3};
pub use layer::{Cured, LayerMeasure, Piece, Stretch, cure, erase, measure};
pub use neck::{MOST_NECK_HOLDS, NECK_LIMIT_MPA, holds_for_lever, tip_holds_n};
pub use pull::{
    PEEL_LIMIT_N, PULL_N_PER_MM2, PULL_N_PER_MM3, disc_pull_n, equivalent_disc_mm, pull_n,
};
pub use stack::{MIN_THIN_RUN_MM, Measured, Peak, Risk, RiskKind, THIN_MM, starts_in_mid_air};
