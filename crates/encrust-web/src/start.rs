use wasm_bindgen::prelude::*;

/// Opens the window on `canvas`. `bindings` is the URL of this module's JavaScript, which
/// every worker the window starts imports to run on the same memory; `heap_bytes` is how much
/// of that memory the module may still grow into.
#[wasm_bindgen]
pub async fn start(
    canvas: web_sys::HtmlCanvasElement,
    bindings: String,
    heap_bytes: f64,
) -> Result<(), JsValue> {
    encrust_app::run_web(canvas, bindings, heap_bytes as u64).await
}
