//! The window under *Open with* for the models and sliced files it reads. No type's default is
//! touched, so whatever opened them before still does (ADR 0533).

use std::path::Path;

use core_engine::picture_extensions;
use core_mesh_io::MESH_EXTENSIONS;
use windows::core::Result;

use crate::registry::{CLASSES, remove, remove_value, set};

/// The window's binary, installed beside this library.
const WINDOW: &str = "encrust-gui.exe";
/// Class names of the two kinds of file, with what Explorer calls them.
const MODEL: (&str, &str) = ("Encrust.Model", "3D model");
const SLICED: (&str, &str) = ("Encrust.Sliced", "Sliced file for a resin printer");

/// Offers the window beside the library at `path`.
pub fn register(path: &str) -> Result<()> {
    let window = Path::new(path).with_file_name(WINDOW);
    let window = window.display();
    let command = format!(r#""{window}" "%1""#);
    for (class, name) in [MODEL, SLICED] {
        let class = format!(r"{CLASSES}\{class}");
        set(&class, "", name)?;
        set(&format!(r"{class}\DefaultIcon"), "", &format!("{window},0"))?;
        set(&format!(r"{class}\shell\open\command"), "", &command)?;
        // A command is taken for one that opens a window an item, which stops at 15 of them.
        let verb = format!(r"{class}\shell\open");
        set(&verb, "MultiSelectModel", "Player")?;
    }
    let application = application_key();
    set(&application, "FriendlyAppName", "Encrust")?;
    set(&format!(r"{application}\shell\open\command"), "", &command)?;
    for (extension, class) in offered() {
        set(
            &format!(r"{application}\SupportedTypes"),
            &format!(".{extension}"),
            "",
        )?;
        set(&open_with_key(extension), class, "")?;
    }
    Ok(())
}

/// Takes back what [`register`] wrote.
pub fn unregister() -> Result<()> {
    for (extension, class) in offered() {
        remove_value(&open_with_key(extension), class)?;
    }
    for (class, _) in [MODEL, SLICED] {
        remove(&format!(r"{CLASSES}\{class}"))?;
    }
    remove(&application_key())
}

/// Every extension offered with its class; a project's own is the installer's.
fn offered() -> impl Iterator<Item = (&'static str, &'static str)> {
    let models = MESH_EXTENSIONS.into_iter().map(|e| (e, MODEL.0));
    let sliced = picture_extensions().filter(|&e| e != "encrust");
    models.chain(sliced.map(|e| (e, SLICED.0)))
}

fn application_key() -> String {
    format!(r"{CLASSES}\Applications\{WINDOW}")
}

fn open_with_key(extension: &str) -> String {
    format!(r"{CLASSES}\.{extension}\OpenWithProgids")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::value;

    #[test]
    fn a_type_keeps_the_program_that_opens_it() {
        let theirs = format!(r"{CLASSES}\.stl");
        set(&theirs, "", "Another.Model").expect("a user writes their own classes");
        register(r"C:\Program Files\x\encrust_explorer.dll").expect("a user writes them");
        assert_eq!(value(&theirs).as_deref(), Some("Another.Model"));
        let command = format!(r"{CLASSES}\Encrust.Model\shell\open\command");
        assert_eq!(
            value(&command).as_deref(),
            Some(r#""C:\Program Files\x\encrust-gui.exe" "%1""#)
        );

        unregister().expect("a user deletes their own classes");
        assert_eq!(value(&theirs).as_deref(), Some("Another.Model"));
        assert_eq!(value(&command), None);
        remove(&theirs).expect("the key written above");
    }
}
