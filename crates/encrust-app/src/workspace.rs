pub use core_engine::project::Array;
use core_geometry::Scalar;

use crate::i18n::tr;
use crate::ui::{icon, theme};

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
}
