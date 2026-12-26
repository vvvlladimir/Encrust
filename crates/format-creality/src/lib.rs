//! The Creality `.cxdlp` container, at the two revisions its machines read, and the `.cxline`
//! beside it. Layouts are in `docs/formats/creality.md` and `cxline.md`.

mod cxline;
mod family;
#[cfg(test)]
mod fixtures;
mod v3;
mod v4;

pub use cxline::{CxlineReader, CxlineSink, CxlineWriter, OpenCxline, cxline_model_code};
pub use family::{CxdlpVersion, model_code};
pub use v3::{
    CxdlpReader, CxdlpSink, CxdlpWriter, EncodedLayer, OpenCxdlp, decode, stated_exposures_s,
};
pub use v4::{
    CxdlpV4Reader, CxdlpV4Sink, CxdlpV4Writer, LayerCodec, LayerCodecKind, OpenCxdlpV4,
    PairedRowRuns, SevenBitRowRuns, SixBitRowRuns, WholeImageRuns,
};
