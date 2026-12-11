use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};

use anyhow::Result;
use core_document::{CavityThrough, LabelAsked, Lettering, label_prisms};
use core_geometry::{Mesh, PlacedHit, Scalar, transform_mesh};
use core_text::{
    Font, Frame, LABEL_DEPTH_MM, LETTER_HEIGHT_MM, Label, LabelSettings, Shape, TextError, label,
    outline,
};
use serde::{Deserialize, Serialize};

use crate::i18n::tr;
use crate::job::{StampJob, StampOutcome, StampRequest, Stamped};
use crate::landing;
use crate::scene::{ObjectId, Scene, SceneObject, Taken};
use crate::status::Status;

/// The family the tool writes in until another is picked: the window's own, compiled in.
const BUNDLED_FAMILY: &str = "IBM Plex Sans";

/// A family the tool can write in, and where its regular face is.
#[derive(Debug, Clone, PartialEq)]
pub struct Family {
    pub name: String,
    source: Source,
}

#[derive(Debug, Clone, PartialEq)]
enum Source {
    Bundled,
    File { path: PathBuf, index: u32 },
}

/// The families on offer: the bundled one at once, the machine's own once a worker has
/// read them, since reading every installed face takes a while.
#[derive(Debug)]
pub struct Families {
    pub list: Vec<Family>,
    arriving: Option<Receiver<Vec<Family>>>,
    /// Whether the machine's have been read, so they are read once a run.
    read: bool,
}

impl Default for Families {
    fn default() -> Self {
        let bundled = Family {
            name: BUNDLED_FAMILY.to_owned(),
            source: Source::Bundled,
        };
        Self {
            list: vec![bundled],
            arriving: None,
            read: false,
        }
    }
}

impl Families {
    /// Starts reading the machine's families, the first time it is asked.
    pub fn ask(&mut self) {
        if self.arriving.is_some() || self.read {
            return;
        }
        let (sender, arriving) = mpsc::channel();
        crate::job::spawn(move || {
            let _ = sender.send(installed());
        });
        self.arriving = Some(arriving);
    }

    /// Takes the machine's families in if they have arrived.
    fn poll(&mut self) {
        let Some(arriving) = &self.arriving else {
            return;
        };
        // A reader that stopped without a word leaves the bundled family, as a browser has.
        let found = match arriving.try_recv() {
            Ok(found) => found,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Vec::new(),
        };
        self.arriving = None;
        self.read = true;
        self.list.extend(
            found
                .into_iter()
                .filter(|family| family.name != BUNDLED_FAMILY),
        );
    }

    pub fn is_reading(&self) -> bool {
        self.arriving.is_some()
    }
}

/// The installed families, each by its regular face, sorted by name.
#[cfg(not(target_arch = "wasm32"))]
fn installed() -> Vec<Family> {
    let mut database = fontdb::Database::new();
    database.load_system_fonts();
    let mut families: Vec<(Family, bool)> = Vec::new();
    for face in database.faces() {
        let (Some((name, _)), fontdb::Source::File(path)) = (face.families.first(), &face.source)
        else {
            continue;
        };
        let regular = face.style == fontdb::Style::Normal && face.weight == fontdb::Weight::NORMAL;
        let family = Family {
            name: name.clone(),
            source: Source::File {
                path: path.clone(),
                index: face.index,
            },
        };
        match families.iter_mut().find(|(known, _)| known.name == *name) {
            Some(known) if !known.1 && regular => *known = (family, true),
            Some(_) => {}
            None => families.push((family, regular)),
        }
    }
    let mut families: Vec<Family> = families.into_iter().map(|(family, _)| family).collect();
    families.sort_by_key(|family| family.name.to_lowercase());
    families
}

/// A browser offers a page no installed font, so the bundled family is all there is.
#[cfg(target_arch = "wasm32")]
fn installed() -> Vec<Family> {
    Vec::new()
}

/// What the Relief tool writes in its Text mode, and how. The window's own record, kept
/// between runs (ADR 0192).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextState {
    pub text: String,
    /// The family's name, which stays its own while the machine's list of them changes.
    pub family: String,
    /// How tall the capitals stand, millimetres.
    pub height_mm: Scalar,
    /// How far the letters stand out of the surface or into it, millimetres.
    pub depth_mm: Scalar,
    pub raised: bool,
    /// Bent onto the surface under every letter, or flat on the plane at the click.
    pub follow_surface: bool,
    /// How far the line is turned about the surface's normal, degrees anticlockwise.
    pub angle_deg: Scalar,
}

impl Default for TextState {
    fn default() -> Self {
        Self {
            text: "Encrust".to_owned(),
            family: BUNDLED_FAMILY.to_owned(),
            height_mm: LETTER_HEIGHT_MM,
            depth_mm: LABEL_DEPTH_MM,
            raised: true,
            follow_surface: false,
            angle_deg: 0.0,
        }
    }
}

/// The text outlined for one state of the tool, kept until the text, family or height
/// changes.
#[derive(Debug)]
struct Outlined {
    text: String,
    family: Family,
    height_mm: Scalar,
    shapes: Result<Arc<Vec<Shape>>, TextError>,
}

/// Raised or sunk text stamped where the model is clicked; see `docs/design/labels.md`.
#[derive(Debug, Default)]
pub struct TextTool {
    pub state: TextState,
    pub families: Families,
    pub job: Option<StampJob>,
    /// Behind a cell so the view, which only reads the tool, can outline what it draws.
    outlined: RefCell<Option<Outlined>>,
    /// A stamp carried a cavity onto a new surface, which a drainage check has not seen.
    reshelled: bool,
}

impl TextTool {
    /// The family the tool is set to, or the bundled one while that is not on offer.
    pub fn family(&self) -> Option<&Family> {
        let list = &self.families.list;
        list.iter()
            .find(|family| family.name == self.state.family)
            .or(list.first())
    }

    /// The text outlined in the family and height the tool is set to.
    pub fn shapes(&self) -> Result<Arc<Vec<Shape>>, TextError> {
        let family = self.family().cloned().ok_or(TextError::Blank)?;
        let mut outlined = self.outlined.borrow_mut();
        let current = outlined.as_ref().is_some_and(|outlined| {
            outlined.text == self.state.text
                && outlined.family == family
                && outlined.height_mm == self.state.height_mm
        });
        if !current {
            let shapes = font_of(&family)
                .and_then(|font| outline(&font, &self.state.text, self.state.height_mm))
                .map(Arc::new);
            *outlined = Some(Outlined {
                text: self.state.text.clone(),
                family,
                height_mm: self.state.height_mm,
                shapes,
            });
        }
        outlined
            .as_ref()
            .map_or(Err(TextError::Blank), |outlined| outlined.shapes.clone())
    }

    /// The label a click at `hit` on `object` would stamp, on the plate.
    pub fn label_at(&self, object: &SceneObject, hit: &PlacedHit) -> Result<Label, TextError> {
        let shapes = self.shapes()?;
        let frame =
            Frame::on(hit.point, hit.normal, self.state.angle_deg).ok_or(TextError::OffTheModel)?;
        label(
            &shapes,
            frame,
            &object.mesh,
            &object.bvh,
            object.transform,
            LabelSettings {
                depth_mm: self.state.depth_mm,
                raised: self.state.raised,
                follow_surface: self.state.follow_surface,
            },
        )
    }

    /// Stamps the label at `hit` into `object`, off the drawing thread.
    pub fn stamp(&mut self, scene: &Scene, id: ObjectId, hit: &PlacedHit) -> Result<()> {
        let object = scene
            .get(id)
            .ok_or_else(|| anyhow::anyhow!(tr!("text-nothing-under")))?;
        let label = self
            .label_at(object, hit)
            .map_err(|error| anyhow::anyhow!(reason(&error)))?;
        let placed = transform_mesh(&object.mesh, object.transform);
        let lettering = Lettering {
            prisms: label.prisms,
            raised: label.raised,
            normal: hit.normal,
        };
        self.start_stamp(object, &placed, lettering);
        Ok(())
    }

    /// Writes `asked` on `id` as an edit from the link does: the letters are laid here, the
    /// stamp is a job off the drawing thread.
    pub fn stamp_asked(&mut self, scene: &Scene, id: ObjectId, asked: &LabelAsked) -> Result<()> {
        let object = scene
            .get(id)
            .ok_or_else(|| anyhow::anyhow!(tr!("text-nothing-under")))?;
        let placed = transform_mesh(&object.mesh, object.transform);
        let lettering = label_prisms(&placed, asked, id)?;
        self.start_stamp(object, &placed, lettering);
        Ok(())
    }

    fn start_stamp(&mut self, object: &SceneObject, placed: &Mesh, lettering: Lettering) {
        self.job = Some(StampJob::spawn(StampRequest {
            taken: Taken::of(object),
            placed: placed.clone(),
            lettering,
            hollow: (object.hollow.clone(), object.transform.to_matrix()),
        }));
    }

    /// Lands a finished stamp in the scene. Returns whether one is still going, or the
    /// machine's fonts are still being read.
    pub fn poll(&mut self, scene: &mut Scene, status: &mut Status) -> bool {
        self.families.poll();
        // A family remembered from the last run is found among the machine's own.
        if self.state.family != BUNDLED_FAMILY {
            self.families.ask();
        }
        if let Some(landed) = self.land(scene) {
            *status = landed;
        }
        self.job.is_some() || self.families.is_reading()
    }

    /// Puts a finished stamp on the plate in place of the model it took, with that model's
    /// hollow and its own numbers, unless the model has changed or been hollowed since.
    fn land(&mut self, scene: &mut Scene) -> Option<Status> {
        let outcome = self.job.as_mut()?.poll()?;
        let job = self.job.take()?;
        let stamped = match outcome {
            StampOutcome::Stamped(stamped) => *stamped,
            StampOutcome::Failed(message) => return Some(Status::Error(message)),
        };
        let (taken, took) = job.taken();
        let changed = || Status::Error(tr!("job-model-changed", name = taken.name.title()));
        let Some(own) = (scene.get(taken.id))
            .filter(|object| object.hollow.stands_as(took))
            .map(|object| object.own.hollow.clone())
        else {
            return Some(changed());
        };
        if let Err(changed) = landing::take_off(scene, std::slice::from_ref(taken)) {
            return Some(Status::Error(changed));
        }
        let Stamped { piece, hollowed } = stamped;
        let mended = landing::mending(usize::from(piece.mended));
        let id = landing::place_piece(scene, taken.plate, taken.name.clone(), piece);
        if let Some(object) = scene.get_mut(id) {
            object.hollow = hollowed.hollow;
            object.own.hollow = own;
            // What it replaced may have stood on supports, which do not come with it.
            object.stand_on_plate();
        }
        self.reshelled |= hollowed.through.is_some();
        let said = tr!("text-done", name = taken.name.title());
        let cavity = hollowed.through.and_then(cavity_note);
        Some(Status::noted(
            said,
            mended.into_iter().chain(cavity).collect(),
        ))
    }

    /// Whether a stamp has carried a cavity onto a new surface since this was last asked.
    pub fn take_reshelled(&mut self) -> bool {
        std::mem::take(&mut self.reshelled)
    }

    pub fn is_busy(&self) -> bool {
        self.job.is_some()
    }

    /// Gives up on the stamp going, which leaves the model as it is.
    pub fn cancel(&mut self, status: &mut Status) {
        if self.job.take().is_some() {
            *status = Status::Info(tr!("text-cancelled"));
        }
    }
}

/// What the stage notice notes of a cavity a stamp kept under a thinner wall or cut again.
fn cavity_note(cavity: CavityThrough) -> Option<String> {
    match cavity {
        CavityThrough::Kept { thinnest_mm } => thinnest_mm.map(|thinnest_mm| {
            let thinnest = tr!("value-mm", value = format!("{thinnest_mm:.2}"));
            tr!("text-cavity-thinner", thinnest = thinnest)
        }),
        CavityThrough::CutAgain => Some(tr!("text-cavity-cut-again")),
    }
}

/// The whole label as one mesh, for the view to draw before it is stamped.
pub fn ghost_mesh(label: &Label) -> Mesh {
    let mut whole = Mesh::default();
    for prism in &label.prisms {
        whole.append(prism);
    }
    whole
}

fn font_of(family: &Family) -> Result<Font, TextError> {
    let (data, index) = match &family.source {
        Source::Bundled => (crate::ui::fonts::SANS.to_vec(), 0),
        Source::File { path, index } => (
            std::fs::read(path).map_err(|error| TextError::BadFont(error.to_string()))?,
            *index,
        ),
    };
    Font::new(Arc::new(data), index)
}

/// What the panel and the stage notice say about a label that cannot be made.
pub fn reason(error: &TextError) -> String {
    match error {
        TextError::BadFont(why) => tr!("text-bad-font", reason = why.clone()),
        TextError::MissingGlyph(character) => {
            tr!("text-missing-glyph", character = character.to_string())
        }
        TextError::Blank => tr!("text-blank"),
        TextError::BadSize { .. } => tr!("text-bad-size"),
        TextError::OffTheModel => tr!("text-off-the-model"),
    }
}

#[cfg(test)]
mod tests;
