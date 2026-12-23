//! Printer hardware descriptions, material exposure settings, support shapes and named
//! tool settings, stored as TOML.

mod auto;
mod catalogue;
mod compensation;
mod error;
mod exchange;
mod exposure;
mod foreign;
mod front_edge;
mod limits;
mod material;
mod mirror;
mod own_ids;
mod plate_inset;
mod preset;
mod printer;
pub mod ranges;
mod rebase;
mod standard;
mod stated;
mod store;
mod strict;
mod support;

pub use auto::{AUTO_SIZES, AutoProfile};
pub use catalogue::{
    Catalogue, Entry, Kind, PROFILE_DIR_VAR, Source, Unreadable, is_valid_id, user_dir,
};
pub use compensation::{Compensation, layer_time_between, shrink_pct_between};
pub use error::ProfileError;
pub use exchange::{check_import_file, unique_id};
pub use exposure::{
    ASSUMED_PENETRATION_DEPTH_MM, exposure_for_mm, penetration_depth_or_assumed_mm,
};
pub use foreign::ForeignResin;
pub use front_edge::FrontEdge;
pub use limits::{Limit, LimitBreach, PrinterLimits, SecondStageLimits, Stray};
pub use material::{
    Buffer, EdgeSmoothing, LayerPeel, MaterialProfile, PriceUnit, PrintFault, PrinterTuning,
    ResinDetails, Rests, SecondStage, WaitMode, Waits,
};
pub use mirror::Mirror;
pub use own_ids::{Renamed, own_id};
pub use plate_inset::PlateInset;
pub use preset::Preset;
pub use printer::{
    AnycubicExtension, BuildVolume, Connection, Display, Firmware, NetworkMachine, OutputFormat,
    PhotonRevision, PrinterProfile, PwszExtension,
};
pub use rebase::rebase;
pub use standard::{STANDARD_PRINTER, machine_named};
pub use stated::{
    stated_bottom_rests, stated_distance_mm, stated_pwm, stated_rests, stated_rests_by_block,
    stated_speed_mm_min, stated_wait_s,
};
pub use store::{DirStore, KeptProfile, ProfileStore};
pub use support::{
    BottomSegment, BracePattern, BraceZone, Bracing, BracingPreset, Branching, ContactShape, Grid,
    IslandSpacing, MIN_CONTACT_SPACING_MM, MIN_DENSITY, MiddleSegment, PlatformShape, Raft,
    RaftShape, RaftStyle, STOCK_SUPPORT, SmallPillar, SupportProfile, TipSegment, TopSegment,
};
