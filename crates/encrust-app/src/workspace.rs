pub use core_engine::project::Array;
use core_geometry::Scalar;

use crate::i18n::tr;
use crate::ui::{icon, is_short, theme};

/// What the window is doing with the plate: laying it out, or looking at the layers it
/// will print. The layer strip's views switch it: the model alone is Prepare, the model
/// beside its layer and the layer alone are Preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Prepare,
    Preview,
}

/// What a click in the viewport does, and what the inspector under the rail shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tool {
    /// Picking models and placing what is picked; the rail calls it Select.
    #[default]
    Position,
    Measure,
    /// Finding what is wrong with a mesh and repairing it, by one of several methods.
    Repair,
    Hollow,
    Drain,
    Cut,
    Relief,
    /// Growing supports automatically, and picking the parts of those already standing.
    Supports,
    /// Placing supports by hand, painting where they go and where they must not: a mode
    /// of the Supports card, not a button of the rail.
    Paint,
    /// The shape of one support, part by part: a mode of the Supports card as well.
    Shape,
    Check,
    /// A form rather than a tool: opened from the top bar, never from the rail.
    PrintSettings,
}

impl Tool {
    /// The groups of the rail, in the order it draws them, with a rule between each; see
    /// `docs/decisions/0218`, `0348` and `0354`.
    pub const RAIL: [&'static [Self]; 3] = [
        &[Self::Position, Self::Measure],
        &[
            Self::Repair,
            Self::Hollow,
            Self::Drain,
            Self::Cut,
            Self::Relief,
            Self::Supports,
        ],
        &[Self::Check],
    ];

    /// The tool whose card and rail button this one is shown under: Paint and Shape are
    /// modes of the Supports card. See `docs/decisions/0336`.
    pub fn card(self) -> Self {
        match self {
            Self::Paint | Self::Shape => Self::Supports,
            other => other,
        }
    }

    /// Every variant, which is what a test walks to prove none was left unplaced.
    #[cfg(test)]
    pub const ALL: [Self; 12] = [
        Self::Position,
        Self::Measure,
        Self::Repair,
        Self::Hollow,
        Self::Drain,
        Self::Cut,
        Self::Relief,
        Self::Supports,
        Self::Paint,
        Self::Shape,
        Self::Check,
        Self::PrintSettings,
    ];

    /// The tools of the rail, left to right.
    pub fn on_rail() -> impl Iterator<Item = Self> {
        Self::RAIL.into_iter().flatten().copied()
    }

    pub fn label(self) -> String {
        match self {
            Self::Position => tr!("tool-select"),
            Self::Measure => tr!("tool-measure"),
            Self::Repair => tr!("tool-repair"),
            Self::Hollow => tr!("tool-hollow"),
            Self::Drain => tr!("tool-drain"),
            Self::Cut => tr!("tool-cut"),
            Self::Relief => tr!("tool-relief"),
            Self::Supports => tr!("tool-supports"),
            Self::Paint => tr!("tool-paint"),
            Self::Shape => tr!("tool-shape"),
            Self::Check => tr!("tool-check"),
            Self::PrintSettings => tr!("tool-print-settings"),
        }
    }

    pub fn glyph(self) -> &'static str {
        match self {
            Self::Position => icon::SELECT,
            Self::Measure => icon::MEASURE,
            Self::Repair => icon::REPAIR,
            Self::Hollow => icon::HOLLOW,
            Self::Drain => icon::DRAIN,
            Self::Cut => icon::CUT,
            Self::Relief => icon::RELIEF,
            Self::Supports => icon::SUPPORTS,
            Self::Paint => icon::PAINT,
            Self::Shape => icon::SHAPE,
            Self::Check => icon::CHECK,
            Self::PrintSettings => icon::PARAMETERS,
        }
    }

    /// Whether the plate is shaded by what needs holding up while this tool is in hand.
    pub fn shows_overhangs(self) -> bool {
        matches!(self, Self::Supports | Self::Paint)
    }
}

/// Where the viewport cuts the plate's contents, so that the layer strip under the stage
/// reads as a section through the part rather than as a layer counter alone.
///
/// Only the Prepare mode keeps its top height here. The Preview mode cuts at the layer it
/// is showing, which the preview already owns; see `docs/decisions/0061`. The floor is one
/// height for both modes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Section {
    /// Height above the plate, millimetres, or `None` while the whole model is drawn.
    pub height_mm: Option<Scalar>,
    /// Height below which the model is cut away, millimetres, or `None` while it is drawn
    /// down to the plate.
    pub floor_mm: Option<Scalar>,
    /// Whether the cut is running up the model on its own, which is what Play does in
    /// this mode.
    pub playing: bool,
}

/// What the window shows besides the models.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewOptions {
    pub grid: bool,
    /// Whether the models are drawn seen through, so a cavity and what stands in it can be
    /// looked into. The view tools and the View menu are the only things that turn it on;
    /// see ADR 0190, 0198.
    pub xray: bool,
    /// Whether the plate is drawn as it will be printed: resin colour, layers and references
    /// of known size. The view tools and the View menu are the only things that turn it on.
    pub render: bool,
    /// How the supports are drawn; the view tools step through it (ADR 0503).
    pub supports: SupportsView,
    /// Whether the render view at rest blurs what stands off the point the camera turns
    /// about, as a lens focused on it does. The View menu turns it on.
    pub depth_of_field: bool,
    /// Whether every plate of the project is drawn in a row beside the one in front; off,
    /// only the plate in front is (ADR 0498).
    pub all_plates: bool,
    /// Whether the open tool's inspector is unfolded beside the rail.
    pub inspector: bool,
    /// How the cards are folded while the window is too small for them all, `None` in a wide
    /// one (ADR 0514).
    pub narrow: Option<Narrow>,
    /// Whether the sheet of keys is up over the window.
    pub sheet: bool,
    /// Whether the Find palette is up over the window.
    pub find: bool,
    /// Whether the window has left the start page, which it does once for good.
    pub started: bool,
    /// Whether Preview gives the whole stage to the layer mask rather than half of it.
    pub mask_only: bool,
    /// Whether Preview's column shows the issues found in the stack instead of the layer.
    pub issues: bool,
    /// Width of the plate panel and of the inspector, points, kept between runs: a column
    /// that sized itself to its contents would jump whenever a tool changed.
    pub plate_w: f32,
    /// `None` until dragged: `theme::INSPECTOR_W` (ADR 0382).
    pub inspector_w: Option<f32>,
    /// Where Preview divides the model from the mask, as a fraction of the stage's width
    /// from its left. Remembered between runs.
    pub mask_split: f32,
}

/// What a narrow or low window folds: at most one of the inspector and the models card is out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Narrow {
    /// Whether the models card is out over the stage.
    pub models: bool,
    /// Whether the inspector was unfolded in the wide window, to stand so in it again.
    pub inspector_before: bool,
    /// Whether the window is a phone's width, the cards then a sheet over its foot.
    pub phone: bool,
    /// Whether that sheet is drawn up tall rather than half the stage.
    pub tall: bool,
}

/// How the viewport draws the supports: a view only, never the project or the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SupportsView {
    /// Whole from above the plate; from under it, as [`Self::Tips`].
    #[default]
    Whole,
    /// Each tip's head alone, from its contact out to its neck.
    Tips,
    /// A ball on each contact and a line along the way its tip leaves the model, from
    /// above and under the plate alike.
    Contacts,
}

impl SupportsView {
    /// The one the view tools' button steps to.
    pub fn next(self) -> Self {
        match self {
            Self::Whole => Self::Tips,
            Self::Tips => Self::Contacts,
            Self::Contacts => Self::Whole,
        }
    }

    /// What it comes to seen by `camera`: from under the plate the whole supports stand
    /// between the eye and the underside, so only their tips are drawn (ADR 0503).
    pub fn seen_by(self, camera: &crate::camera::OrbitCamera) -> Self {
        match self {
            Self::Whole if camera.eye().z < 0.0 => Self::Tips,
            other => other,
        }
    }
}

impl ViewOptions {
    /// Folds the cards as a `stage` of this size under the top bar needs them. A `tool` in use keeps its
    /// inspector out; one put out since the last frame takes the models card's place.
    pub fn fit(&mut self, stage: egui::Vec2, tool: Tool) {
        let small = stage.x < theme::WIDE_W || is_short(stage.y);
        match (&mut self.narrow, small) {
            (None, true) => {
                self.narrow = Some(Narrow {
                    models: false,
                    inspector_before: self.inspector,
                    ..Narrow::default()
                });
                self.inspector &= tool != Tool::Position;
            }
            (Some(narrow), false) => {
                self.inspector |= narrow.inspector_before;
                self.narrow = None;
            }
            (Some(narrow), true) => narrow.models &= !self.inspector,
            (None, false) => {}
        }
        if let Some(narrow) = &mut self.narrow {
            narrow.phone = stage.x < theme::PHONE_W;
            narrow.tall &= self.inspector || narrow.models;
        }
    }

    /// Whether a sheet over the window holds the pointer, so the plate under it takes none.
    pub fn modal(&self) -> bool {
        self.sheet || self.find
    }
}

impl Default for ViewOptions {
    fn default() -> Self {
        Self {
            grid: true,
            xray: false,
            render: false,
            supports: SupportsView::Whole,
            depth_of_field: false,
            all_plates: false,
            inspector: true,
            narrow: None,
            sheet: false,
            find: false,
            started: false,
            mask_only: false,
            issues: false,
            plate_w: theme::SCENE_W,
            inspector_w: None,
            mask_split: theme::MASK_SPLIT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::layout::phone::SHORT_H;

    #[test]
    fn every_tool_has_its_own_glyph_and_name() {
        for (index, tool) in Tool::ALL.iter().enumerate() {
            for other in &Tool::ALL[index + 1..] {
                assert_ne!(tool.glyph(), other.glyph());
                assert_ne!(tool.label(), other.label());
            }
        }
    }

    /// A variant added and not placed would silently never be reachable; the print
    /// settings are opened from the top bar, and the modes of a card from that card.
    #[test]
    fn every_tool_with_a_card_of_its_own_is_on_the_rail() {
        for tool in Tool::ALL {
            let on_rail = Tool::on_rail().any(|placed| placed == tool);
            assert_eq!(
                on_rail,
                tool != Tool::PrintSettings && tool.card() == tool,
                "{} is in the wrong place",
                tool.label()
            );
        }
    }

    const WIDE: egui::Vec2 = egui::vec2(theme::WIDE_W, SHORT_H);
    const NARROW: egui::Vec2 = egui::vec2(500.0, 800.0);

    /// BUG: in a quarter of a 1080 screen the models card covered Prepare for print.
    #[test]
    fn a_wide_window_too_low_for_every_card_shows_one_at_a_time() {
        let mut options = ViewOptions::default();
        options.fit(WIDE - egui::vec2(0.0, 1.0), Tool::Position);
        assert!(options.narrow.is_some_and(|narrow| !narrow.phone));
    }

    #[test]
    fn a_window_made_narrow_folds_the_inspector_and_wide_again_puts_it_back() {
        let mut options = ViewOptions::default();
        options.fit(WIDE, Tool::Position);
        assert!(options.inspector && options.narrow.is_none(), "still wide");
        options.fit(WIDE - egui::vec2(1.0, 0.0), Tool::Position);
        assert!(!options.inspector, "no tool in use, nothing out");
        options.fit(WIDE, Tool::Position);
        assert!(options.inspector && options.narrow.is_none());
    }

    #[test]
    fn a_tool_in_use_keeps_its_inspector_in_a_narrow_window() {
        let mut options = ViewOptions::default();
        options.fit(NARROW, Tool::Hollow);
        assert!(options.inspector);
    }

    #[test]
    fn the_inspector_takes_the_place_of_the_models_card() {
        let mut options = ViewOptions::default();
        options.fit(NARROW, Tool::Position);
        options
            .narrow
            .as_mut()
            .expect("500 points are narrow")
            .models = true;
        options.fit(NARROW, Tool::Position);
        assert!(options.narrow.is_some_and(|narrow| narrow.models));
        options.inspector = true;
        options.fit(NARROW, Tool::Position);
        assert!(options.narrow.is_some_and(|narrow| !narrow.models));
    }
}
