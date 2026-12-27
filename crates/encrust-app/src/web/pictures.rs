//! Pictures of the files sent to a printer, in the browser's private storage; which print each is
//! of is `network::sent_picture`'s to say.

use std::io::Seek as _;
use std::path::Path;

use printer_link::{State, Task, Wire};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};

use crate::network::sent_picture::{PREFIX, entry, file_of, is_of};
use crate::web::opfs::{self, StoredFile};

/// The longest side a picture is kept at, sharp on the printer's sheet at 2x.
const LONGEST_PX: u32 = 480;

/// How many pictures stay, the newest: more prints than a board's history shows.
const KEPT: u32 = 100;

#[wasm_bindgen(module = "/src/web/thread.js")]
extern "C" {
    #[wasm_bindgen(js_name = keepNewest)]
    fn keep_newest(prefix: &str, count: u32) -> js_sys::Promise;
}

/// Keeps the picture `sent` carries, for the prints of it under the name it `landed` as. The file
/// is on the printer by now, so a picture that cannot be kept only leaves its place empty.
pub async fn keep(wire: &Wire, landed: &str, sent: &mut StoredFile) {
    if let Err(error) = kept(wire, landed, sent).await {
        tracing::debug!(%error, landed, "the picture of a sent file was not kept");
    }
}

async fn kept(wire: &Wire, landed: &str, sent: &mut StoredFile) -> anyhow::Result<()> {
    let Some(entry) = entry(wire, landed) else {
        return Ok(());
    };
    sent.rewind()?;
    let picture = core_engine::picture_of(Path::new(landed), sent, LONGEST_PX)?;
    let png = core_format::encode_colour(&picture)?;
    let mut file = StoredFile::create(&entry).await?;
    std::io::Write::write_all(&mut file, &png)?;
    Ok(())
}

/// The PNG kept for a remembered print, or for the one under way when `task` is `None`.
pub async fn of_print(wire: &Wire, state: &State, task: Option<&Task>) -> Option<Vec<u8>> {
    let file = opfs::read(&entry(wire, file_of(state, task)?)?)
        .await
        .ok()?;
    let kept_s = (file.last_modified() / 1000.0) as u64;
    if task.is_some_and(|task| !is_of(kept_s, task.begin_s)) {
        return None;
    }
    let bytes = JsFuture::from(file.array_buffer()).await.ok()?;
    Some(js_sys::Uint8Array::new(&bytes).to_vec())
}

/// Deletes all but the newest pictures.
pub fn sweep() {
    let swept = keep_newest(PREFIX, KEPT);
    spawn_local(async move {
        let _ = JsFuture::from(swept).await;
    });
}
