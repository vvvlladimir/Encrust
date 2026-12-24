//! A joint that fits nowhere, carried from the run that made its cut to the checks and writes
//! after it, which read a plate that says nothing of joints.

use serde_json::Value;

use super::Server;
use crate::jobs::Revision;

/// Why a revision whose joint was put in nowhere is not written.
pub(super) const UNJOINED: &str = "the joint asked of a cut fits nowhere, so its halves are \
    plain; nothing was written: change the joint, or pass `accept_defects` once the user \
    accepts them so";

/// The key of a report, and of each of its models, that a joint was put in nowhere.
const KEY: &str = "left_unjoined";

/// Whether `report` says a cut was left plain where a joint was asked.
pub(super) fn left_unjoined(report: &Value) -> bool {
    let models = report["models"].as_array().into_iter().flatten();
    (models.chain([report])).any(|said| said[KEY] == true)
}

/// Says in `report` that a cut before it was left plain, which makes it unclean.
pub(super) fn mark(report: &mut Value) {
    if let Some(report) = report.as_object_mut() {
        report.insert(KEY.to_owned(), true.into());
        report.insert("status".to_owned(), "unclean".into());
    }
}

impl Server {
    /// Whether the check kept with `revision` found a joint put in nowhere.
    pub(super) fn keeps_unjoined(&self, revision: &Revision) -> bool {
        (self.jobs.report(revision)).is_ok_and(|report| left_unjoined(&report))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_report_marked_says_so_as_one_of_its_models_does() {
        let mut report = json!({"status": "ok", "models": [{"id": 2}]});
        assert!(!left_unjoined(&report));
        mark(&mut report);
        assert!(left_unjoined(&report));
        assert_eq!(report["status"], "unclean");
        assert!(left_unjoined(
            &json!({"models": [{}, {"left_unjoined": true}]})
        ));
    }
}
