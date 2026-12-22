//! Where a file sent to a version 3 board ends up, asked of the board itself: a page may not
//! be shown the answers to its upload. See docs/formats/sdcp.md.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use web_time::Instant;

use crate::control::{CMD_FILES, Control, READY_WINDOW, RETRY_PAUSE, listed};
use crate::error::SdcpError;
use crate::printer::Printer;

/// A printer on a local network answers at once or not at all.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// The storage a file sent over the network lands on.
const ONBOARD: &str = "/local/";

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct Folder {
    url: &'static str,
}

#[derive(Deserialize)]
struct Entry {
    #[serde(default)]
    name: String,
}

impl Control {
    /// The names of the files on the board's own storage, without their folder.
    pub fn files(&mut self) -> Result<Vec<String>, SdcpError> {
        let mut fields = self.ask(CMD_FILES, Folder { url: ONBOARD }, "list its files")?;
        let entries: Vec<Entry> = listed(&mut fields, "FileList")?;
        let names = entries
            .into_iter()
            .map(|entry| match entry.name.rsplit_once('/') {
                Some((_, name)) => name.to_owned(),
                None => entry.name,
            });
        Ok(names.collect())
    }

    /// Waits up to `window` for the board to check the file it was sent and to list it.
    pub fn wait_for_file(&mut self, filename: &str, window: Duration) -> Result<(), SdcpError> {
        let deadline = Instant::now() + window;
        loop {
            // The board lists a file only once it has closed it, so a miss is asked again.
            let settled = !self.refresh_status()?.is_settling();
            if settled && self.files()?.iter().any(|name| name == filename) {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(SdcpError::NotKept {
                    filename: filename.to_owned(),
                });
            }
            self.pump(None, Instant::now() + RETRY_PAUSE)?;
        }
    }
}

/// The name a file goes under so that finding it on the board afterwards proves this one
/// landed, rather than one sent before.
pub(crate) fn free_name_on(printer: &Printer, name: &str) -> Result<String, SdcpError> {
    let files = Control::connect(printer, CONNECT_TIMEOUT)?.files()?;
    Ok(free_name(name, &files))
}

pub(crate) fn confirm(printer: &Printer, filename: &str) -> Result<(), SdcpError> {
    Control::connect(printer, CONNECT_TIMEOUT)?.wait_for_file(filename, READY_WINDOW)
}

/// `name`, numbered before its extension while the board holds a file by it.
fn free_name(name: &str, held: &[String]) -> String {
    let taken = |name: &str| held.iter().any(|file| file.eq_ignore_ascii_case(name));
    if !taken(name) {
        return name.to_owned();
    }
    let (stem, extension) = name.rsplit_once('.').unwrap_or((name, ""));
    // One more number than there are files, so one of them is free.
    (2..=held.len() + 2)
        .map(|n| match extension {
            "" => format!("{stem}-{n}"),
            _ => format!("{stem}-{n}.{extension}"),
        })
        .find(|name| !taken(name))
        .unwrap_or_else(|| name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_the_board_holds_is_numbered_before_its_extension() {
        let held = ["cube.goo".to_owned(), "Cube-2.goo".to_owned()];
        assert_eq!(free_name("dragon.goo", &held), "dragon.goo");
        assert_eq!(free_name("cube.goo", &held), "cube-3.goo");
        assert_eq!(free_name("cube", &["cube".to_owned()]), "cube-2");
    }
}
