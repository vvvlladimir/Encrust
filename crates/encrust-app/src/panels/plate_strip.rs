use crate::i18n::tr;
use crate::scene::{ObjectId, Scene, ScenePlate};
use crate::shortcuts::{self, Action};
use crate::ui::theme;
use crate::ui::{
    MENU_W, MenuRow, icon, menu_row, menu_rule, numbered_square, small_icon_button,
    small_icon_toggle,
};

/// What the plate row asked of the window beyond the scene it changed.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Strip {
    /// A plate was added.
    pub added: bool,
    /// Every plate in view was turned on or off.
    pub overview: bool,
    /// A plate was brought to the front by its square or by sending the picked models to it.
    pub shown: bool,
    /// Every plate was put on one plate's machine; the plates as they stood before.
    pub shared: Option<Vec<ScenePlate>>,
}

/// The plate panel's head row: a numbered square a plate, hovered with its `machines` entry,
/// + to add one, and from two plates All plates at the right, lit while `all_plates`.
pub fn ui(
    ui: &mut egui::Ui,
    scene: &mut Scene,
    (machines, all_plates): (&[String], bool),
    max_w: f32,
) -> Strip {
    let many = scene.plates().len() > 1;
    let toggle_w = if many {
        theme::SMALL_ICON_SIZE + theme::NOTE_GAP
    } else {
        0.0
    };
    let mut strip = Strip::default();
    ui.horizontal(|ui| {
        let asked = squares(ui, scene, machines, max_w - toggle_w);
        strip.added = matches!(asked, Some((_, Asked::Add)));
        strip.shown = matches!(asked, Some((_, Asked::Show | Asked::Gather)));
        if let Some((plate, asked)) = asked {
            strip.shared = apply(scene, plate, asked);
        }
        if many {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let tip = shortcuts::tooltip(Action::AllPlates);
                strip.overview =
                    small_icon_toggle(ui, icon::ALL_PLATES, &tip, all_plates).clicked();
            });
        }
    });
    strip
}

/// The numbered squares and +, scrolling past `max_w`; answers what one of them asked for.
fn squares(
    ui: &mut egui::Ui,
    scene: &Scene,
    machines: &[String],
    max_w: f32,
) -> Option<(u32, Asked)> {
    let names = scene.plate_names();
    let active = scene.active_plate();
    let (picked, differ) = (!scene.selection().is_empty(), scene.plates_differ());
    let mut asked = None;
    egui::ScrollArea::horizontal()
        .max_width(max_w)
        .auto_shrink([true, true])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = theme::NOTE_GAP;
                for (index, name) in names.iter().enumerate() {
                    let plate = index as u32;
                    let place = Place {
                        plate,
                        active: plate == active,
                        many: names.len() > 1,
                        picked,
                        differ,
                    };
                    let count = scene.on_plate(plate).count();
                    let machine = machines.get(index).map_or("", String::as_str);
                    if let Some(tab) = square(ui, (name, machine), count, place) {
                        asked = Some((plate, tab));
                    }
                }
                if small_icon_button(ui, icon::ADD, &shortcuts::tooltip(Action::NewPlate)).clicked()
                {
                    asked = Some((active, Asked::Add));
                }
            });
        });
    asked
}

/// Does what was `asked` of `plate`; answers the plates as they stood where it put every
/// plate on one machine.
fn apply(scene: &mut Scene, plate: u32, asked: Asked) -> Option<Vec<ScenePlate>> {
    match asked {
        Asked::Show => scene.show_plate(plate),
        Asked::Add => {
            scene.add_plate();
        }
        Asked::Duplicate => {
            scene.duplicate_plate(plate);
        }
        Asked::Remove => scene.remove_plate(plate),
        Asked::Share => return Some(scene.share_plate_machine(plate)),
        // What is picked stands on the plate in front, so it is sent from there.
        Asked::Gather => {
            let picked: Vec<ObjectId> = scene.selection().to_vec();
            for id in picked {
                scene.move_to_plate(id, plate);
            }
            scene.show_plate(plate);
        }
    }
    None
}

/// Where a plate stands among the others, which decides what its menu offers.
#[derive(Clone, Copy)]
struct Place {
    plate: u32,
    active: bool,
    /// Whether there is a plate besides this one, so this one may go.
    many: bool,
    /// Whether anything is picked on the plate in front, to be sent here.
    picked: bool,
    /// Whether the plates print on more than one printer or resin.
    differ: bool,
}

/// What a press on a plate, or its menu, asked for.
enum Asked {
    Show,
    Add,
    Duplicate,
    Remove,
    Gather,
    Share,
}

/// One plate: its number, lit while it is the plate in front, with its name, what stands
/// on it and the `machine` it prints on on hover, and the rest on a right click.
fn square(
    ui: &mut egui::Ui,
    (name, machine): (&str, &str),
    count: usize,
    place: Place,
) -> Option<Asked> {
    let response = numbered_square(ui, place.plate as usize + 1, place.active, name);

    let models = tr!("start-models", count = count);
    let named = tr!("name-and-detail", name = name.to_owned(), detail = models);
    let response = response.on_hover_text(format!("{named}\n{machine}"));
    let asked = menu(&response, place);
    asked.or_else(|| response.clicked().then_some(Asked::Show))
}

/// What a right click on a plate offers, in the rows of the window's menus.
fn menu(response: &egui::Response, place: Place) -> Option<Asked> {
    let mut asked = None;
    crate::ui::context_menu(response, |ui| {
        ui.set_width(MENU_W);
        let duplicate = tr!("action-duplicate");
        let gather = tr!("plates-gather");
        let share = tr!("plates-share-machine");
        let remove = tr!("plates-remove");
        let rows = [
            (icon::DUPLICATE, &duplicate, true, Asked::Duplicate),
            (
                icon::MOVE_TO_PLATE,
                &gather,
                place.picked && !place.active,
                Asked::Gather,
            ),
            (icon::PRINTER, &share, place.differ, Asked::Share),
        ];
        for (glyph, name, enabled, what) in rows {
            asked = asked.take().or(pressed(
                ui,
                &MenuRow::new(Some(glyph), name).enabled(enabled),
                what,
            ));
        }
        menu_rule(ui);
        let row = MenuRow::new(Some(icon::REMOVE), &remove).enabled(place.many);
        asked = asked.take().or(pressed(ui, &row, Asked::Remove));
    });
    asked
}

/// `what` where `row` was pressed, the menu then closed.
fn pressed(ui: &mut egui::Ui, row: &MenuRow<'_>, what: Asked) -> Option<Asked> {
    let pressed = menu_row(ui, row).clicked();
    if pressed {
        ui.close();
    }
    pressed.then_some(what)
}
