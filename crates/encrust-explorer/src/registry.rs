//! What tells Explorer of the handler: the user's own part of the registry, so the installer
//! asks for no elevation.

use core_engine::picture_extensions;
use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW,
    RegDeleteTreeW, RegGetValueW, RegSetKeyValueW,
};
use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
use windows::core::{HSTRING, Result};

use crate::provider::CLASS;

/// The key all classes stand under, of this user or of every user.
#[cfg(not(test))]
pub fn classes() -> String {
    r"Software\Classes".to_owned()
}

/// A key of the test's own, where Explorer never looks and no other test writes.
#[cfg(test)]
pub fn classes() -> String {
    let (process, thread) = (std::process::id(), std::thread::current().id());
    format!(r"{TESTS}\{process}-{thread:?}")
}

#[cfg(test)]
const TESTS: &str = r"Software\EncrustTests";

/// Under which a file type names its thumbnail handler, an id Windows fixes.
const HANDLER: &str = r"ShellEx\{e357fccd-a995-4576-b01f-234630154e96}";
/// Longest value read back, UTF-16 units: an id is 38.
const LONGEST_VALUE: usize = 64;

/// Names the library at `path` as the handler of every type nobody else handles.
pub fn register(path: &str) -> Result<()> {
    let class = class_key();
    set(&class, "", "Encrust thumbnails")?;
    set(&format!(r"{class}\InprocServer32"), "", path)?;
    set(
        &format!(r"{class}\InprocServer32"),
        "ThreadingModel",
        "Apartment",
    )?;
    for key in picture_extensions().map(handler_key) {
        if !is_handled(&key) {
            set(&key, "", &class_id())?;
        }
    }
    crate::associations::register(path)?;
    announce();
    Ok(())
}

/// Removes the handler, and leaves the types another program has taken over since.
pub fn unregister() -> Result<()> {
    for key in picture_extensions().map(handler_key) {
        if value(&key).is_some_and(|id| id.eq_ignore_ascii_case(&class_id())) {
            remove(&key)?;
        }
    }
    remove(&class_key())?;
    crate::associations::unregister()?;
    announce();
    Ok(())
}

fn class_id() -> String {
    format!("{{{CLASS:?}}}")
}

fn class_key() -> String {
    format!(r"{}\CLSID\{}", classes(), class_id())
}

fn handler_key(extension: &str) -> String {
    format!(r"{}\.{extension}\{HANDLER}", classes())
}

pub fn set(key: &str, name: &str, value: &str) -> Result<()> {
    let text: Vec<u16> = value.encode_utf16().chain([0]).collect();
    let bytes = size_of_val(text.as_slice()) as u32;
    // SAFETY: the value is a null-terminated string of `bytes` bytes, copied by the call.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            &HSTRING::from(name),
            REG_SZ.0,
            Some(text.as_ptr().cast()),
            bytes,
        )
    }
    .ok()
}

/// Whether `key` names a handler for this user or for every user, whose own would be hidden.
fn is_handled(key: &str) -> bool {
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
        .into_iter()
        .any(|root| {
            // SAFETY: with no room for the value the call only says whether it is there.
            let status = unsafe {
                RegGetValueW(
                    root,
                    &HSTRING::from(key),
                    None,
                    RRF_RT_REG_SZ,
                    None,
                    None,
                    None,
                )
            };
            status.is_ok()
        })
}

/// The unnamed value of `key`, if there is one of a readable length.
pub fn value(key: &str) -> Option<String> {
    let mut text = [0_u16; LONGEST_VALUE];
    let mut bytes = size_of_val(&text) as u32;
    // SAFETY: the call writes at most `bytes` bytes, the size of `text`.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            None,
            RRF_RT_REG_SZ,
            None,
            Some(text.as_mut_ptr().cast()),
            Some(&raw mut bytes),
        )
    };
    status.ok().ok()?;
    let text = String::from_utf16_lossy(&text);
    Some(text.trim_end_matches('\0').to_owned())
}

pub fn remove(key: &str) -> Result<()> {
    // SAFETY: deletes the one key named, under this user's classes.
    let status = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(key)) };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    status.ok()
}

/// Deletes the value `name` of `key`, if it is there.
pub fn remove_value(key: &str, name: &str) -> Result<()> {
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    // SAFETY: deletes the one value named, under this user's classes.
    let status = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &key, &name) };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    status.ok()
}

/// Tells Explorer the types changed, so it asks for the pictures it had none of.
fn announce() {
    // SAFETY: this event takes no items.
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_type_another_program_handles_is_left_to_it() {
        let theirs = handler_key("goo");
        let long = handler_key("ctb");
        let path = "x".repeat(2 * LONGEST_VALUE);
        set(&theirs, "", "{another}").expect("a user writes their own classes");
        set(&long, "", &path).expect("a user writes their own classes");
        register(r"C:\nowhere\encrust_explorer.dll").expect("a user writes their own classes");
        assert_eq!(value(&theirs).as_deref(), Some("{another}"));
        assert_eq!(value(&handler_key("encrust")), Some(class_id()));
        assert_eq!(value(&long), None, "too long to read, so not ours");

        unregister().expect("a user deletes their own classes");
        assert_eq!(value(&theirs).as_deref(), Some("{another}"));
        assert_eq!(value(&handler_key("encrust")), None);
        assert!(
            is_handled(&long),
            "one too long to read is one all the same"
        );
        remove(&classes()).expect("the test's own key");
    }
}
