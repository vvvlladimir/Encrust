use egui::{Align2, Id, Rect, vec2};

use crate::i18n::tr;
use crate::panels::{Window, frame_view, set_orthographic};
use crate::shortcuts::{self, Action};
use crate::ui::theme;
use crate::ui::{card, icon, icon_button, icon_toggle};
use crate::workspace::SupportsView;

const ID: &str = "view-tools";

/// How big the card was last drawn, nothing before its first frame.
pub fn size(ctx: &egui::Context) -> egui::Vec2 {
    let drawn = ctx.memory(|memory| memory.area_rect(Id::new(ID)));
    drawn.map_or(egui::Vec2::ZERO, |card| card.size())
}

/// The bottom right of the viewport, beside this plate's card: how the viewport is looked
/// at. Answers where the card stands.
pub fn ui(ui: &egui::Ui, window: &mut Window, viewport: Rect) -> Rect {
    egui::Area::new(Id::new(ID))
        .order(egui::Order::Middle)
        .fixed_pos(viewport.right_bottom())
        .pivot(Align2::RIGHT_BOTTOM)
        .constrain_to(viewport)
        .show(ui.ctx(), |ui| {
            card()
                .inner_margin(theme::TOOLBAR_PAD)
                .show(ui, |ui| view_tools(ui, window));
        })
        .response
        .rect
}

/// What the viewport draws besides the models, and how to point the camera at them.
fn view_tools(ui: &mut egui::Ui, window: &mut Window) {
    ui.spacing_mut().item_spacing = vec2(theme::ICON_GAP, theme::ICON_GAP);
    ui.vertical(|ui| {
        if icon_button(ui, icon::FRAME, &shortcuts::tooltip(Action::FrameView)).clicked() {
            frame_view(&window.doc.scene, &window.doc.plate, window.view);
        }
        let grid = &mut window.view.options.grid;
        if icon_toggle(ui, icon::GRID, &tr!("menu-plate-grid"), *grid).clicked() {
            *grid = !*grid;
        }
        let xray = &mut window.view.options.xray;
        if icon_toggle(ui, icon::XRAY, &tr!("menu-xray"), *xray).clicked() {
            *xray = !*xray;
        }
        supports_button(ui, &mut window.view.options.supports);
        let render = &mut window.view.options.render;
        if icon_toggle(ui, icon::RENDER, &tr!("menu-render"), *render).clicked() {
            *render = !*render;
        }
        let flat = window.view.camera.orthographic;
        let projection = if flat {
            icon::ORTHOGRAPHIC
        } else {
            icon::PERSPECTIVE
        };
        if icon_toggle(ui, projection, &tr!("menu-orthographic"), flat).clicked() {
            set_orthographic(window.view, !flat);
        }
    });
}

/// One square stepping the supports from whole to tips to contacts; lit off whole.
fn supports_button(ui: &mut egui::Ui, supports: &mut SupportsView) {
    let (glyph, tooltip) = match supports {
        SupportsView::Whole => (icon::SUPPORTS, tr!("view-supports-whole")),
        SupportsView::Tips => (icon::SUPPORT_TIPS, tr!("view-supports-tips")),
        SupportsView::Contacts => (icon::SUPPORT_CONTACTS, tr!("view-supports-contacts")),
    };
    let lit = *supports != SupportsView::Whole;
    if icon_toggle(ui, glyph, &tooltip, lit).clicked() {
        *supports = supports.next();
    }
}
