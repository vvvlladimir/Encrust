//! A browser's file dialogs and downloads: what a dialog picks waits in [`arrived`] for the next
//! frame, and a finished file goes to the user by [`ready::offer`].

use std::cell::RefCell;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{Blob, FileList, HtmlInputElement};

use crate::files::{Arrived, Wanted, filters_by_extension, together};
use crate::i18n::tr;
use crate::job::{Outcome, Progress, SliceRequest, run_into};
use crate::ready::Slot;
use crate::web::{navigator, opfs, ready};

thread_local! {
    static ARRIVED: RefCell<Vec<Arrived>> = const { RefCell::new(Vec::new()) };
}

#[wasm_bindgen(module = "/src/web/thread.js")]
extern "C" {
    #[wasm_bindgen(js_name = sweepStored)]
    fn sweep_stored(prefix: &str) -> js_sys::Promise;
}

/// Opens the browser's file dialog. A model may come with its materials and textures, so
/// several files may be picked for one.
pub fn pick(wanted: Wanted) {
    if let Err(error) = open_input(wanted) {
        arrive(Arrived::Failed(tr!(
            "web-cannot-open-dialog",
            error = opfs::failed(error).to_string()
        )));
    }
}

pub fn arrived() -> Vec<Arrived> {
    ARRIVED.with(|arrived| std::mem::take(&mut *arrived.borrow_mut()))
}

/// Hands `bytes` to the user as a file called `name`, from any thread.
pub fn download(name: &str, bytes: &[u8]) -> Result<(), JsValue> {
    // A copy out of the shared memory: a `Blob` refuses a view into a shared buffer.
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    ready::offer(name, &Blob::new_with_u8_array_sequence(&parts)?, None);
    Ok(())
}

/// Hands the sliced file in private storage to the user under `name`, as the disk holds it.
async fn hand_over_stored(name: &str, slot: Slot) -> std::io::Result<()> {
    let file: Blob = opfs::read(&slot.entry()).await?.into();
    ready::offer(name, &file, Some(slot));
    Ok(())
}

/// A place in private storage and the file open there, or none where the browser keeps none.
async fn stored() -> Option<(Slot, opfs::StoredFile)> {
    let slot = Slot::take()?;
    let file = opfs::StoredFile::create(&slot.entry()).await.ok()?;
    Some((slot, file))
}

/// What the entries of files written to be sent begin with.
const TO_SEND: &str = "to-send-";

/// The entry a file under `network::temporary_path` is kept in: its folder's name and its own.
fn entry_to_send(path: &Path) -> String {
    let folder = path.parent().and_then(Path::file_name).unwrap_or_default();
    let name = path.file_name().unwrap_or_default();
    format!(
        "{TO_SEND}{}-{}",
        folder.to_string_lossy(),
        name.to_string_lossy()
    )
}

/// Opens a file written to be sent, on a worker.
pub async fn open_to_send(path: &Path) -> std::io::Result<opfs::StoredFile> {
    opfs::StoredFile::open(&entry_to_send(path)).await
}

/// Deletes a file written to be sent, once the page gets to it.
pub fn forget_to_send(path: &Path) {
    let entry = entry_to_send(path);
    spawn_local(async move {
        let _ = opfs::delete(&entry).await;
    });
}

/// Deletes what pages closed long ago left to be sent.
pub fn sweep_to_send() {
    let swept = sweep_stored(TO_SEND);
    spawn_local(async move {
        let _ = JsFuture::from(swept).await;
    });
}

/// Runs the cut into `file`, and answers whether every byte went in.
fn write_stored(
    request: &SliceRequest,
    file: opfs::StoredFile,
    cancel: &AtomicBool,
    report: &mut (dyn FnMut(Progress) + Send),
) -> (Outcome, std::io::Result<()>) {
    // Every write is a call into the browser, so they go out a megabyte at a time.
    let mut sink = core_format::BufferedSink::with_capacity(1 << 20, file);
    let outcome = run_into(request, &mut sink, cancel, report);
    // Flushed here rather than on drop, which would lose a failure; the handle closes with
    // it, so the page can read the file.
    let flushed = sink.into_inner().map(drop);
    (outcome, flushed.map_err(|error| error.into_error()))
}

/// Writes the sliced file where a send to a printer reads it back from, on a worker.
pub async fn slice_to_send(
    request: &SliceRequest,
    cancel: &AtomicBool,
    report: &mut (dyn FnMut(Progress) + Send),
) -> Outcome {
    let entry = entry_to_send(&request.output);
    let kept = match opfs::StoredFile::create(&entry).await {
        Ok(file) => write_stored(request, file, cancel, report),
        Err(error) => (Outcome::Cancelled, Err(error)),
    };
    if !matches!(kept, (Outcome::Written { .. }, Ok(()))) {
        let _ = opfs::delete(&entry).await;
    }
    match kept {
        (outcome, Ok(())) => outcome,
        (_, Err(error)) => Outcome::Failed(tr!("web-cannot-keep", error = error.to_string())),
    }
}

/// Writes the sliced file and hands it to the user, on a worker. It goes to private storage,
/// so the stack never sits in memory; a browser that keeps none there, such as a private
/// window, gets it written in memory instead.
pub async fn slice_offered(
    request: &SliceRequest,
    cancel: &AtomicBool,
    report: &mut (dyn FnMut(Progress) + Send),
) -> Outcome {
    let name = request.output.to_string_lossy().into_owned();
    let (outcome, offered) = match stored().await {
        Some((slot, file)) => {
            let (outcome, flushed) = write_stored(request, file, cancel, report);
            let offered = match (&outcome, flushed) {
                (_, Err(error)) => Err(error),
                (Outcome::Written { .. }, Ok(())) => hand_over_stored(&name, slot).await,
                _ => Ok(()),
            };
            (outcome, offered)
        }
        None => {
            let mut sink = std::io::Cursor::new(Vec::new());
            let outcome = run_into(request, &mut sink, cancel, report);
            let offered = match outcome {
                Outcome::Written { .. } => download(&name, sink.get_ref()).map_err(opfs::failed),
                _ => Ok(()),
            };
            (outcome, offered)
        }
    };
    match offered {
        Ok(()) => outcome,
        Err(error) => Outcome::Failed(tr!(
            "web-cannot-hand-over",
            name = name.to_owned(),
            error = error.to_string()
        )),
    }
}

fn open_input(wanted: Wanted) -> Result<(), JsValue> {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or_else(|| JsValue::from_str("no document"))?;
    let input: HtmlInputElement = document.create_element("input")?.unchecked_into();
    input.set_type("file");
    input.set_accept(&wanted.accept(by_extension()));
    input.set_multiple(wanted.takes_several());

    let read = input.clone();
    let changed = Closure::once_into_js(move || {
        if let Some(files) = read.files() {
            spawn_local(read_all(wanted, files));
        }
    });
    input.add_event_listener_with_callback("change", changed.unchecked_ref())?;
    input.click();
    Ok(())
}

fn by_extension() -> bool {
    let user_agent = navigator("userAgent")
        .ok()
        .and_then(|agent| agent.as_string());
    let touch_points = navigator("maxTouchPoints")
        .ok()
        .and_then(|points| points.as_f64());
    filters_by_extension(
        &user_agent.unwrap_or_default(),
        touch_points.unwrap_or(0.0) as u32,
    )
}

/// Reads files dropped on the window; they arrive together, so a model brings its
/// textures with it.
pub fn read_dropped(dropped: Vec<egui::DroppedFileHandle>) {
    if dropped.is_empty() {
        return;
    }
    spawn_local(async move {
        let mut read = Vec::new();
        for file in &dropped {
            let name = file.path().to_string_lossy().into_owned();
            match file.bytes_async().await {
                Ok(bytes) => read.push((name, Arc::from(bytes))),
                Err(error) => {
                    return arrive(Arrived::Failed(tr!(
                        "web-cannot-read",
                        name = name.clone(),
                        error = error.to_string()
                    )));
                }
            }
        }
        for handed in together(read) {
            arrive(Arrived::Dropped(handed));
        }
    });
}

async fn read_all(wanted: Wanted, files: FileList) {
    let mut read = Vec::new();
    for index in 0..files.length() {
        let Some(file) = files.get(index) else {
            continue;
        };
        match JsFuture::from(file.array_buffer()).await {
            Ok(buffer) => {
                let bytes: Arc<[u8]> = js_sys::Uint8Array::new(&buffer).to_vec().into();
                read.push((file.name(), bytes));
            }
            Err(error) => {
                arrive(Arrived::Failed(tr!(
                    "web-cannot-read",
                    name = file.name(),
                    error = opfs::failed(error).to_string()
                )));
                return;
            }
        }
    }
    let handed = if wanted.takes_several() {
        together(read)
    } else {
        read.into_iter()
            .map(|(name, bytes)| crate::files::Handed::bytes(name, bytes))
            .collect()
    };
    // The siblings picked with a mesh are read with it, not opened on their own.
    let mut asked_for = handed
        .into_iter()
        .filter(|handed| wanted.takes(handed.path()))
        .peekable();
    if asked_for.peek().is_none() {
        return arrive(Arrived::Failed(tr!(
            "web-nothing-to-open",
            extensions = wanted.extensions().join(", .")
        )));
    }
    for handed in asked_for {
        arrive(Arrived::File(wanted, handed));
    }
}

fn arrive(arrived: Arrived) {
    ARRIVED.with(|list| list.borrow_mut().push(arrived));
    crate::web::repaint();
}
