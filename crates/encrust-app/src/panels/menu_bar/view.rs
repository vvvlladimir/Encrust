//! The View menu: framing, the camera as a choice of two, what is drawn over the plate, and
//! the sheet of keys.

use super::{Entry, Item, Role};
use crate::i18n::tr;
use crate::panels::Window;
use crate::shortcuts::Action;
use crate::ui::icon;
use crate::workspace::{SupportsView, ViewOptions};

pub(super) fn entries(window: &Window) -> Vec<Entry> {
    let options = &window.view.options;
    let frame = Item::action(Some(icon::FRAME), tr!("menu-frame-view"), Action::FrameView);
    let label = Action::HomeView.label();
    let home = Item::action(Some(icon::HOME), label, Action::HomeView);
    let mut entries = vec![frame.into(), home.into(), Entry::Rule];
    entries.extend(camera(window.view.camera.orthographic));
    entries.extend([
        Entry::Rule,
        Entry::Group(tr!("menu-show")),
        Item::new(None, tr!("action-all-plates"), |_, window| {
            crate::panels::toggle_all_plates(window);
        })
        .ticked(options.all_plates)
        .into(),
        toggle(tr!("menu-plate-grid"), options, |options| &mut options.grid),
        toggle(tr!("menu-xray"), options, |options| &mut options.xray),
        toggle(tr!("menu-render"), options, |options| &mut options.render),
        toggle(tr!("menu-depth-of-field"), options, |options| {
            &mut options.depth_of_field
        }),
        Entry::Rule,
    ]);
    entries.extend(supports(options.supports));
    entries.push(Entry::Rule);
    if crate::ui::has_keys() {
        let sheet = Item::action(Some(icon::KEYBOARD), tr!("shortcuts-title"), Action::Sheet);
        entries.push(sheet.role(Role::Help).into());
    }
    #[cfg(target_arch = "wasm32")]
    if crate::web::is_narrow() {
        let source = Item::new(None, tr!("bar-source"), |ctx, _| {
            ctx.open_url(egui::OpenUrl::new_tab(crate::panels::title_bar::SOURCE));
        });
        entries.push(source.into());
    }
    entries
}

fn camera(orthographic: bool) -> [Entry; 3] {
    let choice = |label, flat| {
        Item::new(None, label, move |_, window| {
            crate::panels::set_orthographic(window.view, flat);
        })
        .ticked(orthographic == flat)
        .into()
    };
    [
        Entry::Group(tr!("menu-camera")),
        choice(tr!("menu-camera-perspective"), false),
        choice(tr!("menu-camera-orthographic"), true),
    ]
}

/// A setting of the view, ticked while it is on.
fn toggle(label: String, options: &ViewOptions, of: fn(&mut ViewOptions) -> &mut bool) -> Entry {
    let mut now = *options;
    let on = *of(&mut now);
    Item::new(None, label, move |_, window| {
        let setting = of(&mut window.view.options);
        *setting = !*setting;
    })
    .ticked(on)
    .into()
}

/// How the supports are drawn, as a choice of three (ADR 0503).
fn supports(drawn: SupportsView) -> [Entry; 4] {
    let choice = |label, view| {
        Item::new(None, label, move |_, window| {
            window.view.options.supports = view;
        })
        .ticked(drawn == view)
        .into()
    };
    [
        Entry::Group(tr!("menu-supports")),
        choice(tr!("menu-supports-whole"), SupportsView::Whole),
        choice(tr!("menu-supports-tips"), SupportsView::Tips),
        choice(tr!("menu-supports-contacts"), SupportsView::Contacts),
    ]
}
