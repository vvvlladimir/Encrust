//! The menus in the system's menu bar on macOS: those the window draws elsewhere, and the
//! ones macOS has besides; see `docs/decisions/0444` and `0522`.

mod keys;
mod rows;

use std::cell::{Cell, RefCell};

use egui::{Context, KeyboardShortcut, LayerId};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Sel};
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, available, define_class, msg_send,
    sel,
};
use objc2_app_kit::{
    NSAboutPanelOptionApplicationVersion, NSAboutPanelOptionVersion, NSApplication,
    NSControlStateValueOn, NSEventModifierFlags, NSMenu, NSMenuDidBeginTrackingNotification,
    NSMenuDidEndTrackingNotification, NSMenuItem, NSMenuItemBadge, NSWindowOcclusionState,
};
use objc2_foundation::{
    NSDictionary, NSNotification, NSNotificationCenter, NSObject, NSString, ns_string,
};

use crate::i18n::Language;
use crate::panels::Window;
use crate::panels::menu_bar::Run;
use crate::shortcuts::Action;
use rows::{Face, HELP, Pick, Row, Shown, WINDOW};

/// What the items call, and what they asked since the last frame.
struct Ivars {
    ctx: Context,
    picks: RefCell<Vec<Pick>>,
    asked: RefCell<Vec<Run>>,
    /// Whether a menu is open, when its items must not change under the pointer.
    open: Cell<bool>,
    /// Whether the window has the key an item was pressed by.
    forwarding: Cell<bool>,
    /// Whether what was asked waited a frame for a field to keep what was typed in it.
    waited: Cell<bool>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "EncrustAppMenuTarget"]
    #[ivars = Ivars]
    struct Target;

    impl Target {
        #[unsafe(method(pick:))]
        fn pick(&self, item: &NSMenuItem) {
            let mtm = MainThreadMarker::from(self);
            // The window answers its own keys, which a text box or a sheet may want first;
            // keys given to the item in System Settings are the menu's alone.
            // A panel of AppKit's hands the key back to the menus, which then answer it.
            let press = keys::pressed(mtm);
            if let Some(event) = &press
                && !self.ivars().forwarding.get()
                && item.userKeyEquivalent().is_empty()
                && self.has_action(item)
            {
                let responder = event.window(mtm).and_then(|window| window.firstResponder());
                if let Some(responder) = responder {
                    self.ivars().forwarding.set(true);
                    responder.keyDown(event);
                    self.ivars().forwarding.set(false);
                    return;
                }
            }
            let is_astray = press.is_some_and(|event| keys::is_astray(mtm, &event));
            if !is_astray && self.is_on(item) {
                self.ask(item);
            }
        }

        #[unsafe(method(validateMenuItem:))]
        fn validate(&self, item: &NSMenuItem) -> bool {
            // AppKit drops the keys of an item that is off, so they would never reach the window.
            let by_key = !self.ivars().open.get()
                && self.has_action(item)
                && keys::pressed(MainThreadMarker::from(self)).is_some();
            by_key || self.is_on(item)
        }

        #[unsafe(method(menuOpened:))]
        fn menu_opened(&self, _notification: &NSNotification) {
            self.ivars().open.set(true);
        }

        #[unsafe(method(menuClosed:))]
        fn menu_closed(&self, _notification: &NSNotification) {
            self.ivars().open.set(false);
            self.ivars().ctx.request_repaint();
        }
    }
);

impl Target {
    fn new(mtm: MainThreadMarker, ctx: Context) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            ctx,
            picks: RefCell::default(),
            asked: RefCell::default(),
            open: Cell::new(false),
            forwarding: Cell::new(false),
            waited: Cell::new(false),
        });
        // SAFETY: `init` is NSObject's designated initialiser, called once on a fresh object.
        unsafe { msg_send![super(this), init] }
    }

    /// Whether the item can run; a file dialog holds the whole app until its answer is acted on.
    fn is_on(&self, item: &NSMenuItem) -> bool {
        !crate::dialogs::is_open() && self.of(item, |pick| pick.enabled).unwrap_or(false)
    }

    /// Whether the item's keys are the window's own, read by `shortcuts::take`.
    fn has_action(&self, item: &NSMenuItem) -> bool {
        self.of(item, |pick| pick.action.is_some()).unwrap_or(false)
    }

    fn ask(&self, item: &NSMenuItem) {
        if let Some(run) = self.of(item, |pick| pick.run.clone()).flatten() {
            self.ivars().asked.borrow_mut().push(run);
            bring_forward(MainThreadMarker::from(self));
            self.ivars().ctx.request_repaint();
        }
    }

    fn of<T>(&self, item: &NSMenuItem, read: impl FnOnce(&Pick) -> T) -> Option<T> {
        let tag = usize::try_from(item.tag()).ok()?;
        self.ivars().picks.borrow().get(tag).map(read)
    }
}

/// Shows a window nobody sees: in the Dock, covered or on another Space it draws no frames, and
/// the frame is what does the work. One in sight stays where it is.
fn bring_forward(mtm: MainThreadMarker) {
    for window in NSApplication::sharedApplication(mtm).windows() {
        if window.isMiniaturized() {
            window.deminiaturize(None);
        } else if window.canBecomeMainWindow()
            && window.isVisible()
            && !(window.occlusionState()).contains(NSWindowOcclusionState::Visible)
        {
            window.makeKeyAndOrderFront(None);
        }
    }
}

/// One menu of the bar and the items put into it, beside which AppKit puts its own.
struct Standing {
    menu: Retained<NSMenu>,
    items: Vec<Retained<NSMenuItem>>,
    shown: Shown,
}

struct Bar {
    // A menu item holds its target weakly, so the target lives here for the whole run.
    target: Retained<Target>,
    language: Option<Language>,
    menus: Vec<Standing>,
}

thread_local! {
    static BAR: RefCell<Option<Bar>> = const { RefCell::new(None) };
}

/// Takes the system's menu bar for the window, which then draws no menus of its own. Called
/// once, by the launch: a window in a test keeps its menus.
pub fn claim(ctx: &Context) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let target = Target::new(mtm, ctx.clone());
    // SAFETY: both methods take the notification alone, and the target lives for the run.
    unsafe {
        let centre = NSNotificationCenter::defaultCenter();
        for (method, name) in [
            (sel!(menuOpened:), NSMenuDidBeginTrackingNotification),
            (sel!(menuClosed:), NSMenuDidEndTrackingNotification),
        ] {
            centre.addObserver_selector_name_object(&target, method, Some(name), None);
        }
    }
    BAR.set(Some(Bar {
        target,
        language: None,
        menus: Vec::new(),
    }));
}

/// Whether the menus stand in the system's menu bar.
pub fn is_up() -> bool {
    BAR.with_borrow(Option::is_some)
}

/// Whether System Settings gives the action's item other keys than the window does.
pub fn is_rekeyed(action: Action) -> bool {
    BAR.with_borrow(|bar| {
        let Some(bar) = bar else {
            return false;
        };
        // An item that is off, as under a sheet, leaves the window its keys.
        let runs = |pick: &Pick| pick.enabled && pick.action == Some(action);
        let mut items = bar.menus.iter().flat_map(|menu| &menu.items);
        items.any(|item| {
            bar.target.of(item, runs).unwrap_or(false) && !item.userKeyEquivalent().is_empty()
        })
    })
}

/// Does what the items asked since the last frame.
pub fn answer(ctx: &Context, window: &mut Window) {
    let asked = BAR.with_borrow(|bar| {
        let ivars = bar.as_ref()?.target.ivars();
        let is_idle = ivars.asked.borrow().is_empty();
        (!is_idle && !ends_typing(ctx, &ivars.waited)).then(|| ivars.asked.take())
    });
    for run in asked.unwrap_or_default() {
        run(ctx, window);
    }
}

/// Takes the focus off a field, as a press on a drawn menu does, and answers whether to wait
/// the frame it keeps its value in. Never twice: a field may ask for the focus back.
fn ends_typing(ctx: &Context, waited: &Cell<bool>) -> bool {
    let field = ctx.memory(egui::Memory::focused).filter(|_| !waited.get());
    waited.set(field.is_some());
    if let Some(field) = field {
        ctx.memory_mut(|memory| memory.surrender_focus(field));
        ctx.request_repaint();
    }
    field.is_some()
}

/// Shows the menus as the window stands at the end of a frame.
pub fn follow(ctx: &Context, window: &Window) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    BAR.with_borrow_mut(|bar| {
        let Some(bar) = bar else {
            return;
        };
        if bar.target.ivars().open.get() {
            return;
        }
        let held = !ctx.memory(|memory| memory.is_above_modal_layer(LayerId::background()));
        let (shown, picks) = rows::bar(window, held);
        bar.target.ivars().picks.replace(picks);
        let language = Some(crate::i18n::current());
        if bar.language == language {
            for (standing, shown) in bar.menus.iter_mut().zip(shown) {
                if standing.shown != shown {
                    standing.fill(mtm, &bar.target, shown);
                }
            }
        } else {
            bar.menus = install(mtm, &bar.target, shown);
            bar.language = language;
        }
    });
}

impl Standing {
    fn new(mtm: MainThreadMarker, target: &Target, shown: Shown) -> Self {
        let mut standing = Self {
            menu: menu(mtm, &shown.title),
            items: Vec::new(),
            shown: Shown {
                title: shown.title.clone(),
                rows: Vec::new(),
            },
        };
        standing.fill(mtm, target, shown);
        standing
    }

    /// Puts each row where the one before it stood: AppKit has rows of its own among them.
    fn fill(&mut self, mtm: MainThreadMarker, target: &Target, shown: Shown) {
        let mut before = std::mem::take(&mut self.items).into_iter();
        let mut index = 0;
        for row in &shown.rows {
            if let Some(item) = before.next() {
                index = self.menu.indexOfItem(&item);
                self.menu.removeItemAtIndex(index);
            }
            let item = item(mtm, target, row);
            self.menu.insertItem_atIndex(&item, index);
            index += 1;
            self.items.push(item);
        }
        for item in before {
            self.menu.removeItem(&item);
        }
        self.shown = shown;
    }
}

fn install(mtm: MainThreadMarker, target: &Target, shown: [Shown; rows::MENUS]) -> Vec<Standing> {
    let app = NSApplication::sharedApplication(mtm);
    let bar = NSMenu::new(mtm);
    let menus: Vec<Standing> = shown
        .into_iter()
        .map(|shown| Standing::new(mtm, target, shown))
        .collect();
    for standing in &menus {
        let title = plain(mtm, &standing.shown.title, None, None);
        title.setSubmenu(Some(&standing.menu));
        bar.addItem(&title);
    }
    app.setMainMenu(Some(&bar));
    app.setWindowsMenu(menus.get(WINDOW).map(|standing| &*standing.menu));
    app.setHelpMenu(menus.get(HELP).map(|standing| &*standing.menu));
    menus
}

fn menu(mtm: MainThreadMarker, title: &str) -> Retained<NSMenu> {
    let menu = NSMenu::new(mtm);
    menu.setTitle(&NSString::from_str(title));
    menu
}

fn item(mtm: MainThreadMarker, target: &Target, row: &Row) -> Retained<NSMenuItem> {
    match row {
        Row::Rule => NSMenuItem::separatorItem(mtm),
        Row::Group(name) if available!(macos = 14.0) => {
            NSMenuItem::sectionHeaderWithTitle(&NSString::from_str(name), mtm)
        }
        Row::Group(name) => plain(mtm, name, None, None),
        Row::Services(title) => {
            let services = menu(mtm, title);
            NSApplication::sharedApplication(mtm).setServicesMenu(Some(&services));
            let item = plain(mtm, title, None, None);
            item.setSubmenu(Some(&services));
            item
        }
        Row::System {
            title,
            action,
            keys,
        } => plain(mtm, title, Some(*action), keys.as_ref()),
        Row::Pick(face) => picked(mtm, target, face),
    }
}

fn picked(mtm: MainThreadMarker, target: &Target, face: &Face) -> Retained<NSMenuItem> {
    let item = plain(mtm, &face.title, Some(sel!(pick:)), face.keys.as_ref());
    // AppKit would show the key of another character on a layout that types this one with
    // Shift, while the window goes by the character.
    if available!(macos = 12.0) {
        item.setAllowsAutomaticKeyEquivalentLocalization(false);
    }
    item.setTag(isize::try_from(face.tag).unwrap_or(-1));
    // AppKit asks again before it shows the menu; until then assistive tools read this.
    item.setEnabled(face.enabled);
    item.setToolTip(face.hint.as_deref().map(NSString::from_str).as_deref());
    if face.ticked {
        item.setState(NSControlStateValueOn);
    }
    if let Some(aside) = &face.aside
        && available!(macos = 14.0)
    {
        let aside = NSString::from_str(aside);
        let badge = NSMenuItemBadge::initWithString(NSMenuItemBadge::alloc(), &aside);
        item.setBadge(Some(&badge));
    }
    // SAFETY: the target outlives the item, kept in `BAR` for the whole run.
    unsafe { item.setTarget(Some(target)) };
    // An item with a submenu is never asked whether it is on, so one that is off has none.
    if let Some(rows) = face.opens.as_ref().filter(|_| face.enabled) {
        let submenu = menu(mtm, &face.title);
        for row in rows {
            submenu.addItem(&self::item(mtm, target, row));
        }
        item.setSubmenu(Some(&submenu));
    }
    item
}

fn plain(
    mtm: MainThreadMarker,
    title: &str,
    action: Option<Sel>,
    keys: Option<&KeyboardShortcut>,
) -> Retained<NSMenuItem> {
    let (key, held) = keys
        .and_then(keys::equivalent)
        .unwrap_or((String::new(), NSEventModifierFlags::empty()));
    let is_keyless = key.is_empty();
    let made_with = if is_keyless { " " } else { &key };
    // SAFETY: the action is one of AppKit's or `Target`'s, each taking the sender alone.
    let item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str(title),
            action,
            &NSString::from_str(made_with),
        )
    };
    // Made without a key, Minimize gets AppKit's own; one that is taken off stays off.
    if is_keyless {
        item.setKeyEquivalent(ns_string!(""));
    }
    item.setKeyEquivalentModifierMask(held);
    // The tag of no pick; AppKit's zero is the first one's.
    item.setTag(-1);
    item
}

/// The standard About panel, its version this binary's: the window replaces its binaries
/// when it updates itself and leaves the bundle's Info.plist as it was installed.
fn show_about() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let version = NSString::from_str(env!("CARGO_PKG_VERSION"));
    // SAFETY: AppKit's own keys, read once the binary is loaded.
    let keys = unsafe {
        [
            NSAboutPanelOptionApplicationVersion,
            NSAboutPanelOptionVersion,
        ]
    };
    // An empty build version leaves the parenthesis off rather than show the bundle's.
    let values: [&AnyObject; 2] = [&version, ns_string!("")];
    let options = NSDictionary::from_slices(&keys, &values);
    // SAFETY: both values are strings, the type the two keys take.
    unsafe {
        NSApplication::sharedApplication(mtm).orderFrontStandardAboutPanelWithOptions(&options)
    };
}

#[cfg(test)]
mod tests;
