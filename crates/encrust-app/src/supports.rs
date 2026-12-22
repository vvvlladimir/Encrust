use std::sync::Arc;

use core_engine::project::{AutoSizing, FIRST_GROUP, FillProfiles, Link, SupportState};
use core_geometry::{Mesh, Scalar, Vec2, Vec3};
use core_supports::{Part, ProjectSettings, Refused, SupportTree};
use printer_profiles::{AUTO_SIZES, AutoProfile, Catalogue, Raft, SupportProfile};
use serde::{Deserialize, Serialize};

mod fill;
mod follow;
mod groups;
mod inside;
mod run;
mod start;
pub use fill::{hanging_models, island_holds};
pub use groups::{held_in, own_raft_shown, with_own};
pub use run::BuiltTo;
pub use start::Only;

/// How many shapes an automatic run builds to: its sizes, and the one that steadies a part.
const SHAPES: usize = AUTO_SIZES + 1;

/// An automatic profile and the shapes it sizes supports into, lightest first.
pub type Sizing = (AutoProfile, [SupportProfile; SHAPES]);

/// How near a support has to stand to where the last one was placed to start a line from
/// it, millimetres: both are the same point put through the same matrix.
const LINE_START_MM: Scalar = 1e-3;

use crate::i18n::tr;
use crate::job::SupportJob;
use crate::scene::{ObjectId, Scene, SceneObject};

/// The group the Check tool stands island supports in, apart from the ones built by hand.
pub const ISLANDS_GROUP: &str = "Islands";
/// The group Check stands the supports of a weak neck in.
pub const NECKS_GROUP: &str = "Weak necks";

/// Whether a tree a hand has frozen stands inside the model's cavity: every tip of it does.
fn frozen_inside(object: &SceneObject, tree: &SupportTree) -> bool {
    let mut contacts = tree.contacts().peekable();
    contacts.peek().is_some() && contacts.all(|contact| object.holds_inside(contact))
}

/// Which side of a hollow model's wall an automatic run holds up: everything outside it,
/// or only its cavity; see `docs/decisions/0332`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Outside,
    Inside,
}

/// What a click on the model does with the Paint tool: stand a support, paint a fill, paint
/// where supports keep out, or take paint off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Placing {
    #[default]
    Point,
    Paint,
    Block,
    Erase,
}

impl Placing {
    pub fn label(self) -> String {
        match self {
            Self::Point => tr!("supports-placing-place"),
            Self::Paint => tr!("supports-placing-fill"),
            Self::Block => tr!("supports-placing-block"),
            Self::Erase => tr!("supports-placing-erase"),
        }
    }

    /// Whether this works the brush over a patch rather than on a single support.
    pub fn paints(self) -> bool {
        matches!(self, Self::Paint | Self::Block | Self::Erase)
    }

    /// Whether what it paints is the patch supports keep out of.
    pub fn blocks(self) -> bool {
        self == Self::Block
    }
}

/// A named set of supports built to one profile. A support carries the number of its
/// group, so retuning a group retunes every support in it; see `docs/decisions/0094`.
#[derive(Debug, Clone)]
pub struct SupportGroup {
    pub name: String,
    pub profile: SupportProfile,
    /// The saved profile it is built to, which it follows but for what the plate edited.
    pub link: Option<Link>,
    /// Left out of the view, though not out of the print: a way to see past one kind of
    /// support to another.
    pub hidden: bool,
}

impl SupportGroup {
    /// Whether Check made it to answer an issue, so a run building supports leaves it be.
    pub(crate) fn answers_check(&self) -> bool {
        self.name == ISLANDS_GROUP || self.name == NECKS_GROUP
    }
}

/// One piece of one frozen support: what the Edit mode selects, shows picked and carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Picked {
    pub id: crate::scene::ObjectId,
    /// Which of the object's frozen trees, which is stable until it is taken away.
    pub frozen: usize,
    pub part: Part,
}

/// A drag carrying what is picked, measured from where it was taken hold of (ADR 0435).
#[derive(Debug, Clone)]
pub struct Carry {
    /// The point of the part the cursor took, on the drag's plane, plate mm.
    pub from: Vec3,
    /// How far the supports stand carried in the scene, plate mm: the last place they may stand.
    pub taken: Vec3,
    /// How far the cursor last asked them to go, or where for a lone tip, plate mm; NaN before
    /// it has asked.
    pub aimed: Vec3,
    /// Level with the plate rather than square to the camera: Alt is held.
    pub level: bool,
    /// The frozen supports of each object held on, as they stood when the drag began.
    pub before: Vec<(ObjectId, Vec<SupportTree>)>,
    /// What the last step moved on each object, each tree with its index, model space: a foot
    /// keeps to what it stood on there, so a drag does not flicker between plate and model.
    pub last: Vec<(ObjectId, Vec<(usize, SupportTree)>)>,
    /// What is held where the cursor puts it, plate coordinates, drawn while it is lifted.
    pub shown: Option<Arc<Mesh>>,
    /// The group whose tint `shown` is drawn in.
    pub group: u16,
    /// Why the model refuses where the cursor puts it: `shown` is drawn as refused, and the scene
    /// keeps them where they last could stand.
    pub refused: Option<Refused>,
}

/// What the Supports tool places with, and the automatic run it has going.
#[derive(Debug)]
pub struct SupportTool {
    /// The active group's numbers, which the panel's fields edit in place. They are
    /// written back into `groups` whenever another group is chosen.
    pub profile: SupportProfile,
    /// Every group on the plate, the first of which everything falls back to.
    pub groups: Vec<SupportGroup>,
    /// Which group new supports join, and whose numbers `profile` is holding.
    pub active: u16,
    /// The parts the Edit mode is working on. Several at once: a drag carries all of
    /// them by the same step.
    pub picked: Vec<Picked>,
    /// The drag carrying what is picked, while one is going.
    pub carry: Option<Carry>,
    pub placing: Placing,
    /// Radius of the brush, millimetres of plate.
    pub brush_radius_mm: Scalar,
    /// How far a surface may turn from the face that was clicked and still be painted
    /// with it, degrees.
    pub flood_angle_deg: Scalar,
    pub fill: ProjectSettings,
    /// The saved profiles a fill builds its rim and its inside to, or the group in hand.
    pub fill_profiles: FillProfiles,
    /// Which side of a hollow model's wall the run going holds up.
    side: Side,
    /// How far apart a line of supports drawn with shift stands, millimetres.
    pub inline_spacing_mm: Scalar,
    /// The support Place last put down, in its model's own space: where a line drawn with
    /// shift starts from. See `docs/decisions/0330`.
    pub last_placed: Option<(ObjectId, Vec3)>,
    /// The brush has hold of the pointer: the press that started this drag landed on a
    /// model, so the stroke paints instead of turning the camera.
    pub stroke: bool,
    /// Where the brush was last put down, in panel points, so that a fast drag is painted
    /// as the line it drew rather than as the frames it was sampled on.
    pub last_daub: Option<Vec2>,
    pub job: Option<SupportJob>,
    /// The automatic profile the panel's list has chosen in place of a support profile,
    /// or `None` while a run places to the group in hand. See `docs/decisions/0325`.
    pub auto: Option<AutoProfile>,
    /// The automatic profile set aside while supports are built to the group in hand, so
    /// that sizing turned back on finds its numbers as they were left.
    parked_auto: Option<AutoProfile>,
    /// What the run going sizes its supports by, and the shapes it sizes them into.
    sizing: Option<Sizing>,
    /// The groups the run going grows again: what stands in them goes when it lands.
    regrowing: Vec<u16>,
    /// The raft every model stands on that has none of its own. A raft is one slab under
    /// a part, so it is the part's and the plate's, not any one group's; see ADR 0253.
    pub raft: Raft,
    /// A saved profile the panel's list has just had chosen, until a group has taken it up.
    pub chosen: Option<Link>,
    /// The picker asked for the group in hand to take up its profile as saved now.
    pub latest_asked: bool,
    /// The catalogue as the plate last followed it.
    known: follow::Known,
}

impl Default for SupportTool {
    fn default() -> Self {
        let state = SupportState::default();
        Self {
            profile: SupportProfile::default(),
            groups: state
                .groups
                .into_iter()
                .map(|group| SupportGroup {
                    name: group.name,
                    profile: group.profile,
                    link: group.link,
                    hidden: false,
                })
                .collect(),
            active: state.active,
            picked: Vec::new(),
            carry: None,
            placing: Placing::default(),
            brush_radius_mm: state.brush_radius_mm,
            flood_angle_deg: state.flood_angle_deg,
            fill: state.fill,
            fill_profiles: state.fill_profiles,
            side: Side::Outside,
            inline_spacing_mm: state.inline_spacing_mm,
            last_placed: None,
            stroke: false,
            last_daub: None,
            job: None,
            auto: None,
            parked_auto: None,
            sizing: None,
            regrowing: Vec::new(),
            raft: SupportProfile::default().raft,
            chosen: None,
            latest_asked: false,
            known: follow::Known::default(),
        }
    }
}

impl SupportTool {
    /// Why Grow is greyed out, or `None` when it is not: it waits for a pick (ADR 0485).
    pub fn blocker(&self, scene: &Scene) -> Option<String> {
        if scene.target_count() == 0 {
            return Some(tr!("supports-nothing-visible"));
        }
        if !scene.has_selection() {
            return Some(match crate::ui::by_fingers() {
                true => tr!("supports-pick-a-model-touch"),
                false => tr!("supports-pick-a-model"),
            });
        }
        None
    }

    /// Where a line of supports drawn on object `id` starts, in plate coordinates: the last
    /// support placed, if it was placed on that model and still stands there. One undone,
    /// taken away or left on a scene since replaced is no start.
    pub fn line_start(&self, scene: &Scene, id: ObjectId) -> Option<Vec3> {
        let (on, contact) = self.last_placed?;
        let object = scene.get(id).filter(|_| on == id)?;
        let supports = &object.supports;
        let mut standing = supports
            .points()
            .iter()
            .map(|point| point.contact)
            .chain(supports.frozen().iter().flat_map(SupportTree::contacts));
        standing
            .any(|at| at.distance_squared(contact) < LINE_START_MM * LINE_START_MM)
            .then(|| object.transform.to_matrix().transform_point3(contact))
    }

    /// Starts a plate nothing was ever chosen for and nothing stands on with the automatic
    /// profile; done where the undo stack starts, as that is not an edit.
    pub fn start_automatic_unless_chosen(&mut self, scene: &Scene, catalogue: &Catalogue) {
        let supported = scene
            .objects()
            .iter()
            .any(|object| !object.supports.is_empty());
        if self.sizing().is_none() && !supported {
            self.set_automatic(true, catalogue);
        }
    }

    /// Sizes supports by what they hold, or builds them to the group in hand. Turned on,
    /// it takes up the automatic profile last set aside, else the first `catalogue` ships.
    pub fn set_automatic(&mut self, on: bool, catalogue: &Catalogue) {
        if on == self.auto.is_some() {
            return;
        }
        if on {
            self.auto = self
                .parked_auto
                .take()
                .or_else(|| catalogue.autos().next().map(|entry| entry.profile.clone()));
        } else {
            self.parked_auto = self.auto.take();
        }
    }

    /// The automatic profile in hand or set aside, as a project and the undo stack keep it.
    pub fn sizing(&self) -> Option<AutoSizing> {
        let (on, profile) = match (&self.auto, &self.parked_auto) {
            (Some(profile), _) => (true, profile),
            (None, Some(profile)) => (false, profile),
            (None, None) => return None,
        };
        Some(AutoSizing {
            on,
            profile: profile.clone(),
        })
    }

    /// Takes up automatic sizing as `sizing` left it, or none chosen at all.
    pub fn set_sizing(&mut self, sizing: Option<AutoSizing>) {
        (self.auto, self.parked_auto) = match sizing {
            Some(AutoSizing { on: true, profile }) => (Some(profile), None),
            Some(AutoSizing { on: false, profile }) => (None, Some(profile)),
            None => (None, None),
        };
    }
}

#[cfg(test)]
pub(crate) mod tests;
