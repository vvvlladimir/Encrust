use crate::camera::{CameraTurn, OrbitCamera};
use crate::cut::CutTool;
use crate::drain::DrainTool;
use crate::drilling::Drilling;
use crate::gizmo::TransformGizmo;
use crate::growth::SupportGrowth;
use crate::hollow::HollowTool;
use crate::import::Imports;
use crate::measure::Measure;
use crate::meeting::Meeting;
use crate::network::Network;
use crate::orient::OrientTool;
use crate::plate::BuildPlate;
use crate::preview::Preview;
use crate::project::Opened;
use crate::recent::Recent;
use crate::relief::ReliefTool;
use crate::repair::Repairs;
use crate::report::Report;
use crate::scene::Scene;
use crate::settings::Settings;
use crate::slicing::Slicing;
use crate::status::Status;
use crate::supports::SupportTool;
use crate::surfaces::SupportSurfaces;
use crate::undo::History;
use crate::updates::Updates;
use crate::viewport_input::ViewportInput;
use crate::workspace::{Array, Section, ViewOptions};

/// What is being printed: the models, the plate they stand on, and the file they are
/// saved in. Everything an undo or a save reaches.
#[derive(Default)]
pub struct Doc {
    pub scene: Scene,
    pub plate: BuildPlate,
    pub history: History,
    pub project: Opened,
    pub imports: Imports,
    pub repairs: Repairs,
    pub drilling: Drilling,
    pub surfaces: SupportSurfaces,
    pub growth: SupportGrowth,
    pub meeting: Meeting,
}

/// How the plate is looked at: none of it changes what is printed.
pub struct View {
    pub options: ViewOptions,
    /// What the start page is decorated with today.
    pub season: crate::season::Season,
    pub camera: OrbitCamera,
    pub gizmo: TransformGizmo,
    pub section: Section,
    pub input: ViewportInput,
    /// The keys a chip of the hint bar holds down where fingers work the window.
    pub held: egui::Modifiers,
    /// The swing the view cube asked for, while it is still under way.
    pub turn: Option<CameraTurn>,
    /// A key asked for the home view: the viewport, which knows the time, starts the swing.
    pub homing: bool,
    /// How long the window's last pass over its panels took, milliseconds of CPU: the
    /// viewport writes it to the log beside its own frame.
    pub ui_ms: f32,
    /// The camera as the last frame drew it, and when it last moved, seconds of egui's
    /// clock: heavy meshes are drawn light while it moves.
    pub drawn_camera: OrbitCamera,
    pub moved_s: f64,
    /// Where the last frame drew each model, and when one last moved: drawn light the same.
    pub drawn_placements: Vec<(crate::scene::ObjectId, core_geometry::Transform)>,
    pub placed_s: f64,
    pub lods: crate::render::Lods,
    /// What this machine draws and keeps up while the camera moves, and what the last
    /// frame drew, faces: the next frame's time is what that cost.
    pub budget: crate::render::Budget,
    /// Whether `budget` was learnt in the render view, which costs more a face and a frame.
    pub budget_rendered: bool,
    /// How many frames the render view's picture at rest has averaged, as the card last
    /// said: the window draws again until it has enough.
    pub settled: std::sync::Arc<std::sync::atomic::AtomicU32>,
    pub drawn_faces: Option<usize>,
    /// The level each model was last drawn at, 0 for its own mesh.
    pub levels: core_geometry::FastMap<crate::scene::ObjectId, usize>,
}

impl View {
    /// Learns the budget afresh when the render view is turned on or off: what one view
    /// keeps up says little of the other.
    pub fn budget_for(&mut self, rendered: bool) {
        if self.budget_rendered != rendered {
            self.budget = crate::render::Budget::default();
            self.budget_rendered = rendered;
        }
    }

    /// Leaves the camera where it stands: ends a swing under way, or asked for by a key.
    pub fn hold(&mut self) {
        self.turn = None;
        self.homing = false;
    }

    /// A view framing `plate` from the default angle.
    pub fn framing(plate: &BuildPlate) -> Self {
        Self {
            options: ViewOptions::default(),
            season: crate::season::Season::default(),
            camera: OrbitCamera::framing_plate(plate),
            gizmo: TransformGizmo::default(),
            section: Section::default(),
            input: ViewportInput::default(),
            held: egui::Modifiers::NONE,
            turn: None,
            homing: false,
            ui_ms: 0.0,
            drawn_camera: OrbitCamera::framing_plate(plate),
            moved_s: f64::NEG_INFINITY,
            drawn_placements: Vec::new(),
            placed_s: f64::NEG_INFINITY,
            lods: crate::render::Lods::default(),
            budget: crate::render::Budget::default(),
            budget_rendered: false,
            settled: std::sync::Arc::default(),
            drawn_faces: None,
            levels: core_geometry::FastMap::default(),
        }
    }
}

/// The state each tool of the rail keeps between frames.
#[derive(Default)]
pub struct Tools {
    pub supports: SupportTool,
    pub hollow: HollowTool,
    pub drain: DrainTool,
    pub cut: CutTool,
    pub relief: ReliefTool,
    pub repair: crate::repair::RepairTool,
    pub check: crate::check::Visit,
    pub boolean: crate::boolean::BooleanTool,
    pub text: crate::text::TextTool,
    pub orient: OrientTool,
    pub prepare: crate::prepare::Prepare,
    pub measure: Measure,
    pub measure_edges: crate::measure::EdgeCache,
    pub measure_walk: crate::measure::Walking,
    pub array: Array,
}

/// The printer, what it will be sent, and what the last job said.
#[derive(Default)]
pub struct Machine {
    pub slicing: Slicing,
    pub network: Network,
    pub settings: Settings,
    pub preview: Preview,
    pub status: Status,
    pub updates: Updates,
    /// The bug report being written, while the sheet for it is open.
    pub report: Report,
    /// The files opened lately, for the start page.
    pub recent: Recent,
    /// The models being written out as a 3MF or STL.
    pub exporting: crate::export::Exporting,
    /// The test prints being fetched from the repository, for the start page.
    pub fetches: crate::samples::remote::Fetches,
    /// How the window itself behaves, from the Settings window's General page.
    pub general: crate::prefs::General,
    /// The copy of the unsaved plate, and those runs that did not close left.
    pub autosave: crate::autosave::Autosave,
    /// The chat clients' servers the window lists, and what the user asked of them.
    pub agents: crate::agents::Agents,
    /// The chat-app extension being fetched for the user.
    #[cfg(not(target_arch = "wasm32"))]
    pub chat_extension: crate::chat_extension::ChatExtension,
}
