use super::*;

#[test]
fn a_heading_slugs_as_the_forge_renders_it() {
    assert_eq!(
        slug("Output, exit codes and Ctrl-C"),
        "output-exit-codes-and-ctrl-c"
    );
    assert_eq!(slug("`encrust serve`"), "encrust-serve");
    assert_eq!(slug("Шрифт и цвет"), "шрифт-и-цвет");
}

#[test]
fn a_repeated_heading_takes_a_number() {
    let found = anchors("# Usage\n\n## Usage\n\n```sh\n# not a heading\n```\n");
    let expected: HashSet<String> = ["usage", "usage-1"].map(str::to_owned).into();
    assert_eq!(found, expected);
}

#[test]
fn links_in_code_and_with_a_scheme_are_not_checked() {
    let text = "[a](a.md) `[b](b.md)` [c](https://x.org) [d](mailto:x@y.z)\n\
                ```md\n[e](e.md)\n```\n[f](f.md#part \"title\")\n";
    assert_eq!(links(text), vec![(1, "a.md"), (5, "f.md#part")]);
}

#[test]
fn a_missing_file_and_a_missing_anchor_are_broken() {
    let root = std::env::temp_dir().join(format!("xtask-links-{}", std::process::id()));
    fs::create_dir_all(root.join("docs")).expect("the temporary directory is writable");
    fs::write(root.join("docs/b.md"), "# Present\n").expect("writable");
    let a = "[ok](b.md#present) [file](gone.md) [anchor](b.md#absent) [self](#top)\n# Top\n";
    fs::write(root.join("docs/a.md"), a).expect("writable");
    let found = broken(&root).expect("the directory is readable");
    fs::remove_dir_all(&root).expect("removable");
    assert_eq!(
        found,
        vec!["docs/a.md:1: b.md#absent", "docs/a.md:1: gone.md"]
    );
}
