//! The picture of a file sent from a page, kept because a board seldom lets a page read its own
//! (docs/formats/sdcp.md). Kept by `web::pictures`; here is which print it is of.

use printer_link::{State, Task, Wire};

/// What the entries of kept pictures begin with.
pub const PREFIX: &str = "picture-of-";

/// How far a board's clock, which some set to local time, may stand from the page's.
const CLOCKS_APART_S: u64 = 24 * 60 * 60;

/// The entry the picture of `file`, as it is named on the printer at `wire`, is kept in. Only a
/// board is sent to from a page.
pub fn entry(wire: &Wire, file: &str) -> Option<String> {
    let Wire::Sdcp(board) = wire else {
        return None;
    };
    let name = file.rsplit('/').next().unwrap_or(file);
    Some(format!("{PREFIX}{}-{name}.png", board.mainboard_id))
}

/// The file a picture is asked of: a remembered print's, or that of the one under way.
pub fn file_of<'a>(state: &'a State, task: Option<&'a Task>) -> Option<&'a str> {
    match task {
        Some(task) => Some(task.file_name()),
        None => state.file.as_deref(),
    }
}

/// Whether a picture kept at `kept_s` is of a print begun at `begun_s`, both unix seconds. A print
/// from before it was of another file by that name, deleted from the printer since.
pub fn is_of(kept_s: u64, begun_s: u64) -> bool {
    begun_s.saturating_add(CLOCKS_APART_S) >= kept_s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::tests::a_printer;

    #[test]
    fn a_print_finds_its_picture_by_the_name_the_file_landed_under() {
        let wire = Wire::Sdcp(a_printer("aa"));
        let kept = entry(&wire, "cube-2.goo");
        let task = Task {
            task_name: "/media/mmcblk0p3/cube-2.goo".to_owned(),
            ..Task::default()
        };
        let under_way = State {
            file: Some("cube-2.goo".to_owned()),
            ..State::default()
        };
        for task in [Some(&task), None] {
            let file = file_of(&under_way, task).expect("both name their file");
            assert_eq!(entry(&wire, file), kept);
        }
        let other = Wire::Sdcp(a_printer("bb"));
        assert_ne!(entry(&other, "cube-2.goo"), kept, "each board has its own");
    }

    #[test]
    fn a_print_older_than_the_picture_was_of_another_file() {
        let kept_s = 1_800_000_000;
        assert!(is_of(kept_s, kept_s + 60), "printed after it was sent");
        assert!(is_of(kept_s, kept_s - 3 * 3600), "a board on local time");
        assert!(!is_of(kept_s, kept_s - 3 * 86_400), "three days before");
    }
}
