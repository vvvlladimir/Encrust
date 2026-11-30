//! The joint of the cut the Cut tool is set to, drawn where it would stand: what goes in, and
//! what does not fit.

use std::sync::Arc;

use core_geometry::Transform;

use crate::job::{FitRead, FitShown};
use crate::panels::Window;
use crate::render::{Ghost, GhostShape};
use crate::ui::theme;
use crate::workspace::Tool;

fn shown<'a>(window: &'a Window) -> Option<&'a FitShown> {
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

/// Whether there is a joint to see inside the model.
pub(super) fn shows(window: &Window) -> bool {
    shown(window).is_some_and(|shown| shown.stands.is_some() || shown.refused.is_some())
}

/// What goes in and what does not, each in its colour.
pub(super) fn ghosts(window: &Window) -> Vec<Ghost> {
    let Some(shown) = shown(window) else {
        return Vec::new();
    };
    let colors = theme::colors();
    let bodies = [
        (&shown.stands, colors.accent),
        (&shown.refused, colors.danger),
    ];
    (bodies.into_iter())
        .filter_map(|(mesh, colour)| {
            Some(Ghost {
                shape: GhostShape::Body {
                    mesh: Arc::clone(mesh.as_ref()?),
                    transform: Transform::default(),
                },
                colour,
            })
        })
        .collect()
}
