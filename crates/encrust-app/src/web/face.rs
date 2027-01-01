//! The Chinese face, which a page fetches only for a window that turns to Chinese: it is most
//! of the module's own size. See docs/decisions/0536.

use std::cell::Cell;

use wasm_bindgen::{JsCast as _, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};

use crate::i18n::Language;

/// Beside the page; `cargo xtask web` copies it there under this name.
const FILE: &str = "IBMPlexSansSC-Regular.ttf";

#[derive(Clone, Copy, PartialEq)]
enum Face {
    Unasked,
    Coming,
    Here,
}

thread_local! {
    static FACE: Cell<Face> = const { Cell::new(Face::Unasked) };
}

/// The language the page can draw now for the one it is to be written in: English until the
/// Chinese face is here, and where it cannot be had.
pub fn drawable(ctx: &egui::Context, wanted: Language) -> Language {
    if wanted != Language::Chinese || FACE.get() == Face::Here {
        return wanted;
    }
    if FACE.get() == Face::Unasked {
        FACE.set(Face::Coming);
        fetch(ctx.clone());
    }
    Language::English
}

fn fetch(ctx: egui::Context) {
    spawn_local(async move {
        match fetched().await {
            Ok(bytes) => {
                let data = egui::FontData::from_owned(bytes);
                ctx.add_font(crate::ui::fonts::chinese(data));
                FACE.set(Face::Here);
                ctx.request_repaint();
            }
            Err(error) => tracing::warn!(?error, "cannot fetch the Chinese face"),
        }
    });
}

async fn fetched() -> Result<Vec<u8>, JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let response: web_sys::Response = JsFuture::from(window.fetch_with_str(FILE))
        .await?
        .dyn_into()?;
    if !response.ok() {
        return Err(response.status().into());
    }
    let bytes = JsFuture::from(response.array_buffer()?).await?;
    Ok(js_sys::Uint8Array::new(&bytes).to_vec())
}
