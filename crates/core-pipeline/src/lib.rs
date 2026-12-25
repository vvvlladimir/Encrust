//! The stage every front end shares: a cut stack rasterised into a file, and files read or
//! rewritten. Orienting and supporting belong to the front end; see `docs/architecture.md`.

mod convert;
mod cut_for;
mod error;
mod fold;
mod format;
mod new_file;
mod panel;
mod read;
mod write;

pub use convert::{Converted, Converting, convert, convert_to};
pub use cut_for::cut_for;
pub use error::PipelineError;
pub use fold::{Folded, Tolerance, fold_group};
pub use format::{
    AnycubicFlavour, AnycubicVersion, CbddlpFlavour, CtbVersion, CxdlpVersion, PwszFlavour,
    RoundedExposure, Sl1Flavour, SlicedFormat,
};
pub use new_file::{NewFile, replace_file, replace_with, written_through};
pub use panel::{FileLayout, PanelOverrides, file_layout, raster_settings};
pub use read::{Opened, SLICED_EXTENSIONS, open, open_file, reads_sliced_file};
pub use write::{
    MEASURE_LEAST_HELD, Observer, Writing, Written, measure, refuse_blank, write, write_aside,
    write_to,
};
