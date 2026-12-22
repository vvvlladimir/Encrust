//! The files made in a browser on a touch screen, waiting for the press that shares them.

use super::Stack;
use crate::files;
use crate::i18n::tr;
use crate::status::Status;
use crate::ui::{NoticeReply, icon, notice_card_beside, theme};

/// Whether `status` says of one of these files that it was saved, which waits on the press.
pub(super) fn tells(names: &[String], status: &Status) -> bool {
    matches!(status, Status::Info(text) if names.iter().any(|name| text.contains(name)))
}

/// Share opens the system's sheet with every file in `names`, the glyph beside it downloads them,
/// and the cross lets them go.
pub(super) fn ready(stack: &mut Stack, names: &[String]) {
    let label = match names {
        [] => return,
        [name] => tr!("notice-ready-one", name = name.clone()),
        several => tr!("notice-ready-several", count = several.len()),
    };
    let NoticeReply {
        acted,
        beside,
        closed,
    } = stack
        .card("ready", |ui| {
            notice_card_beside(
                ui,
                (icon::EXPORT, theme::colors().ok),
                (&label, Some(&tr!("notice-ready-how"))),
                Some(&tr!("notice-ready-share")),
                Some((icon::SLICE_TO_FILE, &tr!("notice-ready-download"))),
                Some(&tr!("notice-ready-put-away")),
            )
        })
        .inner;
    if acted {
        files::share_ready();
    } else if beside {
        files::download_ready();
    } else if closed {
        files::put_ready_away();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_waiting_to_be_shared_is_not_called_saved() {
        let names = ["plate.goo".to_owned()];
        let info = |text: &str| Status::Info(text.to_owned());
        assert!(tells(&names, &info("Saved plate.goo")));
        assert!(!tells(&names, &info("Opened model.stl")));
        assert!(!tells(
            &names,
            &Status::Error("Cannot write plate.goo".into())
        ));
        assert!(!tells(&[], &info("Saved plate.goo")));
    }
}
