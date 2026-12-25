# 0522. Write the menus once, and let macOS show them in its menu bar

- **Status:** Accepted
- **Date:** 2026-12-22

## Context

The window drew File, Edit and View in its top bar on every platform. On macOS a menu drawn by
the app is outside the system: System Settings cannot change its keys, Help cannot search it,
and assistive tools and automation do not find it where every other app has it. ADR 0444 built
the menu under the app's name with AppKit and named this move as its reason to be reopened.

The menus were functions that drew rows and did the work of a press in one step, so a second
place to show them would have meant a second copy of every item.

AppKit looks for a chord with Command in the menus before the window sees it, and drops it when
the item is off. The window decides by itself who gets a key: a text box, a sheet or the key
being recorded come before the action (ADR 0229, 0386).

## Decision

`panels::menu_bar` holds the menus as data: an `Item` has its glyph, name, keys, state, reason
for being off and work, and is written nowhere else. `title_bar::menus` draws the items on
Windows, Linux and the web, as before. On macOS `app_menu` shows the same items through AppKit
and the top bar draws none.

- **Place.** An item may carry a `Role` for which macOS has a place of its own: Settings and
  Quit stand under the app's name and the key sheet under Help. Elsewhere the role does nothing.
- **Only on macOS.** Enter Full Screen in View, a Window menu, and a Help menu with the feature
  pages and the problem report.
- **State.** At the end of each frame the items are compared with what stands in the bar, and
  only a menu that changed is filled again, never while a menu is open. Each row takes the
  place of the one before it, as AppKit puts rows of its own between those of Window.
- **Keys.** The keymap says what the window's keys do: the item shows its action's first
  chord, and a press AppKit catches is handed to the window as an ordinary key. Keys given in
  System Settings run the item and, while it is on, replace the chord with Command. AppKit's
  own rows, such as Minimize, go without their keys while an action holds them or the key
  sheet records. A key without Command is for the window it is pressed in: over the About
  panel, or with the window in the Dock, Backspace removes nothing.
- **Typing.** A pick first takes the focus off a field, which keeps its value then, as a press
  on a menu in the window does.
- **Quit.** Quit closes the window the way its button does, so unsaved work is asked about.
  A quit from the Dock or by logging out goes through AppKit's `terminate:`, which asks the
  window too (`quit.rs`).

## Consequences

A new item is one entry in `menu_bar` and appears on every platform. Making the entries takes
about 40 µs a frame. Tests draw the window's own menus on macOS too, because only the launch
claims the system's bar, so the pictures stay the same on every platform.

The reason an item is off is its tooltip in the system's menu, where it is printed under the
row in the window. The age of a file and the state of a test print are badges, which macOS has
from version 14 on. Rows AppKit adds or renames, such as Fill and Exit Full Screen, are in the
system's language for the bundle, not the window's. Tooltips and the key sheet do not know of
keys given in System Settings.

Reopen this if the window gets a second native menu bar, on Linux or Windows.

## Alternatives considered

### The `muda` crate

It gives one interface to the menus of three systems. It was rejected because only macOS shows
a native menu here, it brings its own accelerators beside the keymap, and it would still need
the items as data.

### Keys only as text in the menu

Then the window would keep reading every key as before. It was rejected because AppKit has no
such text, and System Settings changes only real key equivalents.

### One definition over AppKit, and what it costs

A press goes from AppKit to the window and back to its key table. The `unsafe` code of ADR 0444
grows by a menu item's validation and two notifications, checked by hand.
