//! The joint of the cut the Cut tool is set to, or of every cut into parts, drawn where it would
//! stand: what goes in, and what does not fit.

use std::sync::Arc;

use core_geometry::Transform;

use super::GHOST_OPACITY;
use crate::cut::parts::PartsStep;
use crate::job::{FitRead, FitShown};
use crate::panels::Window;
use crate::render::{Ghost, GhostShape};
use crate::ui::theme;
use crate::workspace::Tool;

/// How opaque the seam is drawn under the fixings put down on it.
const SEAM_OPACITY: f32 = 0.35;

fn shown<'a>(window: &'a Window) -> Option<&'a FitShown> {
    let scene = &window.doc.scene;
    scene
        .get(scene.selected()?)
        .filter(|object| object.visible)?;
    match window
        .tools
        .cut
        .fit()
        .filter(|_| *window.tool == Tool::Cut)?
    {
        FitRead::Fits(shown) => Some(shown),
        FitRead::Unjoined(_) | FitRead::Nothing => None,
    }
}

/// What goes in and what does not, each in its colour: seen faint through the model, or as
/// they stand where the model is itself seen through.
pub(super) fn ghosts(window: &Window) -> Vec<Ghost> {
    // The seam itself is seen while fixings are put down on it, and on the cut chosen.
    let seam = super::cut_spots::places(window);
    if let Some(shown) = shown(window) {
        return of_joint(window, shown, (seam, true));
    }
    let Some((parts, _)) = super::cut_parts::in_parts(window) else {
        return Vec::new();
    };
    // At the Cuts step only what does not go in, so a cut that needs a hand stands out.
    let joining = parts.step == PartsStep::Joints;
    let chosen = parts.cuts.chosen.filter(|_| joining);
    (parts.reads_shown().enumerate())
        .filter_map(|(index, read)| match read {
            FitRead::Fits(shown) => Some((index, shown)),
            FitRead::Unjoined(_) | FitRead::Nothing => None,
        })
        .flat_map(|(index, shown)| of_joint(window, shown, (chosen == Some(index), joining)))
        .collect()
}

/// One cut's joint, what goes in where `stands`, and its `seam` under it.
fn of_joint(window: &Window, shown: &FitShown, (seam, stands): (bool, bool)) -> Vec<Ghost> {
    let colors = theme::colors();
    let xray = window.view.options.xray;
    let seam = seam.then_some(&shown.face);
    let bodies = [
        (seam, theme::scene().cut_line.gamma_multiply(SEAM_OPACITY)),
        (shown.stands.as_ref().filter(|_| stands), colors.accent),
        (shown.refused.as_ref(), theme::scene().refused),
    ];
    (bodies.into_iter())
        .filter_map(|(mesh, colour)| {
            let mesh = Arc::clone(mesh?);
            Some(match xray {
                true => Ghost {
                    shape: GhostShape::Body {
                        mesh,
                        transform: Transform::default(),
                    },
                    colour,
                },
                false => Ghost {
                    shape: GhostShape::Inside { mesh },
                    colour: colour.gamma_multiply(GHOST_OPACITY),
                },
            })
        })
        .collect()
}
