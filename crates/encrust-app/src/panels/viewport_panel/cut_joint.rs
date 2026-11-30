//! The joint of the cut the Cut tool is set to, drawn where it would stand: what goes in, and
//! what does not fit.

use std::sync::Arc;

use core_geometry::Transform;

use super::GHOST_OPACITY;
use crate::job::{FitRead, FitShown};
use crate::panels::Window;
use crate::render::{Ghost, GhostShape};
use crate::ui::theme;
use crate::workspace::Tool;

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
    let Some(shown) = shown(window) else {
        return Vec::new();
    };
    let colors = theme::colors();
    let xray = window.view.options.xray;
    let bodies = [
        (&shown.stands, colors.accent),
        (&shown.refused, colors.danger),
    ];
    (bodies.into_iter())
        .filter_map(|(mesh, colour)| {
            let mesh = Arc::clone(mesh.as_ref()?);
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
