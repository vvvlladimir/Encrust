//! The File menu: create, open, save, slice, set up, leave. See `docs/design/ui-screens.md`.

use super::export::export_items;
use super::{Entry, Item, Role};
use crate::i18n::tr;
use crate::panels::Window;
use crate::panels::start::remote;
use crate::profiles;
use crate::shortcuts::Action;
use crate::ui::icon;

pub(super) fn entries(window: &Window) -> Vec<Entry> {
    let mut entries = vec![
        Item::action(Some(icon::ADD), tr!("menu-new-plate"), Action::NewPlate).into(),
        Item::action(
            Some(icon::NEW_PROJECT),
            tr!("menu-new-project"),
            Action::NewProject,
        )
        .into(),
        Entry::Rule,
        Item::action(
            Some(icon::OPEN),
            tr!("menu-open-project"),
            Action::OpenProject,
        )
        .into(),
        Item::action(Some(icon::MODEL), tr!("menu-open-model"), Action::OpenModel).into(),
    ];
    // A browser hands over bytes and keeps no paths to reopen.
    if cfg!(not(target_arch = "wasm32")) {
        entries.push(recent(window).into());
    }
    entries.push(test_prints(window).into());
    entries.push(Entry::Rule);
    entries.extend([
        Item::action(
            Some(icon::SAVE),
            tr!("menu-save-project"),
            Action::SaveProject,
        )
        .into(),
        Item::action(None, tr!("menu-save-project-as"), Action::SaveProjectAs).into(),
    ]);
    entries.extend(export_items(window));
    entries.push(Entry::Rule);
    entries.extend(slice_items(window));
    entries.push(Entry::Rule);
    entries.extend(setup_items());
    // A page is left by closing its tab.
    if cfg!(not(target_arch = "wasm32")) {
        entries.push(Entry::Rule);
        entries.push(quit().into());
    }
    entries
}

fn quit() -> Item {
    // macOS keeps Command-Q for Quit; elsewhere the menu is the way out.
    let keys = if cfg!(target_os = "macos") {
        format!("{}Q", icon::KEY_COMMAND)
    } else {
        String::new()
    };
    Item::new(None, tr!("menu-quit"), |ctx, _| {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    })
    .text(keys)
    .role(Role::Quit)
}

/// The files opened lately, newest first, each with how long ago, and a way to forget them.
fn recent(window: &Window) -> Item {
    let now = crate::updates::now_s();
    let files = window.machine.recent.files();
    let mut entries: Vec<Entry> = files
        .iter()
        .map(|file| {
            let path = file.path.clone();
            Item::new(Some(icon::MODEL), file.name(), move |_, window| {
                crate::panels::open_recent(window, path.clone());
            })
            .text(crate::ui::ago(Some(file.opened_at_s), now))
            .hint(file.path.display().to_string())
            .into()
        })
        .collect();
    if entries.is_empty() {
        let nothing = Item::new(None, tr!("menu-nothing-recent"), |_, _| {});
        entries.push(nothing.enabled(false).into());
    } else {
        entries.push(Entry::Rule);
        let clear = Item::new(None, tr!("menu-clear-recent"), |_, window| {
            window.machine.recent.clear();
        });
        entries.push(clear.into());
    }
    Item::submenu(Some(icon::RECENT), tr!("menu-open-recent"), entries).wide()
}

/// The test prints the start page offers: those kept in the repository, each saying whether
/// it is fetched, then those drawn for the window.
fn test_prints(window: &Window) -> Item {
    let remotes = crate::samples::remote::REMOTES.iter().enumerate();
    let mut entries: Vec<Entry> = remotes
        .map(|(index, sample)| {
            Item::new(None, sample.name(), move |ctx, window| {
                remote::picked(ctx, window, index);
            })
            .text(remote::state(&window.machine.fetches, index))
            .hint(sample.about())
            .into()
        })
        .collect();
    entries.extend(crate::samples::SAMPLES.iter().map(|sample| {
        Item::new(None, sample.name(), |_, window| sample.open(window))
            .hint(sample.about())
            .into()
    }));
    let label = tr!("menu-open-test-print");
    Item::submenu(Some(icon::TEST_PRINT), label, entries)
}

/// Slicing into a file whatever the plate's press is set to, and every plate at once. Off,
/// the item says what stands in the way.
fn slice_items(window: &Window) -> Vec<Entry> {
    let slicing = &window.machine.slicing;
    let blocker = slicing
        .blocker(&window.doc.scene)
        .or_else(|| slicing.job.is_some().then(|| tr!("menu-slicing-already")));
    let label = tr!("slice-to", extension = slicing.format.extension());
    let slice = Item::action(Some(icon::SLICE), label, Action::Slice).unless(blocker);
    let mut entries = vec![slice.into()];
    entries.extend(every_plate_items(window));
    #[cfg(not(target_arch = "wasm32"))]
    entries.extend(send_file_item(window));
    entries
}

/// Every plate holding a model at once, from two of them: each into a file of its own, and
/// each to its own printer where some plate sends over the network.
fn every_plate_items(window: &Window) -> Vec<Entry> {
    let Some(offer) = crate::panels::every_plate_offer(window) else {
        return Vec::new();
    };
    let every = match (window.machine.slicing).every_plate_extension(&window.doc.scene) {
        Some(extension) => tr!("slice-all", count = offer.count, extension = extension),
        None => tr!("slice-all-files", count = offer.count),
    };
    let slice = Item::new(None, every, |_, window| {
        crate::panels::slice_every_plate(window);
    });
    let mut entries = vec![slice.unless(offer.slice_blocker).into()];
    if let Some(send_blocker) = offer.send_blocker {
        let label = tr!("slice-send-all", count = offer.count);
        let send = Item::new(Some(icon::NETWORK), label, |_, window| {
            crate::panels::open_send_sheet(window);
        });
        entries.push(send.unless(send_blocker).into());
    }
    entries
}

/// A file sliced before, sent as it is to the plate's printer; only where the printer in hand
/// sends over the network. A browser's File menu has no such row yet.
#[cfg(not(target_arch = "wasm32"))]
fn send_file_item(window: &Window) -> Option<Entry> {
    let (name, refused) = crate::panels::send_file::offer(window.machine)?;
    // The name goes in the tooltip: the menu is a fixed width and a row's label is not cut.
    let send = Item::new(Some(icon::NETWORK), tr!("menu-send-file"), |_, window| {
        crate::panels::send_file::send_file(window.machine, window.doc.scene.active_key());
    });
    Some(
        send.unless(refused)
            .hint(tr!("menu-send-file-to", name = name))
            .into(),
    )
}

/// Profiles brought in, the window that keeps them, and Settings.
fn setup_items() -> Vec<Entry> {
    let import = vec![
        Item::new(
            Some(icon::PRINTER),
            tr!("menu-import-machine"),
            |_, window| profiles::open_printer(window),
        )
        .into(),
        Item::new(Some(icon::RESIN), tr!("menu-import-resin"), |_, window| {
            profiles::open_material(window.machine);
        })
        .into(),
    ];
    vec![
        Item::submenu(Some(icon::IMPORT), tr!("menu-import"), import).into(),
        Item::new(
            Some(icon::PRINTER),
            tr!("menu-machine-and-resin"),
            |_, window| crate::panels::open_machines(window.machine),
        )
        .into(),
        #[cfg(not(target_arch = "wasm32"))]
        Item::new(None, tr!("menu-chat-extension"), |_, window| {
            let machine = &mut *window.machine;
            machine.chat_extension.start(&mut machine.status);
        })
        .into(),
        Item::action(Some(icon::SETTINGS), tr!("menu-settings"), Action::Settings)
            .role(Role::Settings)
            .into(),
    ]
}
