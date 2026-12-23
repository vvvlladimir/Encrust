//! The Settings window: support profiles, Hollow and Drain presets, behaviour and updates,
//! a page each. See `docs/decisions/0233`, `docs/design/profiles.md`.

mod appearance;
mod compensation;
mod confirm;
mod general;
mod jump;
pub(super) mod machines;
mod presets;
mod printer;
mod profile_files;
mod recipes;
#[cfg(all(test, feature = "snapshots"))]
pub(crate) use recipes::unfold as unfold_recipe_steps;
mod resin;
mod supports;
mod unsaved;
mod updates;

use egui::{Align, Layout, Ui, vec2};
use printer_profiles::Kind;

use crate::i18n::tr;
use crate::panels::Window;
use crate::settings::{Leaving, Section};
use crate::status::Status;
use crate::ui::theme::layout::settings::BLOCK_PAD;
pub(super) use crate::ui::theme::layout::settings::{FIND_GAP, GROUP_GAP};
use crate::ui::window_frame as frame;
use crate::ui::{
    Inline, NAV_ROW_H, NavAside, chooser_group, find_line, hairline, icon, icon_button,
    inline_button, nav_row, theme,
};
use crate::ui::{bar_button, heading_button, on_phone};
use crate::ui::{page_title, page_trail};
use frame::{Asked, Pane, child, scrolled, with_header};
pub(super) use profile_files::{ask_for_profile, export_profile, export_text, forget_profile};
pub use profile_files::{import_dropped, import_profile};

/// The window, while it is open, and the question over it, which may be asked without it.
pub fn window(ctx: &egui::Context, window: &mut Window) {
    if window.machine.settings.open {
        let asked = frame::show(
            ctx,
            "settings",
            (icon::SETTINGS, &tr!("settings-title")),
            window.machine.settings.pane,
            |ui, list, side| {
                pages(
                    &mut child(ui, list.shrink2(vec2(theme::PANEL_PAD, theme::SECTION_GAP))),
                    window,
                );
                page(ui, side, window);
            },
        );
        match asked {
            Some(Asked::Close) => leave(window, Leaving::Close),
            // A phone steps out of an open form before it leaves the page.
            Some(Asked::Back) if editing(&window.machine.settings).is_some() => {
                leave(window, Leaving::Back);
            }
            Some(Asked::Back) => window.machine.settings.pane = Pane::List,
            None => {}
        }
    }
    ask(ctx, window);
}

/// The pages down the left under their group names, narrowed by the line over them: the
/// profiles, the window's own, then help; at the list's foot the window the rest lives in.
fn pages(ui: &mut Ui, window: &mut Window) {
    ui.spacing_mut().item_spacing.y = theme::ICON_GAP;
    find_line(ui, &mut window.machine.settings.find, &tr!("settings-find"));
    ui.add_space(FIND_GAP);
    let room = ui.available_height();
    egui::ScrollArea::vertical()
        .id_salt("settings-list")
        .auto_shrink([false, false])
        .show(ui, |ui| sections(ui, window, room));
}

/// The pages themselves in `room` points of height, more of them scrolled.
fn sections(ui: &mut Ui, window: &mut Window, room: f32) {
    let top = ui.cursor().top();
    let find = window.machine.settings.find.to_lowercase();
    let groups = [
        (tr!("settings-group-profiles"), &Section::PROFILES[..]),
        (tr!("settings-group-window"), &Section::OWN[..]),
    ];
    for (index, (name, group)) in groups.into_iter().enumerate() {
        let shown: Vec<Section> = group
            .iter()
            .copied()
            .filter(|section| matches(*section, &find))
            .collect();
        if shown.is_empty() {
            continue;
        }
        if index > 0 {
            ui.add_space(GROUP_GAP);
        }
        chooser_group(ui, &name);
        for section in shown {
            let active = window.machine.settings.section == section;
            let aside = aside_of(window, section);
            if nav_row(ui, section_icon(section), &section.label(), active, aside).clicked() {
                leave(window, Leaving::Turn(section));
            }
        }
    }
    // The keys are a window of their own, which `?` reaches from anywhere; see ADR 0386.
    let keys = tr!("settings-shortcuts");
    if crate::ui::has_keys() && keys.to_lowercase().contains(&find) {
        ui.add_space(GROUP_GAP);
        chooser_group(ui, &tr!("settings-group-help"));
        if nav_row(ui, icon::KEYBOARD, &keys, false, NavAside::Elsewhere).clicked() {
            leave(window, Leaving::Keys);
        }
    }
    let used = ui.cursor().top() - top;
    ui.add_space((room - used - NAV_ROW_H).max(0.0));
    let machines = tr!("machines-title");
    if nav_row(ui, icon::PRINTER, &machines, false, NavAside::Elsewhere).clicked() {
        leave(window, Leaving::Machines);
    }
}

/// Goes where `to` leads, once the question over unsaved edits, if any, is answered.
fn leave(window: &mut Window, to: Leaving) {
    if window.machine.settings.leave(to) {
        arrive(window, to);
    }
}

/// What leaving for `to` opens beyond the window it closes.
fn arrive(window: &mut Window, to: Leaving) {
    match to {
        Leaving::Keys => window.view.options.sheet = true,
        Leaving::Machines => crate::panels::open_machines(window.machine),
        Leaving::Back | Leaving::Close | Leaving::Turn(_) => {}
    }
}

/// Whether a page answers what was typed: by its name, or by a setting it holds.
fn matches(section: Section, find: &str) -> bool {
    if find.is_empty() {
        return true;
    }
    let words = match section {
        Section::Appearance => tr!("settings-words-appearance"),
        Section::General => tr!("settings-words-general"),
        Section::Updates => tr!("settings-words-updates"),
        Section::Supports | Section::Hollow | Section::Drain | Section::Recipes => String::new(),
    };
    format!("{} {words}", section.label())
        .to_lowercase()
        .contains(find)
}

/// What a page's row carries at its right: how many profiles it lists, or that a release
/// waits on Updates.
fn aside_of(window: &Window, section: Section) -> NavAside {
    let catalogue = &window.machine.slicing.catalogue;
    match section {
        Section::Supports => {
            let by_hand = catalogue
                .supports()
                .filter(|entry| !catalogue.is_auto_shape(&entry.id))
                .count();
            NavAside::Count(catalogue.autos().count() + by_hand)
        }
        Section::Hollow => NavAside::Count(catalogue.presets(Kind::Hollow).count()),
        Section::Drain => NavAside::Count(catalogue.presets(Kind::Drain).count()),
        Section::Recipes => NavAside::Count(window.tools.prepare.library.listed(catalogue).len()),
        Section::Updates if window.machine.updates.waiting().is_some() => NavAside::Waiting,
        Section::Appearance | Section::General | Section::Updates => NavAside::None,
    }
}

fn section_icon(section: Section) -> &'static str {
    match section {
        Section::Supports => icon::SUPPORTS,
        Section::Hollow => icon::HOLLOW,
        Section::Drain => icon::DRAIN,
        Section::Recipes => icon::PREPARE,
        Section::Appearance => icon::APPEARANCE,
        Section::General => icon::GENERAL,
        Section::Updates => icon::UPDATE,
    }
}

/// The open page under its name, and what the name's row offers for it.
fn page(ui: &mut Ui, side: egui::Rect, window: &mut Window) {
    let section = window.machine.settings.section;
    let (mut head, content) = with_header(ui, side);
    let pressed = match editing(&window.machine.settings) {
        Some(open) => form_heading(&mut head, &open, section),
        None => heading(&mut head, section),
    };
    match section {
        Section::Supports => supports::page(ui, content, window),
        Section::Recipes => recipes::page(ui, content, window),
        Section::Hollow | Section::Drain => presets::page(ui, content, window),
        Section::Appearance => scrolled(&mut child(ui, content), |ui| {
            appearance::form(ui, window.machine);
        }),
        Section::General => scrolled(&mut child(ui, content), |ui| {
            general::form(ui, window.machine, &window.doc.scene);
        }),
        Section::Updates => scrolled(&mut child(ui, content), |ui| {
            updates::form(ui, &mut window.machine.updates);
        }),
    }
    match pressed {
        Some(Heading::Import(kind)) => ask_for_profile(window, kind),
        Some(Heading::New) if section == Section::Recipes => recipes::new(window),
        Some(Heading::New) => supports::add(window.machine, None),
        Some(Heading::Back) => leave(window, Leaving::Back),
        Some(Heading::Reset) => supports::reset(&mut window.machine.settings),
        None => {}
    }
}

/// What the row of a page's name was pressed for.
enum Heading {
    Import(Kind),
    New,
    Back,
    Reset,
}

/// The profile or the recipe open in the form of the page in view, while one is.
fn editing(settings: &crate::settings::Settings) -> Option<supports::Open> {
    match settings.section {
        Section::Supports => supports::editing(settings),
        Section::Recipes => recipes::editing(settings),
        _ => None,
    }
}

/// The way back to every profile, the trail to the profile open in the form, and at the
/// right Reset to defaults.
fn form_heading(ui: &mut Ui, open: &supports::Open, section: Section) -> Option<Heading> {
    ui.horizontal_centered(|ui| {
        let mut pressed = None;
        let phone = on_phone(ui.ctx());
        if !phone && icon_button(ui, icon::BACK, &tr!("profiles-every")).clicked() {
            pressed = Some(Heading::Back);
        }
        ui.add_space(theme::NOTE_GAP);
        let parent = section.label();
        if page_trail(
            ui,
            &parent,
            &open.name,
            open.kind.as_deref().filter(|_| !phone),
        )
        .clicked()
        {
            pressed = Some(Heading::Back);
        }
        if let Some(reset) = &open.reset {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let text = tr!("support-reset");
                let button = bar_button(ui, icon::RESET, &text, reset.changed);
                if button.on_hover_text(&reset.help).clicked() {
                    pressed = Some(Heading::Reset);
                }
            });
        }
        pressed
    })
    .inner
}

/// The page's name on the left, beside it on Updates the build this is, and on a page of
/// profiles the ways to add one.
fn heading(ui: &mut Ui, section: Section) -> Option<Heading> {
    let mut pressed = None;
    ui.horizontal_centered(|ui| {
        let running = (section == Section::Updates).then(|| {
            let version = crate::updates::Updates::running().to_string();
            tr!("updates-this-build", version = version)
        });
        page_title(ui, &section.label(), running.as_deref());
        let Some(kind) = section.kind() else {
            return;
        };
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = theme::ITEM_GAP;
            let new = match kind {
                Kind::Support => Some(tr!("settings-new-profile")),
                Kind::Recipe => Some(tr!("settings-new-recipe")),
                _ => None,
            };
            if let Some(new) = new
                && inline_button(ui, Inline::new(&new).glyph(icon::ADD)).clicked()
            {
                pressed = Some(Heading::New);
            }
            if heading_button(ui, icon::IMPORT, &tr!("settings-import")).clicked() {
                pressed = Some(Heading::Import(kind));
            }
        });
    });
    pressed
}

/// The questions over the window: the profiles that would not read, which may be asked
/// without it, and the unsaved edits of the form being left.
fn ask(ctx: &egui::Context, window: &mut Window) {
    ask_unsaved(ctx, window);
    if !window.machine.settings.reset_unreadable {
        return;
    }
    let Some(answer) = confirm::ask(ctx, &window.machine.slicing.catalogue) else {
        return;
    };
    window.machine.settings.reset_unreadable = false;
    if matches!(answer, confirm::Answer::Confirmed) {
        let machine = &mut *window.machine;
        let outcome = machine.slicing.catalogue.discard_unreadable();
        report(&mut machine.status, &tr!("settings-cannot-reset"), outcome);
    }
}

/// Saves or drops the form's edits as answered, then goes where it was being left for.
fn ask_unsaved(ctx: &egui::Context, window: &mut Window) {
    let settings = &window.machine.settings;
    let (Some(to), Some(open)) = (settings.leaving, editing(settings)) else {
        return;
    };
    let Some(answer) = unsaved::ask(ctx, &open.name) else {
        return;
    };
    let settings = &mut window.machine.settings;
    match answer {
        unsaved::Answer::Cancel => {
            settings.leaving = None;
            return;
        }
        unsaved::Answer::Discard => settings.discard(),
        unsaved::Answer::Save => {
            let saved = match window.machine.settings.section {
                Section::Recipes => match recipes::save(window) {
                    Ok(_) => true,
                    Err(error) => {
                        window.machine.status = Status::failed(&error);
                        false
                    }
                },
                _ => supports::save(window),
            };
            if !saved {
                window.machine.settings.leaving = None;
                return;
            }
        }
    }
    window.machine.settings.go(to);
    arrive(window, to);
}

/// One category of a form: its title in a column beside its fields over a hairline, or above
/// them when narrow. What the fields `describe` is a question mark beside the title.
pub(super) fn form_card<R>(
    ui: &mut egui::Ui,
    title: &str,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    switched_card(ui, title, None, add)
}

/// A form card whose title carries the switch turning its fields on, where `on` is given.
pub(super) fn switched_card<R>(
    ui: &mut egui::Ui,
    title: &str,
    on: Option<&mut bool>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let inner = card_cell(ui, title, on, theme::BLOCK_FIELDS_W, add);
    close_cards(ui);
    inner
}

/// A form card made of groups of fields, given the form's whole width so `group_columns`
/// can stand them side by side.
pub(super) fn grouped_card<R>(
    ui: &mut egui::Ui,
    title: &str,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let inner = card_cell(ui, title, None, f32::INFINITY, add);
    close_cards(ui);
    inner
}

/// A card's title and fields at most `fields_w` wide, open below for [`close_cards`].
fn card_cell<R>(
    ui: &mut egui::Ui,
    title: &str,
    on: Option<&mut bool>,
    fields_w: f32,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let id = ui.id().with(("form-card", title));
    let texts = crate::ui::described(ui, id);
    let beside = theme::BLOCK_TITLE_W + theme::BLOCK_GAP + theme::FIELD_W * 2.0;
    ui.add_space(BLOCK_PAD);
    if ui.available_width() < beside {
        card_title(ui, title, &texts, on);
        ui.add_space(theme::NOTE_GAP);
        crate::ui::describing(ui, id, add)
    } else {
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                vec2(theme::BLOCK_TITLE_W, 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(theme::BLOCK_TITLE_W);
                    ui.add_space(theme::NOTE_GAP);
                    card_title(ui, title, &texts, on);
                },
            );
            ui.add_space(theme::BLOCK_GAP);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width().min(fields_w));
                ui.spacing_mut().item_spacing.y = theme::ITEM_GAP;
                crate::ui::describing(ui, id, add)
            })
            .inner
        })
        .inner
    }
}

fn close_cards(ui: &mut egui::Ui) {
    ui.add_space(BLOCK_PAD);
    hairline(ui);
}

/// A form card's title, the question mark that reads out what its fields described, and at
/// the right the card's switch when it has one.
fn card_title(ui: &mut egui::Ui, title: &str, texts: &[String], on: Option<&mut bool>) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = theme::NOTE_GAP;
        let help = (!texts.is_empty()).then_some(crate::ui::HELP_D + theme::NOTE_GAP);
        let switch = on
            .is_some()
            .then_some(crate::ui::SWITCH_W + theme::NOTE_GAP);
        let beside = help.unwrap_or(0.0) + switch.unwrap_or(0.0);
        crate::ui::block_title_in(ui, title, beside);
        if !texts.is_empty() {
            crate::ui::help_mark(ui, texts);
        }
        if let Some(on) = on {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                crate::ui::bare_switch(ui, on, title);
            });
        }
    });
}

/// A name that is taken when Enter is pressed or the field is left, rather than on every
/// key: renaming may split a resin off, and that should happen once.
pub(super) fn name_row(ui: &mut egui::Ui, salt: &str, name: &str) -> Option<String> {
    let id = ui.id().with(("name", salt));
    let mut text = ui.data(|data| {
        data.get_temp::<String>(id)
            .unwrap_or_else(|| name.to_owned())
    });
    let mut response = None;
    ui.horizontal(|ui| {
        crate::ui::row_name(ui, &tr!("settings-name"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let field = crate::ui::text_box(egui::TextEdit::singleline(&mut text))
                .font(theme::label())
                .background_color(theme::colors().raised);
            response = Some(ui.add_sized(egui::vec2(ui.available_width(), theme::FIELD_H), field));
        });
    });
    let response = response?;
    if response.has_focus() {
        ui.data_mut(|data| data.insert_temp(id, text));
        return None;
    }
    ui.data_mut(|data| data.remove::<String>(id));
    let trimmed = text.trim();
    (response.lost_focus() && !trimmed.is_empty() && trimmed != name).then(|| trimmed.to_owned())
}

/// Whether an edit may be written now: not while a value is still being dragged.
pub(super) fn settled(ui: &egui::Ui) -> bool {
    !ui.input(|input| input.pointer.any_down())
}

/// Says what went wrong when a profile could not be written or changed.
pub(super) fn report<T>(
    status: &mut Status,
    what: &str,
    outcome: Result<T, printer_profiles::ProfileError>,
) -> Option<T> {
    match outcome {
        Ok(value) => Some(value),
        Err(error) => {
            *status = Status::failed(&anyhow::Error::new(error).context(what.to_owned()));
            None
        }
    }
}
