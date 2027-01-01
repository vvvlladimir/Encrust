//! Where the preferences are kept: a file at the desk, the page's own storage in a browser.

#[cfg(not(target_arch = "wasm32"))]
pub use desk::{set_aside, text, write};
#[cfg(target_arch = "wasm32")]
pub use page::{set_aside, text, write};

#[cfg(not(target_arch = "wasm32"))]
mod desk {
    use std::path::{Path, PathBuf};

    /// Beside the user's profile directory, because both are this application's own settings
    /// and a user moving one expects the other to follow.
    fn file() -> Option<PathBuf> {
        let dir = printer_profiles::user_dir()?;
        Some(dir.with_file_name("preferences.json"))
    }

    pub fn text() -> Option<String> {
        let bytes = std::fs::read(file()?).ok()?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    pub fn write(text: &str) {
        if let Some(path) = file() {
            let _ = write_to(&path, text);
        }
    }

    /// Copies the file to `preferences.unread.json` beside it.
    pub fn set_aside() {
        if let Some(path) = file() {
            let _ = copy_aside(&path);
        }
    }

    /// The old file stands until the new one is whole, so a crash halfway loses neither.
    fn write_to(path: &Path, text: &str) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        core_pipeline::replace_with(path, text)
    }

    fn copy_aside(path: &Path) -> std::io::Result<u64> {
        std::fs::copy(path, path.with_extension("unread.json"))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// A folder of the test's own, not made yet.
        fn folder(name: &str) -> PathBuf {
            let name = format!("encrust-prefs-{name}-{}", std::process::id());
            let folder = std::env::temp_dir().join(name);
            let _ = std::fs::remove_dir_all(&folder);
            folder
        }

        #[test]
        fn a_save_makes_its_folder_and_leaves_one_whole_file() {
            let folder = folder("save");
            let path = folder.join("preferences.json");
            for text in ["{}", "{\"resin\":\"grey\"}"] {
                write_to(&path, text).expect("the temporary directory is writable");
                assert_eq!(std::fs::read_to_string(&path).expect("written"), text);
            }
            let files = std::fs::read_dir(&folder).expect("made").count();
            assert_eq!(files, 1, "nothing half-written is left beside it");
        }

        #[test]
        fn a_file_set_aside_outlives_the_next_save() {
            let folder = folder("aside");
            let path = folder.join("preferences.json");
            write_to(&path, "not json").expect("written");
            copy_aside(&path).expect("copied");
            write_to(&path, "{}").expect("written");
            let kept = std::fs::read_to_string(folder.join("preferences.unread.json"));
            assert_eq!(kept.expect("the copy is there"), "not json");
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod page {
    const KEY: &str = "encrust.preferences";

    pub fn text() -> Option<String> {
        crate::web::remembered(KEY)
    }

    pub fn write(text: &str) {
        crate::web::remember(KEY, text);
    }

    pub fn set_aside() {
        if let Some(text) = text() {
            crate::web::remember("encrust.preferences.unread", &text);
        }
    }
}
