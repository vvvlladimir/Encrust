//! Files made for the user where a finger shares one rather than downloads it. A share opens
//! only from inside a press, which is long over when a file is ready, so each waits for one.

use std::cell::RefCell;

use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{Blob, File};

use crate::ready::{Slot, Waiting};

/// A file waiting for its press, and the place in private storage it is read from.
struct Ready {
    file: File,
    slot: Option<Slot>,
}

thread_local! {
    static READY: RefCell<Waiting<Ready>> = const { RefCell::new(Waiting::new()) };
}

#[wasm_bindgen(module = "/src/web/thread.js")]
extern "C" {
    /// Hands the file to the page's thread; answers false when already on it.
    #[wasm_bindgen(js_name = passToPage)]
    fn pass_to_page(name: &str, blob: &Blob, slot: Option<u32>) -> bool;
    #[wasm_bindgen(js_name = downloadFile)]
    fn download_file(name: &str, blob: &Blob) -> js_sys::Promise;
    /// The file as the browser would share it, or none where files are downloaded.
    #[wasm_bindgen(js_name = shareable)]
    fn shareable(name: &str, blob: &Blob) -> Option<File>;
    /// Opens the system's sheet; settles on whether the files went or the sheet was closed.
    #[wasm_bindgen(js_name = shareFiles)]
    fn share_files(files: &js_sys::Array) -> js_sys::Promise;
}

/// Hands a finished file to the user, from any thread: kept for a press to share, or
/// downloaded at once.
pub fn offer(name: &str, blob: &Blob, slot: Option<Slot>) {
    let place = slot.map(Slot::into_index);
    if !pass_to_page(name, blob, place) {
        made(name, blob, place);
    }
}

/// What the page calls with a file a worker made.
#[wasm_bindgen(js_name = encrustFileMade)]
pub fn made(name: &str, blob: &Blob, slot: Option<u32>) {
    let slot = slot.map(Slot::from_index);
    match shareable(name, blob) {
        Some(file) => {
            READY.with_borrow_mut(|ready| ready.add(name, Ready { file, slot }));
            crate::web::repaint();
        }
        None => download_from(name, blob, slot),
    }
}

/// The names of the files waiting for a press.
pub fn names() -> Vec<String> {
    READY.with_borrow(Waiting::names)
}

/// Opens the system's sheet with every file waiting. Called while the press is handled, or
/// the browser refuses it.
pub fn share() {
    let files = READY.with_borrow_mut(Waiting::take);
    let list: js_sys::Array = files.iter().map(|(_, ready)| ready.file.clone()).collect();
    let sheet = share_files(&list);
    spawn_local(async move {
        match JsFuture::from(sheet).await {
            Ok(went) if went.is_truthy() => {}
            Ok(_) => READY.with_borrow_mut(|ready| ready.put_back(files)),
            // A browser that will not share them after all still has them to download.
            Err(_) => download_all(files),
        }
        crate::web::repaint();
    });
}

/// Downloads every file waiting.
pub fn download() {
    download_all(READY.with_borrow_mut(Waiting::take));
}

fn download_all(files: Vec<(String, Ready)>) {
    for (name, ready) in files {
        download_from(&name, &ready.file, ready.slot);
    }
}

/// Downloads a file, holding its `slot` until the browser has read it: a slice written into that
/// place sooner would break the download off.
fn download_from(name: &str, blob: &Blob, slot: Option<Slot>) {
    let read = download_file(name, blob);
    spawn_local(async move {
        let _ = JsFuture::from(read).await;
        drop(slot);
    });
}

/// Lets go of the files waiting, unshared.
pub fn put_away() {
    READY.with_borrow_mut(Waiting::take);
}
