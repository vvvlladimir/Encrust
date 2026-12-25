use std::path::Path;

use core_analysis::Measured;
use core_format::{LayerSink, PrintJob, ReadWriteSeek, SlicedFileWriter};
use core_raster::RasterSettings;
use core_slicer::{SliceError, Sliced, Source, Windows};
use format_anycubic::{AnycubicWriter, PhotonsWriter, PwszWriter};
use format_chitu::{CbddlpWriter, CtbWriter, FdgWriter, PhzWriter};
use format_creality::{
    CxdlpV4Writer, CxdlpVersion, CxdlpWriter, CxlineWriter, LayerCodec, PairedRowRuns,
    SevenBitRowRuns, SixBitRowRuns, WholeImageRuns,
};
use format_ctb_encrypted::CtbEncryptedWriter;
use format_cws::CwsWriter;
use format_gcode_zip::GcodeZipWriter;
use format_goo::{Goo5Writer, GooWriter};
use format_sl1::Sl1Writer;
use format_svgx::SvgxWriter;
use rayon::prelude::*;

use crate::error::PipelineError;
use crate::fold::{Tolerance, fold_group, fold_rasterised, rasterise_group};
use crate::format::SlicedFormat;
use crate::new_file::NewFile;
use crate::panel::file_panel;

/// Layers a thread a measured group holds: enough that one slow layer does not idle the rest.
const MEASURE_GROUP_PER_THREAD: usize = 4;

/// The fewest layers a measurement holds: one group folds while the next is drawn.
pub const MEASURE_LEAST_HELD: usize = 2;

/// What a front end wants to hear about a run while it is happening.
///
/// Every method has a default, so a caller that wants none of it passes `&mut ()`.
pub trait Observer {
    /// One window of the stack, as it comes off the slicer and before it is written.
    fn window(&mut self, _sliced: &Sliced) {}

    /// `done` layers of `total` have reached the file.
    fn layers(&mut self, _done: usize, _total: usize) {}

    /// Asked between two groups of layers. True stops the run and leaves no file behind.
    fn cancelled(&self) -> bool {
        false
    }
}

impl Observer for () {}

/// One run from a cut stack to a sliced file, wherever that file is being written.
pub struct Writing<'a> {
    pub format: SlicedFormat,
    /// What the file is called, without its directory or its extension, which is what an
    /// `.sl1` gives its layer entries.
    pub name: &'a str,
    /// Everything the file carries but the masks.
    pub job: &'a PrintJob,
    /// What stands on the plate, in plate coordinates, cut window by window as the file
    /// is written; see `docs/decisions/0068-the-window-holds-no-stack.md`.
    pub source: &'a dyn Source,
    pub windows: &'a Windows,
    pub settings: &'a RasterSettings,
    /// Layers rasterised at once. Peak memory is this many masks (ADR 0010).
    pub window: usize,
    /// What the stack folds into: how many bottom layers, and whether islands come out.
    pub fold: Measured,
}

/// What one written file came to.
#[derive(Debug, Clone)]
pub struct Written {
    pub layers: usize,
    pub clipped_layers: usize,
    /// Furthest any layer reached past the edge of the panel, pixels.
    pub max_overflow_px: f32,
    /// What the written masks cure, which is what the resin volume is taken from.
    pub measured: Measured,
}

/// Cuts, rasterises and writes the whole stack into `sink`, a window at a time. `None` means the
/// observer cancelled and `sink` holds a half file; [`write()`] discards it on disk.
pub fn write_to(
    request: &Writing<'_>,
    sink: &mut dyn ReadWriteSeek,
    observer: &mut dyn Observer,
) -> Result<Option<Written>, PipelineError> {
    let written = write_unjudged(request, sink, observer)?;
    if let Some(written) = &written {
        refuse_blank(&written.measured)?;
    }
    Ok(written)
}

/// Refuses a stack that cures nothing: a file of blank layers looks printable and is not.
pub fn refuse_blank(measured: &Measured) -> Result<(), PipelineError> {
    if measured.volume_mm3() > 0.0 {
        Ok(())
    } else {
        Err(PipelineError::Blank)
    }
}

fn write_unjudged(
    request: &Writing<'_>,
    sink: &mut dyn ReadWriteSeek,
    observer: &mut dyn Observer,
) -> Result<Option<Written>, PipelineError> {
    let destination = Destination {
        format: request.format,
        name: request.name,
        job: request.job,
    };
    destination.write(sink, &mut Cut(request), observer)
}

/// Where a stack is written: the container, what the file is called and its header.
pub(crate) struct Destination<'a> {
    pub format: SlicedFormat,
    pub name: &'a str,
    pub job: &'a PrintJob,
}

/// What hands a writer's sink its layers, in print order: a plate cut as it goes, or a file
/// read back.
pub(crate) trait Feed {
    type Done;

    fn feed<S: LayerSink>(
        &mut self,
        sink: &mut S,
        observer: &mut dyn Observer,
    ) -> Result<Option<Self::Done>, PipelineError>;

    /// The resin the fed stack came to, which closes the file.
    fn volume_mm3(done: &Self::Done) -> f32;
}

impl Destination<'_> {
    /// Writes the container `format` names, fed by `feed`.
    pub(crate) fn write<F: Feed>(
        &self,
        sink: &mut dyn ReadWriteSeek,
        feed: &mut F,
        observer: &mut dyn Observer,
    ) -> Result<Option<F::Done>, PipelineError> {
        match self.format {
            SlicedFormat::Goo | SlicedFormat::Prz => self.with(&GooWriter, sink, feed, observer),
            SlicedFormat::Goo5 => self.with(&Goo5Writer, sink, feed, observer),
            SlicedFormat::Ctb(version) => self.with(&CtbWriter::new(version), sink, feed, observer),
            SlicedFormat::CtbEncrypted => self.with(&CtbEncryptedWriter, sink, feed, observer),
            SlicedFormat::Cbddlp(flavour) => {
                self.with(&CbddlpWriter::new(flavour), sink, feed, observer)
            }
            SlicedFormat::Anycubic(flavour, version) => {
                self.with(&AnycubicWriter::new(flavour, version), sink, feed, observer)
            }

            // The layers of an `.sl1` are named after the file they sit in, which is the one
            // thing a writer is not handed; see docs/formats/sl1.md.
            SlicedFormat::Sl1(flavour) => self.with(
                &Sl1Writer::new(flavour, self.name.to_owned()),
                sink,
                feed,
                observer,
            ),
            SlicedFormat::GcodeZip | SlicedFormat::Crmaslice => {
                self.with(&GcodeZipWriter, sink, feed, observer)
            }
            SlicedFormat::Cxdlp(CxdlpVersion::V3) => self.with(&CxdlpWriter, sink, feed, observer),
            SlicedFormat::Cxdlp(CxdlpVersion::V4) => self.cxdlp_v4(sink, feed, observer),
            SlicedFormat::Svgx => self.with(&SvgxWriter, sink, feed, observer),
            SlicedFormat::Cws => self.with(&CwsWriter, sink, feed, observer),
            SlicedFormat::Fdg => self.with(&FdgWriter, sink, feed, observer),
            SlicedFormat::Photons => self.with(&PhotonsWriter, sink, feed, observer),
            SlicedFormat::Phz => self.with(&PhzWriter, sink, feed, observer),
            SlicedFormat::Cxline => self.with(&CxlineWriter, sink, feed, observer),
            SlicedFormat::Pwsz(flavour) => {
                self.with(&PwszWriter::new(flavour), sink, feed, observer)
            }
        }
    }

    /// Writes a `.cxdlpv4` in the layer codec its machine reads.
    fn cxdlp_v4<F: Feed>(
        &self,
        sink: &mut dyn ReadWriteSeek,
        feed: &mut F,
        observer: &mut dyn Observer,
    ) -> Result<Option<F::Done>, PipelineError> {
        match LayerCodec::of_machine(self.job.printer.machine_name()) {
            LayerCodec::WholeImage => self.with(
                &CxdlpV4Writer::<WholeImageRuns>::default(),
                sink,
                feed,
                observer,
            ),
            LayerCodec::PairedRows => self.with(
                &CxdlpV4Writer::<PairedRowRuns>::default(),
                sink,
                feed,
                observer,
            ),
            LayerCodec::SixBitRows => self.with(
                &CxdlpV4Writer::<SixBitRowRuns>::default(),
                sink,
                feed,
                observer,
            ),
            LayerCodec::SevenBitRows => self.with(
                &CxdlpV4Writer::<SevenBitRowRuns>::default(),
                sink,
                feed,
                observer,
            ),
        }
    }

    /// Writes one format's file, from its header to its last layer.
    fn with<'w, W, F>(
        &self,
        writer: &W,
        file: &'w mut dyn ReadWriteSeek,
        feed: &mut F,
        observer: &mut dyn Observer,
    ) -> Result<Option<F::Done>, PipelineError>
    where
        W: SlicedFileWriter + 'w,
        F: Feed,
    {
        let mut sink = writer.begin(self.job, file)?;
        let Some(done) = feed.feed(&mut sink, observer)? else {
            return Ok(None);
        };
        sink.finish(F::volume_mm3(&done))?;
        Ok(Some(done))
    }
}

/// A plate cut, rasterised and folded a window at a time as it is fed.
struct Cut<'a, 'b>(&'a Writing<'b>);

impl Feed for Cut<'_, '_> {
    type Done = Written;

    fn feed<S: LayerSink>(
        &mut self,
        sink: &mut S,
        observer: &mut dyn Observer,
    ) -> Result<Option<Written>, PipelineError> {
        stream_layers(sink, self.0, observer)
    }

    fn volume_mm3(done: &Written) -> f32 {
        done.measured.volume_mm3()
    }
}

/// The same into a file at `path`. A run that fails or is cancelled leaves whatever stood
/// there: a file stopped half way through the stack would still look printable.
pub fn write(
    request: &Writing<'_>,
    path: &Path,
    observer: &mut dyn Observer,
) -> Result<Option<Written>, PipelineError> {
    write_aside(request, path, observer)?
        .map(|(written, file)| {
            refuse_blank(&written.measured)?;
            keep(file, path).map(|()| written)
        })
        .transpose()
}

/// The same with the file left aside, for a caller that judges what was written before it
/// takes the place of what stands at `path`; [`refuse_blank`] is that caller's to ask.
pub fn write_aside(
    request: &Writing<'_>,
    path: &Path,
    observer: &mut dyn Observer,
) -> Result<Option<(Written, NewFile)>, PipelineError> {
    let mut file = new_file(path)?;
    let written = write_unjudged(request, file.sink(), observer)?;
    Ok(written.map(|written| (written, file)))
}

/// A file for `path`, written aside until it is [kept](keep).
pub(crate) fn new_file(path: &Path) -> Result<NewFile, PipelineError> {
    NewFile::beside(path).map_err(|source| cannot_create(path, source))
}

pub(crate) fn keep(file: NewFile, path: &Path) -> Result<(), PipelineError> {
    file.keep().map_err(|source| cannot_create(path, source))
}

fn cannot_create(path: &Path, source: std::io::Error) -> PipelineError {
    PipelineError::Create {
        path: path.to_owned(),
        source,
    }
}

/// Why a stack is cut no further: an error, so that no window above is cut for nothing.
enum Halt {
    Cancelled,
    Failed(PipelineError),
}

impl From<PipelineError> for Halt {
    fn from(error: PipelineError) -> Self {
        Self::Failed(error)
    }
}

impl From<SliceError> for Halt {
    fn from(error: SliceError) -> Self {
        Self::Failed(error.into())
    }
}

/// Whether the whole stack was `cut`, or the observer cancelled it on the way.
fn reached_the_top(cut: Result<(), Halt>) -> Result<bool, PipelineError> {
    match cut {
        Ok(()) => Ok(true),
        Err(Halt::Cancelled) => Ok(false),
        Err(Halt::Failed(error)) => Err(error),
    }
}

/// Measures what the stack cures without writing it anywhere, so a preview can say what
/// the print takes. As in `write`, no stack is ever held whole: at most `held` layers are,
/// and never fewer than [`MEASURE_LEAST_HELD`].
pub fn measure(
    source: &dyn Source,
    windows: &Windows,
    settings: &RasterSettings,
    tolerance: &Tolerance,
    mut fold: Measured,
    held: usize,
    observer: &mut dyn Observer,
) -> Result<Option<Measured>, PipelineError> {
    let group = (rayon::current_num_threads().max(1) * MEASURE_GROUP_PER_THREAD)
        .min(held / MEASURE_LEAST_HELD)
        .max(1);
    let plan = windows.plan();
    let mut waiting = Vec::new();
    let mut next = fold.layer_count();

    let cut = windows.stream(source, |sliced: &Sliced| -> Result<(), Halt> {
        observer.window(sliced);
        for layers in sliced.layers.chunks(group) {
            if observer.cancelled() {
                return Err(Halt::Cancelled);
            }
            // The serial fold of one group runs while the next is rasterised.
            let folding = std::mem::take(&mut waiting);
            let (rasterised, _) = rayon::join(
                || rasterise_group(layers, next, settings, tolerance),
                || fold_rasterised(folding, plan, &mut fold),
            );
            waiting = rasterised?;
            next += layers.len();
        }
        Ok(())
    });
    if !reached_the_top(cut)? {
        return Ok(None);
    }
    fold_rasterised(waiting, plan, &mut fold);
    Ok(Some(fold.finish()))
}

/// Cuts, rasterises and pushes the stack a window at a time, in order.
fn stream_layers<S: LayerSink>(
    sink: &mut S,
    request: &Writing<'_>,
    observer: &mut dyn Observer,
) -> Result<Option<Written>, PipelineError> {
    let windows = request.windows;
    let total = windows.layer_count();
    let tolerance = Tolerance::of(&request.job.material);
    let settings = file_panel(request.settings, &request.job.printer, request.format);
    let mut written = Written {
        layers: 0,
        clipped_layers: 0,
        max_overflow_px: 0.0,
        measured: request.fold.clone(),
    };

    let cut = windows.stream(request.source, |sliced: &Sliced| -> Result<(), Halt> {
        observer.window(sliced);
        for layers in sliced.layers.chunks(request.window.max(1)) {
            if observer.cancelled() {
                return Err(Halt::Cancelled);
            }
            let folded = fold_group(
                layers,
                &settings,
                windows.plan(),
                &tolerance,
                &mut written.measured,
            )?;
            let encoded: Vec<_> = folded
                .par_iter()
                .map(|layer| (S::encode(&layer.written()), layer.overflow_px))
                .collect();

            for (layer, overflow_px) in encoded {
                sink.push(layer).map_err(PipelineError::from)?;
                written.layers += 1;
                if overflow_px > 0.0 {
                    written.clipped_layers += 1;
                    written.max_overflow_px = written.max_overflow_px.max(overflow_px);
                }
            }
            observer.layers(written.measured.layer_count(), total);
        }
        Ok(())
    });

    Ok(reached_the_top(cut)?.then_some(written))
}
