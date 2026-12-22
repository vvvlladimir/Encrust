use wasm_bindgen::prelude::*;

/// Opens the window on `canvas`: `bindings` is the URL of this module's JavaScript, for its
/// workers, `heap_bytes` how much memory it may still grow into (ADR 0181, 0516).
#[wasm_bindgen]
pub async fn start(
    canvas: web_sys::HtmlCanvasElement,
    bindings: String,
    heap_bytes: f64,
) -> Result<(), JsValue> {
    encrust_app::run_web(canvas, bindings, heap_bytes as u64).await
}
