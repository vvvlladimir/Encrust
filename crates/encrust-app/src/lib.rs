//! The Encrust window. `main.rs` reads the files named and starts the logger, and
//! `encrust-web` hands it a canvas in a browser; the window itself, and every tool in it,
//! is here.

mod agents;
mod app;
#[cfg(target_os = "macos")]
mod app_menu;
mod arrange;
mod autosave;
mod boolean;
mod camera;
#[cfg(not(target_arch = "wasm32"))]
mod chat_extension;
mod check;
mod cut;
#[cfg(not(target_arch = "wasm32"))]
mod dialogs;
mod drain;
mod drilling;
mod exchange;
mod export;
mod file_name;
mod files;
mod gizmo;
mod growth;
#[cfg(unix)]
mod handed;
mod highlight;
mod hollow;
mod import;
mod job;
mod landing;
mod launch;
#[cfg(not(target_arch = "wasm32"))]
mod link;
mod measure;
mod meeting;
mod network;
#[cfg(any(target_arch = "wasm32", test))]
mod notch;
mod orient;
mod panels;
mod pick;
mod plate;
mod prefs;
mod prepare;
mod preview;
mod profiles;
mod project;
#[cfg(target_os = "macos")]
mod quit;
#[cfg(any(target_arch = "wasm32", test))]
mod ready;
mod recent;
mod relief;
mod render;
mod repair;
mod report;
mod samples;
mod scene;
mod season;
mod settings;
mod shortcuts;
mod sliced;
mod slicing;
mod state;
mod supports;
mod surfaces;
#[cfg(target_os = "macos")]
mod system_open;
mod text;
mod tool_settings;
mod touch;
#[cfg(target_os = "macos")]
mod traffic_lights;
mod undo;
mod updates;
mod viewport_input;
#[cfg(target_arch = "wasm32")]
mod web;
mod window_edges;
#[cfg(target_os = "macos")]
mod window_zoom;
mod workspace;

use encrust_ui::{i18n, interface_scale, status, ui};

// What a test needs to put a model on the plate and slice it the way the window does.
pub use encrust_ui::status::Status;
pub use files::Handed;
pub use import::prepare;
pub use plate::BuildPlate;
pub use scene::Scene;
pub use slicing::Slicing;
// What the `.deb`'s root helper asks before it installs the next one.
pub use updates::verify_package;

#[cfg(not(target_arch = "wasm32"))]
pub use launch::run;
#[cfg(target_arch = "wasm32")]
pub use launch::run_web;
