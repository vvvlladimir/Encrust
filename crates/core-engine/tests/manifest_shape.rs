//! What `project.json` holds, held to the format number it is written under: a field, a type
//! or an enum value that comes or goes once a release has written that format fails here.

use std::path::Path;

use core_engine::project::{Manifest, VERSION};

#[path = "manifest_shape/tracer.rs"]
mod tracer;

/// Set to write the shape down anew, once the format number is right.
const BLESS: &str = "ENCRUST_BLESS_MANIFEST";

/// The last release: the crates keep its version until the next one is cut.
const LAST_RELEASE: &str = env!("CARGO_PKG_VERSION");

/// The format a shape was written down under, and the last release before that format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Format<'a> {
    version: u32,
    after: &'a str,
}

impl<'a> Format<'a> {
    /// The format named by the first line of `text`.
    fn of(text: &'a str) -> Option<Self> {
        let (version, after) = (text.lines().next()?)
            .strip_prefix("format ")?
            .split_once(" after release ")?;
        Some(Self {
            version: version.parse().ok()?,
            after,
        })
    }

    /// Whether a release has written it, where the last one is `last_release`.
    fn shipped(self, last_release: &str) -> bool {
        self.after != last_release
    }

    /// The number a manifest of another shape than this format's is written under.
    fn for_a_change(self, last_release: &str) -> u32 {
        self.version + u32::from(self.shipped(last_release))
    }
}

#[test]
fn what_a_project_holds_changes_only_with_a_format_no_release_has_written() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/manifest_shape/shape.txt");
    let kept = std::fs::read_to_string(&path).expect("the shape is committed");
    let format = Format::of(&kept).expect("its first line names its format");
    let shape = tracer::shape_of::<Manifest>().expect("every type of the manifest is traced");
    let (new, old): (Vec<&str>, Vec<&str>) = (
        shape.iter().map(String::as_str).collect(),
        kept.lines().skip(1).collect(),
    );
    if new == old && VERSION == format.version {
        return;
    }
    let added: Vec<_> = new.iter().filter(|line| !old.contains(line)).collect();
    let gone: Vec<_> = old.iter().filter(|line| !new.contains(line)).collect();
    let wanted = format.for_a_change(LAST_RELEASE);
    let why = if format.shipped(LAST_RELEASE) {
        "a release has written it"
    } else {
        "no release has written it yet, so the next one's changes share it"
    };
    assert!(
        VERSION == wanted,
        "project.json was last written down as format {}, and {why}: VERSION in \
         project/header.rs is {VERSION} and has to be {wanted}, and MIN_READER what \
         docs/formats/encrust-project.md says.\nadded: {added:#?}\ngone: {gone:#?}",
        format.version
    );
    assert!(
        std::env::var_os(BLESS).is_some(),
        "project.json changed, rightly as format {VERSION}: run this test once with {BLESS}=1 \
         and commit {}\nadded: {added:#?}\ngone: {gone:#?}",
        path.display()
    );
    let now = format!(
        "format {VERSION} after release {LAST_RELEASE}\n{}\n",
        shape.join("\n")
    );
    std::fs::write(&path, now).expect("the crate's tests are writable");
}

#[test]
fn a_change_before_the_next_release_shares_the_format_already_raised() {
    let format = Format::of("format 10 after release 0.11.0\nArray.rows: u32\n")
        .expect("a well-formed first line");
    assert_eq!((format.version, format.after), (10, "0.11.0"));
    assert_eq!(format.for_a_change("0.11.0"), 10);
}

#[test]
fn the_first_change_after_a_release_raises_the_format_it_wrote() {
    let format = Format {
        version: 10,
        after: "0.11.0",
    };
    assert_eq!(format.for_a_change("0.12.0"), 11);
}
