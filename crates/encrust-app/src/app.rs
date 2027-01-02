use std::path::PathBuf;

use crate::drain::land_ended;
use crate::files::{Arrived, Handed, Wanted};
use crate::i18n::tr;
use crate::panels::Window;
use crate::prefs::Preferences;
use crate::project;
use crate::render;
use crate::scene::SceneObject;
use crate::shortcuts;
use crate::state::{Doc, Machine, Tools, View};
use crate::status::Status;
use crate::tool_settings::ToolSettings;
use crate::ui::theme;
use crate::undo::Frame;
use crate::workspace::{Mode, Tool};

/// Window state: what the user is doing, the scene being edited, and the camera looking
/// at it. The layout that draws it is fixed; see `crate::panels`.
pub struct SlicerApp {
    mode: Mode,
    /// The mode the last frame was drawn in, so a switch is noticed wherever it came from.
    drawn_mode: Mode,
    tool: Tool,
    doc: Doc,
    view: View,
    tools: Tools,
    machine: Machine,
    /// What the last run was set to, so a change to it is noticed and written once.
    prefs: Preferences,
    /// The keys this frame asked for, read off the raw input before egui saw it.
    keys: Vec<shortcuts::Action>,
    fingers: crate::touch::FingerSteps,
    /// The keys held for a finger on the last frame.
    holding: egui::Modifiers,
    /// Files dropped on the window and not opened yet: a file dialog holds them back.
    #[cfg(not(target_arch = "wasm32"))]
    dropped: Vec<Handed>,
    /// Files the system asked for, opened as the plate comes free.
    #[cfg(not(target_arch = "wasm32"))]
    system_files: system_files::SystemFiles,
    /// What `encrust-mcp` hands the open window, while it listens.
    #[cfg(not(target_arch = "wasm32"))]
    link: Option<crate::link::Link>,
}

impl Default for SlicerApp {
    fn default() -> Self {
        let doc = Doc::default();
        Self {
            mode: Mode::default(),
            drawn_mode: Mode::default(),
            tool: Tool::default(),
            view: View::framing(&doc.plate),
            doc,
            tools: Tools::default(),
            machine: Machine::default(),
            prefs: Preferences::default(),
            keys: Vec::new(),
            fingers: crate::touch::FingerSteps::default(),
            holding: egui::Modifiers::NONE,
            #[cfg(not(target_arch = "wasm32"))]
            dropped: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            system_files: system_files::SystemFiles::default(),
            #[cfg(not(target_arch = "wasm32"))]
            link: None,
        }
    }
}

impl SlicerApp {
    /// Builds the window, puts the viewport's GPU resources where egui keeps them, dresses
    /// the context in the Encrust tokens, and opens the files named on the command line.
    pub fn new(cc: &eframe::CreationContext<'_>, files: Vec<PathBuf>) -> Self {
        if let Some(render_state) = cc.wgpu_render_state.as_ref() {
            render::install(render_state);
        }
        #[cfg(target_arch = "wasm32")]
        crate::web::hold_context(&cc.egui_ctx);
        #[cfg(target_arch = "wasm32")]
        crate::ui::set_hands(crate::ui::Hands {
            fingers: crate::web::works_by_fingers(),
            keyboard: false,
        });
        theme::apply(&cc.egui_ctx);
        // Cmd + and Cmd - are the table's, so the size they set is kept with the preferences.
        cc.egui_ctx
            .options_mut(|options| options.zoom_with_keyboard = false);
        crate::updates::sweep();

        let prefs = crate::prefs::load();
        crate::i18n::choose(prefs.language());
        let mut app = Self {
            prefs,
            ..Self::default()
        };
        let renamed = app
            .machine
            .slicing
            .load_user_profiles(&mut app.machine.status);
        if !renamed.is_empty() {
            app.prefs.follow(&renamed);
            app.prefs.save();
        }
        let prefs = app.prefs.clone();
        prefs.apply(&mut app.window());
        app.tools
            .supports
            .start_automatic_unless_chosen(&app.doc.scene, &app.machine.slicing.catalogue);
        prefs.restore_panels(&cc.egui_ctx);
        app.machine.report.offer_crash();
        app.machine.autosave = crate::autosave::Autosave::start();
        app.view.season = crate::season::Season::now();
        // A copy to restore is offered over the plate, which the start page would hide.
        app.view.options.started |= app.machine.autosave.offered().is_some();
        project::mark_saved(&mut app.window());
        #[cfg(not(target_arch = "wasm32"))]
        {
            app.link = crate::link::Link::for_window(&cc.egui_ctx);
            app.machine.agents = crate::agents::Agents::start(&cc.egui_ctx);
            app.system_files.add(files);
        }
        #[cfg(target_arch = "wasm32")]
        debug_assert!(files.is_empty(), "a page is started with no files");
        app
    }

    /// Opens a model, read from a mesh or built back from a sliced file.
    fn open_model(&mut self, file: Handed) {
        open_by_what_it_is(&mut self.window(), file);
    }

    /// The machine, the resin, every tool value, the Preview divide and the side cards' widths
    /// are written the frame they change, so the next run opens on them however this one ends.
    /// Only on a settled frame: a slider under the pointer is one choice, not one per frame.
    fn remember_choices(&mut self, settled: bool, ctx: &egui::Context) {
        if !settled {
            return;
        }
        let now = Preferences::of(
            &self.machine.slicing,
            &self.machine.network,
            &self.machine.updates.prefs,
            &self.tools,
        )
        .with_recent(&self.machine.recent)
        .with_layout(&self.view.options)
        .with_general(&self.machine.general)
        .with_keys(shortcuts::keymap::current())
        .with_panels(self.view.gizmo.axes, ctx)
        .with_window_size(self.prefs.window_size(), ctx);
        if now != self.prefs {
            self.prefs = now;
            self.prefs.save();
        }
    }

    /// Notes the files dropped on the window this frame, which egui forgets by the next. A
    /// browser drops bytes, several at once for a model and its textures.
    fn note_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input_mut(|input| std::mem::take(&mut input.raw.dropped_files));
        #[cfg(not(target_arch = "wasm32"))]
        (self.dropped).extend((dropped.iter()).map(|file| Handed::Path(file.path().to_path_buf())));
        // A browser reads a dropped file by a promise, so it arrives on a later frame.
        #[cfg(target_arch = "wasm32")]
        crate::web::files::read_dropped(dropped);
    }

    /// A dropped file is a profile while Machine and resin is open over the plate, and
    /// opens as it would from the dialog otherwise.
    fn open_dropped(&mut self, file: Handed) {
        match self.machine.settings.machines {
            true => crate::panels::import_dropped(&mut self.window(), &file),
            false => open_by_what_it_is(&mut self.window(), file),
        }
    }

    /// What dialogs and the system handed over since the last frame, each where it was asked for.
    fn take_arrived_files(&mut self) {
        for arrived in crate::files::arrived() {
            match arrived {
                Arrived::File(Wanted::Model, file) => self.open_model(file),
                Arrived::File(Wanted::ModelOrProject, file) => {
                    open_by_what_it_is(&mut self.window(), file);
                }
                Arrived::File(Wanted::Project, file) => {
                    project::open(&mut self.window(), &file);
                }
                Arrived::File(Wanted::PrinterProfile, file) => {
                    crate::profiles::import_printer(&mut self.window(), &file);
                }
                Arrived::File(Wanted::ResinProfile, file) => {
                    crate::profiles::import_material(&mut self.machine, &file);
                }
                Arrived::File(Wanted::Profile(kind), file) => {
                    crate::panels::import_profile(&mut self.window(), kind, &file);
                }
                Arrived::File(Wanted::ReliefPicture, file) => crate::relief::load_picture(
                    &mut self.tools.relief,
                    &mut self.machine.status,
                    &file,
                ),
                Arrived::Dropped(file) => self.open_dropped(file),
                #[cfg(target_os = "macos")]
                Arrived::Together(files) => self.system_files.add(files),
                Arrived::Failed(message) => self.machine.status = Status::Error(message),
            }
        }
    }

    /// A stack written for a printer goes straight on to it and is kept for the next; one the
    /// user named is already where they asked for it, or in a browser, handed over as a download.
    fn hand_written_file_to_the_network(&mut self) {
        let Some(written) = self.machine.slicing.take_written() else {
            return;
        };
        if let Some(sent) = written.to_send {
            let owned = crate::network::is_temporary(&written.path);
            let path = written.path.clone();
            (self.machine.slicing).keep(sent.plate, path, sent.inputs, owned);
            (self.machine.network).send_new(sent.to, written.path, sent.plate);
        }
    }

    /// Both modes cut the model at one height, so a switch hands it over: Preview parks on
    /// the layer nearest where Prepare was cut, and Prepare takes the layer Preview showed.
    fn carry_height(&mut self) {
        if self.mode == self.drawn_mode {
            return;
        }
        match self.mode {
            Mode::Preview => self
                .machine
                .preview
                .show_height(self.view.section.height_mm),
            Mode::Prepare => {
                if let Some(height_mm) = self.machine.preview.prepare_height() {
                    self.view.section.height_mm = height_mm;
                }
            }
        }
        self.drawn_mode = self.mode;
    }

    /// Does what the keys of this frame asked for. They were read off the raw input
    /// before egui's pass, in `shortcuts::take`.
    fn take_shortcuts(&mut self) {
        let fired = std::mem::take(&mut self.keys);
        if fired.is_empty() {
            return;
        }
        let mut window = self.window();
        for action in fired {
            shortcuts::act(&mut window, action);
        }
    }

    /// One frame of the prepare mode's transport: the cut climbing the model while the
    /// layer strip is playing. Answers whether it has to keep going.
    fn run_the_cut_up(&mut self, ctx: &egui::Context) -> bool {
        if self.mode != Mode::Prepare {
            self.view.section.playing = false;
            return false;
        }
        crate::panels::section::animate_section(
            ctx,
            &mut self.view.section,
            &self.doc,
            self.machine.slicing.layer_height_mm(),
        )
    }

    /// Every part of the window, borrowed at once, which is what a panel is drawn with.
    fn window(&mut self) -> Window<'_> {
        Window {
            mode: &mut self.mode,
            tool: &mut self.tool,
            doc: &mut self.doc,
            view: &mut self.view,
            tools: &mut self.tools,
            machine: &mut self.machine,
        }
    }

    /// Takes the pockets of the last drainage check off a plate that has been hollowed
    /// again, or had a cavity carried onto a new surface: the cavity they stood in is a new
    /// mesh, and nothing is checked until the Drain panel is asked to. See ADR 0198.
    fn forget_what_an_old_check_found(&mut self) {
        let tools = &mut self.tools;
        let reshelled = tools.relief.take_reshelled()
            | tools.text.take_reshelled()
            | tools.boolean.take_reshelled();
        if !(tools.hollow.take_hollowed() | reshelled) {
            return;
        }
        for object in self.doc.scene.objects_mut() {
            object.traps.clear();
        }
        self.tools.drain.stale();
    }

    /// Ends the frame's edits and puts them on the history. What follows from an edit by
    /// itself is done first, so it is part of that edit: a model settling onto its raft, and
    /// the plugs for its holes started, which `land_plugs` lays into the same edit.
    fn record(&mut self, frame: Frame, ctx: &egui::Context) {
        crate::profiles::follow_plate(&mut self.window());
        self.doc.scene.mark_supports_made_on();
        self.tools.supports.settle_on_raft(&mut self.doc.scene);
        let drift_mm = self.machine.slicing.material.compensation.fit_drift_mm();
        let asked_by = self.doc.history.next_edit();
        self.tools.drain.lay_plugs(
            &mut self.doc.scene,
            drift_mm,
            frame.settled,
            asked_by,
            &mut self.doc.drilling.reads,
        );
        self.doc.drilling.start(&self.doc.scene, frame.settled);
        self.doc.meeting.start(&self.doc.scene, frame.settled);
        (self.doc.history).observe_parts(&mut self.tools.cut, frame);
        self.doc.history.observe(
            &self.doc.scene,
            &ToolSettings::of(&self.tools, &self.machine.slicing),
            self.machine.slicing.chosen(),
            frame,
        );
        self.machine.settings.observe(frame);
        self.remember_choices(frame.settled && !frame.typing, ctx);
    }

    /// Lays the plugs a worker has cut into the edit that asked for them. Returns whether
    /// any is still being cut or waits to start.
    fn land_plugs(&mut self) -> bool {
        land_ended(
            &mut self.doc,
            &mut self.tools.drain,
            &mut self.machine.status,
        )
    }

    /// The supports drawn as they would be sliced: see [`crate::growth::refresh_supports`].
    fn refresh_supports(&mut self, held: bool) {
        let catalogue = &self.machine.slicing.catalogue;
        let supports = &mut self.tools.supports;
        if let Err(error) = supports.follow_catalogue(catalogue, &mut self.doc.scene) {
            self.machine.status = crate::status::Status::failed(&error.into());
        }
        crate::growth::refresh_supports(&mut self.doc, &mut self.tools.supports, held);
    }
}

/// Opens a file as whatever it turns out to be: a project onto the plate, a sliced file
/// to look at, or a model. What a drop and the one Open button both go through.
pub fn open_by_what_it_is(window: &mut Window, file: Handed) {
    if crate::files::has_extension(file.path(), &crate::files::PROJECTS) {
        project::open(window, &file);
    } else if core_pipeline::reads_sliced_file(file.path()) {
        use anyhow::Context as _;
        let slicing = &window.machine.slicing;
        let placement =
            crate::sliced::placement(&file, &slicing.catalogue, slicing.printer.as_ref())
                .with_context(|| {
                    tr!(
                        "error-cannot-open",
                        path = file.path().display().to_string()
                    )
                });
        let status = &mut window.machine.status;
        if let Some(placement) = status.report("", placement) {
            window
                .doc
                .imports
                .open_sliced(file, placement, (&window.doc.scene, &window.doc.plate));
        }
    } else {
        window
            .doc
            .imports
            .open(file, (&window.doc.scene, &window.doc.plate));
    }
}

/// Whether a file dialog is open over the window; a browser's holds nothing back.
fn under_a_dialog() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    let open = crate::dialogs::is_open();
    #[cfg(target_arch = "wasm32")]
    let open = false;
    open
}

impl SlicerApp {
    /// Takes the files dropped on the window or handed to it, and notes those opened.
    fn take_files(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        for file in std::mem::take(&mut self.dropped) {
            self.open_dropped(file);
        }
        self.take_arrived_files();
        for (path, parts) in self.doc.imports.take_opened() {
            self.machine.recent.note(&path, crate::updates::now_s());
            crate::recent::picture::keep(&self.machine.recent, &path, parts);
        }
    }

    /// Takes in what files, jobs and agents have brought, and answers whether a job still runs.
    /// Not under a file dialog: its answer is for the plate it was opened over.
    fn take_in(&mut self, ctx: &egui::Context) -> bool {
        self.note_dropped_files(ctx);
        if under_a_dialog() {
            return false;
        }
        self.take_files();
        let working = self.poll_jobs(ctx);
        self.poll_writes(ctx);
        self.machine.agents.poll();
        #[cfg(not(target_arch = "wasm32"))]
        let working = working | self.poll_link(ctx);
        #[cfg(not(target_arch = "wasm32"))]
        self.open_system_files(ctx);
        working
    }

    /// Takes what agents and other copies of the app sent, and answers whether a revision waits.
    #[cfg(not(target_arch = "wasm32"))]
    fn poll_link(&mut self, ctx: &egui::Context) -> bool {
        let Some(mut link) = self.link.take() else {
            return false;
        };
        let waits = link.poll(&mut self.window());
        self.take_from_other_copies(link.take_opened(), ctx);
        self.link = Some(link);
        waits
    }

    /// Ends the export and the project write that are done; a project written may let its plate go.
    fn poll_writes(&mut self, ctx: &egui::Context) {
        let exporting = self.machine.exporting.poll(&mut self.machine.status);
        if exporting | project::writing::poll(ctx, &mut self.window()) {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }

    /// Drains every background job into the window, and answers whether one is still
    /// running: a channel wakes nothing, so the window keeps asking for frames meanwhile.
    fn poll_jobs(&mut self, ctx: &egui::Context) -> bool {
        let (doc, machine, tools) = (&mut self.doc, &mut self.machine, &mut self.tools);
        let (scene, status) = (&mut doc.scene, &mut machine.status);
        let mut working = doc.imports.poll(scene, &doc.plate, &mut self.view, status);
        working |= doc.repairs.poll(scene, &mut tools.supports, status);
        working |= doc.drilling.poll(scene, status);
        working |= doc.surfaces.poll(scene, status);
        working |= doc.growth.poll(scene, status);
        working |= doc.meeting.poll();
        working |= machine.slicing.poll(scene, status);
        working |= machine.network.poll(status);
        working |= machine.preview.poll(status);
        working |= machine.updates.poll(status);
        working |= machine.fetches.poll(status);
        #[cfg(not(target_arch = "wasm32"))]
        {
            working |= machine.chat_extension.poll(status);
        }
        working |= tools.supports.poll(scene, status);
        working |= tools.hollow.poll(scene, status);
        working |= tools.relief.poll(scene, status);
        working |= tools.boolean.poll(scene, status);
        working |= tools.text.poll(scene, status);
        tools.cut.drift = core_engine::drift_of(&machine.slicing.material);
        working |= tools.cut.poll(scene, status);
        working |= tools.drain.poll(scene, status);
        working |= tools
            .measure_walk
            .poll(&mut tools.measure, &mut tools.measure_edges, scene);
        working |= tools.orient.poll(scene, &doc.plate, status);
        working |= self.land_plugs();
        let (doc, settled) = (&mut self.doc, ctx.input(|input| !input.pointer.any_down()));
        working |= crate::prepare::poll(doc, &mut self.tools, &mut self.machine, settled);
        // Last, over what each job it ended has said of its own thread.
        if let Some(told) = crate::job::take_lost_thread() {
            self.machine.status = Status::Error(told);
        }
        working | crate::panels::animate_preview(ctx, &mut self.machine.preview)
    }

    /// Drops what a tool kept for its own panel once another is in hand, and makes way
    /// for a slice.
    fn let_go_of_other_tools(&mut self) {
        if self.tool != Tool::Relief {
            self.tools.relief.forget_kept();
        }
        if self.tool != Tool::Drain {
            self.tools.drain.forget_read_model();
        }
        self.tools.cut.in_hand = self.tool == Tool::Cut;
        if self.tool != Tool::Cut {
            self.tools.cut.picking_part = false;
        }
        if self.machine.slicing.job.is_some() || self.machine.preview.is_slicing() {
            self.tools.hollow.make_way();
        }
    }

    /// Records this frame's edit, and asks for the frames a build started by it needs.
    fn finish_frame(&mut self, ctx: &egui::Context) {
        // Trees still growing are built once they land, which nothing else asks for while
        // the pointer is held still.
        let growing = self
            .doc
            .scene
            .objects()
            .iter()
            .any(SceneObject::supports_pending);
        // A gesture is one edit, so nothing is recorded until the button is up again and
        // the field being typed into has been left.
        let frame = Frame {
            settled: ctx.input(|input| !input.pointer.any_down()),
            typing: ctx.memory(|memory| memory.focused().is_some()),
        };
        self.record(frame, ctx);
        let landing = growing || self.tools.drain.laying_plugs() || self.doc.drilling.is_running();
        // Nothing lands under a file dialog, whose answer asks for the next frame itself.
        if landing && !under_a_dialog() {
            ctx.request_repaint();
        }
    }
}

impl eframe::App for SlicerApp {
    /// The window reads its own keys here, before egui does: see `shortcuts::take`.
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        #[cfg(target_arch = "wasm32")]
        {
            raw_input.safe_area_insets = Some(crate::web::edges::insets(ctx));
        }
        #[cfg(not(target_arch = "wasm32"))]
        crate::dialogs::hold_back(&mut raw_input.events);
        crate::window_edges::take_press(ctx, raw_input);
        crate::touch::hands::learn(&raw_input.events, ctx.text_edit_focused());
        self.keys.extend(shortcuts::take(ctx, raw_input));
        let now_s = (raw_input.time).unwrap_or_else(|| ctx.input(|input| input.time));
        let reading = crate::touch::reads_a_tooltip(ctx);
        if self.fingers.pace(&mut raw_input.events, now_s, reading) {
            ctx.request_repaint();
        }
        self.holding =
            crate::touch::hands::hold(&mut raw_input.events, self.view.held, self.holding);
    }

    /// Runs under a hidden or minimised window too, where no `ui` does.
    #[cfg(target_os = "macos")]
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        crate::quit::answer(ctx, &mut self.window());
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let started = web_time::Instant::now();
        let language = self.machine.general.language;
        #[cfg(target_arch = "wasm32")]
        let language = Some(crate::web::face::drawable(
            ui.ctx(),
            language.unwrap_or_else(crate::i18n::system),
        ));
        crate::i18n::choose(language);
        crate::ui::theme::motion::reduce(ui.ctx(), self.machine.general.reduce_motion);
        crate::interface_scale::apply(ui.ctx(), self.machine.general.interface_scale_percent);
        crate::touch::widen_reach(ui.ctx());
        #[cfg(target_os = "macos")]
        crate::window_zoom::report(ui.ctx(), frame);
        #[cfg(target_os = "macos")]
        {
            let full_screen = ui.input(|input| input.viewport().fullscreen.unwrap_or(false));
            if !full_screen {
                crate::traffic_lights::centre(frame, crate::ui::theme::TOP_BAR_H);
            }
            let band_h = if full_screen {
                0.0
            } else {
                crate::ui::theme::TOP_BAR_H
            };
            crate::ui::keep_clear_of_system_buttons(ui.ctx(), band_h);
        }
        #[cfg(not(target_os = "macos"))]
        let _ = frame;
        let working = self.take_in(ui.ctx());
        self.forget_what_an_old_check_found();
        self.let_go_of_other_tools();
        if working | self.run_the_cut_up(ui.ctx()) {
            ui.ctx().request_repaint();
        } else if self.machine.network.is_watching() {
            // A watched printer reports every few seconds; a second is soon enough to show it.
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs(1));
        }
        self.machine.updates.tick();
        if self.machine.updates.take_close() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.hand_written_file_to_the_network();
        self.refresh_preview();
        if let Some(wait) = self.check_in_background(web_time::Instant::now()) {
            ui.ctx().request_repaint_after(wait);
        }
        self.carry_height();
        self.refresh_supports(ui.ctx().input(|input| input.pointer.any_down()));
        self.take_shortcuts();
        #[cfg(target_os = "macos")]
        crate::app_menu::answer(ui.ctx(), &mut self.window());
        crate::autosave::tick(&mut self.window(), ui.ctx());

        project::guard_close(ui, &mut self.window());
        crate::profiles::follow_plate(&mut self.window());
        self.window().show(ui);
        #[cfg(not(target_arch = "wasm32"))]
        crate::dialogs::take(&mut self.window(), ui.ctx());
        self.finish_frame(ui.ctx());
        #[cfg(target_os = "macos")]
        crate::app_menu::follow(ui.ctx(), &self.window());
        crate::window_edges::show_cursor(ui.ctx());
        self.view.ui_ms = started.elapsed().as_secs_f32() * 1000.0;
    }

    fn on_exit(&mut self) {
        self.machine.autosave.finish();
        crate::report::crash::forget();
        self.machine.slicing.forget_every_kept();
        self.machine.updates.on_exit();
        // Dropping the window resets its view's class under AppKit's Touch Bar observers,
        // which aborts the process: https://github.com/AccessKit/accesskit/issues/823
        #[cfg(target_os = "macos")]
        std::process::exit(0);
    }
}

#[cfg(test)]
mod agents_ring;
#[cfg(test)]
mod home_view;
#[cfg(test)]
mod narrow_window;
#[cfg(test)]
mod phone_window;
#[cfg(test)]
mod plate_card;
#[cfg(test)]
mod recipe_page;
#[cfg(test)]
mod sheet_keys;
#[cfg(all(test, feature = "showcase"))]
mod showcase;
#[cfg(test)]
mod small_window;
#[cfg(all(test, feature = "snapshots"))]
mod snapshots;
mod stack;
#[cfg(test)]
mod states;
#[cfg(test)]
mod support_picking;
#[cfg(not(target_arch = "wasm32"))]
mod system_files;
#[cfg(test)]
mod touch_window;

#[cfg(test)]
mod tests;
