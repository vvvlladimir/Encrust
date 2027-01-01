//! Opening the window natively or on a browser's canvas.

use crate::app::SlicerApp;

/// What the window calls itself to the system, which finds its icon in the Linux desktop entry
/// by it: `StartupWMClass` there is this word.
#[cfg(not(target_arch = "wasm32"))]
pub const APP_NAME: &str = "Encrust";

/// Opens the window with `files` in it, or hands them to the window already open.
#[cfg(not(target_arch = "wasm32"))]
pub fn run(files: Vec<std::path::PathBuf>) -> anyhow::Result<()> {
    // macOS hands files to the running copy itself, and starts a second only when told to.
    let turn = if cfg!(target_os = "macos") || files.is_empty() {
        None
    } else {
        match crate::link::hand_over(&files) {
            crate::link::Handing::Taken => return Ok(()),
            crate::link::Handing::Open(turn) => Some(turn),
        }
    };
    let mut options = eframe::NativeOptions {
        viewport: viewport(crate::prefs::load().window_size())?,
        renderer: eframe::Renderer::Wgpu,
        // The viewport draws into its own depth and stencil planes and egui needs none,
        // but the copy into egui's pass must agree with it on samples. See `crate::render::target`.
        multisampling: crate::render::MULTISAMPLING,
        ..Default::default()
    };
    crate::render::ask_for_timestamps(&mut options.wgpu_options);
    crate::report::crash::install();
    #[cfg(target_os = "macos")]
    crate::system_open::listen();

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| {
            #[cfg(unix)]
            crate::handed::wake(&cc.egui_ctx);
            #[cfg(target_os = "macos")]
            {
                crate::app_menu::claim(&cc.egui_ctx);
                crate::quit::listen();
            }
            let app = SlicerApp::new(cc, files);
            // It listens by now, so copies started beside this one hand it their files.
            drop(turn);
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| anyhow::anyhow!("cannot start the window: {e}"))
}

/// Opens the window on `canvas`: `bindings` is the URL of the module's JavaScript, for its
/// workers, `heap_bytes` what the page's memory leaves the heap (ADR 0181, 0516).
#[cfg(target_arch = "wasm32")]
pub async fn run_web(
    canvas: web_sys::HtmlCanvasElement,
    bindings: String,
    heap_bytes: u64,
) -> Result<(), wasm_bindgen::JsValue> {
    crate::web::memory::init(heap_bytes);
    crate::web::thread::init(bindings);
    crate::web::access::init();
    crate::web::files::sweep_to_send();
    crate::web::pictures::sweep();
    crate::web::keys::keep_from_browser()?;
    let mut options = eframe::WebOptions::default();
    crate::render::ask_for_timestamps(&mut options.wgpu_options);
    let runner = eframe::WebRunner::new();
    crate::web::thread::keep_worker_panics_from_the_window();
    runner
        .start(
            canvas,
            options,
            Box::new(|cc| Ok(Box::new(SlicerApp::new(cc, Vec::new())))),
        )
        .await
}

/// The icon is compiled in rather than read from disk, like the faces in `ui::fonts`.
/// macOS never masks an icon itself, so it gets the squircled art; see `docs/decisions/0135`.
#[cfg(target_os = "macos")]
const ICON: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/icon/encrust-macos-512.png"
));

#[cfg(not(any(target_os = "macos", target_arch = "wasm32")))]
const ICON: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/icon/encrust-256.png"
));

/// The top bar is the window's own title bar: macOS keeps its buttons over a
/// full-size content view, every other platform draws none. See `docs/decisions/0104`.
#[cfg(not(target_arch = "wasm32"))]
fn viewport(left: Option<crate::prefs::WindowSize>) -> anyhow::Result<egui::ViewportBuilder> {
    use anyhow::Context as _;
    let viewport = egui::ViewportBuilder::default()
        .with_inner_size(crate::prefs::WindowSize::FIRST)
        .with_min_inner_size([
            crate::ui::theme::WINDOW_MIN_W,
            crate::ui::theme::WINDOW_MIN_H,
        ])
        .with_icon(icon().context("the window icon")?);
    let viewport = match left {
        Some(size) => size.open(viewport),
        None => viewport,
    };
    Ok(if cfg!(target_os = "macos") {
        viewport
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
    } else {
        viewport.with_decorations(false)
    })
}

/// The window icon on Windows and Linux; on macOS `eframe` also hands it to the Dock,
/// over whatever the bundle's `.icns` set.
#[cfg(not(target_arch = "wasm32"))]
fn icon() -> anyhow::Result<egui::IconData> {
    use anyhow::Context as _;
    let image = image::load_from_memory(ICON)
        .context("cannot decode the compiled-in icon")?
        .into_rgba8();
    let (width, height) = image.dimensions();
    Ok(egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    })
}
