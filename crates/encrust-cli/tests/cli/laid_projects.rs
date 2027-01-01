//! Several projects given to one run: what each brings, and what it is said to leave out.

use crate::plate::{project_on, two_plate_project_on};
use crate::support::*;

#[test]
fn projects_laid_together_say_the_plates_each_leaves_out() {
    let two = two_plate_project_on("laid-leaves-out", ["elegoo-saturn-4-ultra"; 2]);
    let one = project_on("laid-leaves-out-one", "elegoo-saturn-4-ultra");
    let resin = test_resin();
    for all in [None, Some("--all-plates")] {
        let mut args = vec![
            one.to_str().expect("the temp dir is UTF-8"),
            two.to_str().expect("the temp dir is UTF-8"),
            "--material",
            resin.to_str().expect("the fixture path is UTF-8"),
        ];
        args.extend(all);
        let output = estimate(&args);
        assert!(output.status.success(), "{}", stderr(&output));
        let said = stderr(&output);
        assert!(
            said.contains("laid-leaves-out.encrust has 1 more plate(s)"),
            "{all:?}: {said}"
        );
        assert!(!said.contains("laid-leaves-out-one.encrust has"), "{said}");
    }
}
