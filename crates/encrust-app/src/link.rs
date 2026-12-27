//! The window as `encrust-mcp`'s viewport: each job stands on a plate of its own as the plate its
//! check wrote, in place of its last, one undo each (ADR 0462, `window-link.md`).

mod hand_over;
mod line;
mod listen;
mod machine;
mod plate;
mod request;

use std::path::PathBuf;
use std::sync::mpsc::Sender;

use serde_json::Value;

use crate::i18n::tr;
use crate::panels::Window;
use crate::scene::{ObjectId, Scene};
use crate::status::Status;

pub use hand_over::{Handing, hand_over};

use agent_link::{JOBS, Show, ShowReply};
use line::Line;
use listen::{Listening, default_file};
use request::{Shown, Waiting};

/// The port listened on and the jobs followed on the plate.
#[derive(Debug)]
pub struct Link {
    listening: Listening,
    followed: Vec<Followed>,
    /// Where the server keeps its jobs, beside the window's file.
    jobs: PathBuf,
    /// Edits a server handed over, being applied one after another (ADR 0456).
    applying: Option<plate::Applying>,
    /// Files other copies of the app were started with, each batch as it came.
    opened: Vec<Vec<PathBuf>>,
}

/// What the server is told of edits handed over while others are still being applied.
const EDITS_UNDER_WAY: &str = "the window is still applying the edits handed over before";

/// What the server is told of a revision handed over while the window does not follow.
const NOT_FOLLOWING: &str = "the window is not following its agents; it lists the revision, \
    which the user can show, or show_in_window shows it";

/// One job in the window: the name of the plate its revisions stand on, which nothing else
/// shares, and the revision waiting for the window to be still.
#[derive(Debug)]
struct Followed {
    job: String,
    model: PathBuf,
    plate: Option<String>,
    waiting: Option<Waiting>,
}

impl Followed {
    /// The job's plate, while one of the window's plates still bears its name.
    fn plate_in(&self, scene: &Scene) -> Option<u32> {
        let name = self.plate.as_ref()?;
        let index = scene
            .plates()
            .iter()
            .position(|plate| plate.entry.name == *name)?;
        u32::try_from(index).ok()
    }
}

impl Link {
    /// The window listening for `encrust-mcp`, a frame asked of `ctx` when it is spoken to;
    /// a window that cannot listen still works alone.
    pub fn for_window(ctx: &egui::Context) -> Option<Self> {
        let file = default_file()?;
        let ctx = ctx.clone();
        Self::start(file, move || ctx.request_repaint())
            .inspect_err(|error| tracing::warn!("not listening for encrust-mcp: {error:#}"))
            .ok()
    }

    /// Listens for the server, the file that says where written to `file`.
    pub fn start(file: PathBuf, wake: impl Fn() + Send + Sync + 'static) -> anyhow::Result<Self> {
        let jobs = file.with_file_name(JOBS);
        Ok(Self {
            listening: Listening::start(file, wake)?,
            followed: Vec::new(),
            jobs,
            applying: None,
            opened: Vec::new(),
        })
    }

    /// The files handed over since the last call.
    pub fn take_opened(&mut self) -> Vec<Vec<PathBuf>> {
        std::mem::take(&mut self.opened)
    }

    /// Answers what the server asked since the last frame and shows what is waiting. Called
    /// every frame after the jobs are polled; returns whether a revision waits.
    pub fn poll(&mut self, window: &mut Window) -> bool {
        let follow = window.machine.general.follow_agents;
        while let Ok((line, reply)) = self.listening.asked.try_recv() {
            self.answer(line, reply, follow, window);
        }
        let applying = plate::advance(&mut self.applying, window);
        self.take_asked(window);
        for index in 0..self.followed.len() {
            self.show(index, window);
        }
        applying || self.followed.iter().any(|f| f.waiting.is_some())
    }

    /// Answers one line: a revision is taken to show, the plate handed over or edits applied
    /// as ADR 0456 does, all only while the window follows its agents.
    fn answer(&mut self, line: Line, reply: Sender<Value>, follow: bool, window: &mut Window) {
        let refused = |why: &str| serde_json::to_value(ShowReply::refused(why));
        match line {
            Line::Revision(show) => {
                let answer = if show.open || follow {
                    self.take(*show);
                    serde_json::to_value(ShowReply::taken()).unwrap_or_default()
                } else {
                    refused(NOT_FOLLOWING).unwrap_or_default()
                };
                let _ = reply.send(answer);
            }
            Line::Open(files) => self.opened.push(files),
            _ if !follow => {
                let _ = reply.send(refused(NOT_FOLLOWING).unwrap_or_default());
            }
            Line::Plate { job } => {
                let plate = self.plate_of(&job, &window.doc.scene);
                let object = plate.and_then(|plate| job_object(&window.doc.scene, plate));
                plate::hand_plate(&self.jobs, (&job, plate, object), window, reply);
            }
            Line::Apply { .. } if self.applying.is_some() => {
                let _ = reply.send(refused(EDITS_UNDER_WAY).unwrap_or_default());
            }
            Line::Apply {
                job,
                edits,
                base_version,
            } => {
                let plate = self.plate_of(&job, &window.doc.scene);
                self.applying = plate::start((edits, plate), base_version, window, reply);
            }
        }
    }

    /// Takes the revisions the user asked to see from the agents' list.
    fn take_asked(&mut self, window: &mut Window) {
        for asked in std::mem::take(&mut window.machine.agents.asked) {
            let held = self.plate_of(&asked.job, &window.doc.scene).is_some();
            match request::of_job(&self.jobs, &asked.job, asked.revision, held) {
                Ok(show) => self.take(show),
                Err(error) => window.machine.status = Status::failed(&error),
            }
        }
    }

    /// Notes a revision to show, its plate read aside, in place of one of its job still waiting.
    fn take(&mut self, show: Show) {
        let index = self.followed_index(&show.job, &show.model);
        self.followed[index].waiting = Some(Waiting::read_aside(show));
    }

    /// The plate `job` stands on in the window, `None` before one of its revisions is shown.
    fn plate_of(&self, job: &str, scene: &Scene) -> Option<u32> {
        let followed = self.followed.iter().find(|followed| followed.job == job)?;
        followed.plate_in(scene)
    }

    /// The job's place in the list, a new entry where it is new or names another model. A
    /// new job of a model already followed takes that model's entry over, so a model is on
    /// the plate once however many jobs an agent starts on it.
    fn followed_index(&mut self, job: &str, model: &PathBuf) -> usize {
        if let Some(index) = self.followed.iter().position(|f| f.model == *model) {
            job.clone_into(&mut self.followed[index].job);
            return index;
        }
        let found = self.followed.iter().position(|f| f.job == job);
        let entry = Followed {
            job: job.to_owned(),
            model: model.clone(),
            plate: None,
            waiting: None,
        };
        match found {
            Some(index) => {
                self.followed[index] = entry;
                index
            }
            None => {
                self.followed.push(entry);
                self.followed.len() - 1
            }
        }
    }

    /// Stands the job's waiting revision on its own plate once nothing runs, a new plate
    /// where it has none: on the job's machine, its plate's objects in place of all there.
    fn show(&mut self, index: usize, window: &mut Window) {
        // Edits landing hold the undo history open: a plate shown now would join or lose with them.
        if self.applying.is_some() {
            return;
        }
        let followed = &mut self.followed[index];
        let Some(waiting) = followed.waiting.as_mut() else {
            return;
        };
        match waiting.settle() {
            Ok(true) => {}
            Ok(false) => return,
            Err(error) => {
                followed.waiting = None;
                window.machine.status = Status::failed(&error);
                return;
            }
        }
        let (doc, tools, held) = (&*window.doc, &*window.tools, &*window.machine);
        if crate::prepare::busy(doc, tools, held) {
            return;
        }
        let Some(Waiting::Read(shown)) = followed.waiting.take() else {
            return;
        };
        let Shown { request, project } = *shown;
        if let Err(error) = machine::set_machine(window, (&request.printer, &request.resin)) {
            window.machine.status = Status::failed(&error);
            return;
        }
        let scene = &mut window.doc.scene;
        match followed.plate_in(scene) {
            Some(plate) => scene.show_plate(plate),
            None => followed.plate = Some(new_plate(scene, &request)),
        }
        let standing: Vec<ObjectId> = scene.here().map(|object| object.id).collect();
        for id in standing {
            scene.remove(id);
        }
        crate::project::inserted::insert(project, scene, &mut window.tools.supports);
        window.machine.status = Status::Info(tr!(
            "link-replaying",
            job = request.job,
            revision = request.revision
        ));
    }
}

/// The job's model where it stands on `plate` whole: its one object that is no plug, `None`
/// where it is in pieces or gone.
fn job_object(scene: &Scene, plate: u32) -> Option<ObjectId> {
    let mut whole = scene
        .on_plate(plate)
        .filter(|object| object.plug_of.is_none());
    let first = whole.next()?.id;
    whole.next().is_none().then_some(first)
}

/// Adds a plate for the job `request` names, called for its model and numbered past a name
/// taken, shown; answers its name.
fn new_plate(scene: &mut Scene, request: &Show) -> String {
    let stem = request
        .model
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned());
    let stem = stem.unwrap_or_else(|| request.job.clone());
    let name = (1..)
        .map(|number| match number {
            1 => stem.clone(),
            number => tr!("link-plate-numbered", model = stem.clone(), number = number),
        })
        .find(|name| !scene.has_plate_named(name))
        .unwrap_or(stem);
    let plate = scene.add_plate();
    scene.rename_plate(plate, name.clone());
    name
}

#[cfg(test)]
mod tests;
