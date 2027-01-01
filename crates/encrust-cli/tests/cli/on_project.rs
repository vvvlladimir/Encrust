//! A saved project shaped by the same flags as a model, which must come out the same.

use std::path::{Path, PathBuf};
use std::process::Output;

use serde_json::{Value, json};

use crate::support::*;

/// `command` on `args` with the test machine, its catalogue at `profiles`.
fn run(profiles: &Path, command: &str, args: &[&str]) -> Output {
    let (panel, resin) = (whole_panel(), test_resin());
    let machine = ["--profile", text(&panel), "--material", text(&resin)];
    encrust_with_profiles(
        profiles,
        &[&[command], args, &machine, &["--json"]].concat(),
    )
}

fn text(path: &Path) -> &str {
    path.to_str().expect("test paths are utf-8")
}

fn succeeded(output: &Output) -> Value {
    assert!(output.status.success(), "{}", stderr(output));
    json(output)
}

/// A catalogue whose own `mine` stands far fewer, wider tips than Medium does.
fn own_catalogue(name: &str) -> (PathBuf, PathBuf) {
    let dir = output_dir(name);
    let shown = encrust(&["profiles", "show", "medium", "--kind", "support"]);
    let own: String = (stdout(&shown).lines())
        .map(|line| match line.split(" = ").next() {
            Some("name") => "name = \"Mine\"\n".to_owned(),
            Some("contact_diameter_mm") => "contact_diameter_mm = 1.5\n".to_owned(),
            Some("contact_spacing_mm") => "contact_spacing_mm = 9.0\n".to_owned(),
            _ => format!("{line}\n"),
        })
        .collect();
    let file = dir.join("supports/mine.toml");
    std::fs::create_dir_all(dir.join("supports")).expect("the scratch dir is writable");
    std::fs::write(&file, own).expect("the scratch dir is writable");
    (dir, file)
}

/// The 20 mm cube as a model and as the project it is saved as.
fn cube_twice(name: &str, profiles: &Path, flags: &[&str]) -> (PathBuf, PathBuf) {
    let cube = write_box_stl(name, 20.0, 12, 0);
    let project = output_file(&format!("{name}.encrust"));
    let save = [&[text(&cube)], flags, &["--project-out", text(&project)]].concat();
    succeeded(&run(profiles, "estimate", &save));
    (cube, project)
}

fn contacts(report: &Value) -> Vec<Value> {
    (report["models"].as_array().expect("models").iter())
        .map(|model| model["supports"]["contacts"].clone())
        .collect()
}

#[test]
fn a_project_stands_on_the_profile_asked_as_a_model_does() {
    let (dir, mine) = own_catalogue("on-project-profiles");
    let (cube, project) = cube_twice("on-project-profile", &dir, &[]);
    let asked: [&[&str]; 6] = [
        &["--support-profile", text(&mine)],
        &["--supports", "mine"],
        &["--supports", "light"],
        &["--supports", "medium"],
        &["--supports", "heavy"],
        &["--supports", "auto"],
    ];
    let mut counts = Vec::new();
    for flags in asked {
        let stood = |given: &Path| {
            let args = [&[text(given)], flags, &["--lift", "5"]].concat();
            contacts(&succeeded(&run(&dir, "estimate", &args)))
        };
        let on_model = stood(&cube);
        assert_eq!(stood(&project), on_model, "{flags:?}");
        counts.push(on_model);
    }
    assert_eq!(counts[0], counts[1], "one profile by file and by id");
    assert_ne!(counts[0], counts[3], "the user's own is not Medium");
}

#[test]
fn a_recipe_stands_supports_by_a_profile_of_the_users_own() {
    let (dir, _) = own_catalogue("on-project-recipe");
    let leaning = write_leaning_box_stl("on-project-recipe", 20.0, 18.0, 12, 0);
    let recipe = output_file("on-project-recipe.toml");
    let by_flags = [
        text(&leaning),
        "--supports",
        "mine",
        "--recipe-out",
        text(&recipe),
    ];
    let flagged = contacts(&succeeded(&run(&dir, "estimate", &by_flags)));
    let by_recipe = [text(&leaning), "--recipe", text(&recipe)];
    assert_eq!(
        contacts(&succeeded(&run(&dir, "estimate", &by_recipe))),
        flagged
    );
    assert!(
        flagged[0].as_u64().is_some_and(|count| count > 0),
        "{flagged:?}"
    );
}

#[test]
fn an_edit_that_takes_supports_off_says_so() {
    let dir = output_dir("on-project-dropped");
    let flags = ["--supports", "medium", "--lift", "5"];
    let (_, project) = cube_twice("on-project-dropped", &dir, &flags);
    let after = |edit: &[&str]| {
        let output = run(&dir, "estimate", &[&[text(&project)], edit].concat());
        let marks: Vec<Value> = (succeeded(&output)["models"]
            .as_array()
            .expect("models")
            .iter())
        .map(|model| model["supports_dropped"].clone())
        .collect();
        (marks, stderr(&output).contains("stands on no supports now"))
    };
    assert_eq!(after(&["--cut", "z:12"]), (vec![json!(true); 2], true));
    assert_eq!(after(&["--repair"]), (vec![Value::Null], false));
    assert_eq!(after(&["--rotate", "20,0,0"]), (vec![Value::Null], false));
    let asked = ["--cut", "z:12", "--supports", "medium"];
    assert_eq!(after(&asked), (vec![Value::Null; 2], false));
}

#[test]
fn a_shell_dropped_from_a_saved_plate_takes_its_own_supports_alone() {
    let dir = output_dir("on-project-shell-dropped");
    let model = write_boxes_stl(
        "on-project-two-shells",
        &[
            ([0.0, 0.0, 0.0], [10.0, 10.0, 10.0]),
            ([20.0, 0.0, 0.0], [24.0, 4.0, 4.0]),
        ],
    );
    let project = output_file("on-project-two-shells.encrust");
    let made = ["--supports", "medium", "--lift", "5", "--project-out"];
    let args = [&[text(&model)], &made[..], &[text(&project)]].concat();
    let had = contacts(&succeeded(&run(&dir, "estimate", &args)))[0].clone();

    let edits = output_file("on-project-drop-shell.json");
    let mend = r#"[{"edit": "mend", "object": 1, "drop_shells": [2]}]"#;
    std::fs::write(&edits, mend).expect("the output folder takes a file");
    for asked in [["--drop-shells", "2"], ["--edits", text(&edits)]] {
        let output = run(&dir, "estimate", &[&[text(&project)], &asked[..]].concat());
        let report = succeeded(&output);
        let removed = report["models"][0]["supports_removed"].as_u64();
        let removed = removed.expect("the small shell stood on some");
        assert_eq!(
            contacts(&report)[0].as_u64(),
            had.as_u64().map(|had| had - removed)
        );
        assert!(report["models"][0]["supports_dropped"].is_null());
        assert!(stderr(&output).contains("lost"), "{}", stderr(&output));
    }

    let grown = [
        text(&model),
        "--supports",
        "medium",
        "--lift",
        "5",
        "--edits",
    ];
    let report = succeeded(&run(
        &dir,
        "estimate",
        &[&grown[..], &[text(&edits)]].concat(),
    ));
    let removed = report["models"][0]["supports_removed"].as_u64();
    assert_eq!(
        contacts(&report)[0].as_u64(),
        had.as_u64()
            .zip(removed)
            .map(|(had, removed)| had - removed),
        "supports the flags grew are counted after the edits"
    );

    let then_anew = output_file("on-project-drop-shell-anew.json");
    let supports = r#"{"edit": "supports", "object": 1, "profile": "medium", "anew": true}"#;
    let mend = mend.trim_end_matches(']');
    std::fs::write(&then_anew, format!("{mend}, {supports}]")).expect("writable");
    for anew in [
        &["--drop-shells", "2", "--supports", "medium"][..],
        &["--edits", text(&then_anew)],
    ] {
        let output = run(&dir, "estimate", &[&[text(&project)], anew].concat());
        let report = succeeded(&output);
        assert!(
            report["models"][0]["supports_removed"].is_null(),
            "{anew:?}"
        );
        assert!(!stderr(&output).contains("lost"), "{}", stderr(&output));
    }
}

#[test]
fn only_the_supports_placed_by_hand_are_left_on_a_supported_project() {
    let dir = output_dir("on-project-by-hand");
    let flags = ["--supports", "medium", "--lift", "5"];
    let (_, project) = cube_twice("on-project-by-hand", &dir, &flags);
    let args = [
        text(&project),
        "--supports",
        "medium",
        "--support-only-at",
        "--support-at",
    ];
    let under = middle_under();
    let report = succeeded(&run(&dir, "estimate", &[&args[..], &[&under]].concat()));
    assert_eq!(contacts(&report), [json!(1)], "the forty it had are gone");
}

#[test]
fn points_for_supports_on_a_project_with_no_profile_are_refused() {
    let dir = output_dir("on-project-points-alone");
    let flags = ["--supports", "medium", "--lift", "5"];
    let (_, project) = cube_twice("on-project-points-alone", &dir, &flags);
    let under = middle_under();
    let merge = format!("{under};45,45,5");
    for (flag, point) in [
        ("--support-at", &under),
        ("--shown-at", &under),
        ("--merge-supports", &merge),
    ] {
        let output = run(&dir, "estimate", &[text(&project), flag, point]);
        assert!(!output.status.success(), "{flag} was taken silently");
        assert!(
            stderr(&output).contains("--supports"),
            "{}",
            stderr(&output)
        );
    }
}

/// The middle of the lifted cube's underside on the whole panel.
fn middle_under() -> String {
    "40,40,5".to_owned()
}

#[test]
fn a_project_reports_the_pose_the_search_chose() {
    let dir = output_dir("on-project-oriented");
    let (_, project) = cube_twice("on-project-oriented", &dir, &[]);
    let report = succeeded(&run(&dir, "estimate", &[text(&project), "--orient"]));
    assert!(!report["models"][0]["oriented"].is_null(), "{report}");
}

#[test]
fn a_supported_project_stands_anew_on_the_profile_asked() {
    let dir = output_dir("on-project-anew");
    let heavy = ["--supports", "heavy", "--lift", "5"];
    let (cube, project) = cube_twice("on-project-anew", &dir, &heavy);
    let stood = |given: &Path| {
        let args = [text(given), "--supports", "light", "--lift", "5"];
        contacts(&succeeded(&run(&dir, "estimate", &args)))
    };
    assert_eq!(stood(&project), stood(&cube));
}

#[test]
fn several_projects_refuse_the_flags_that_shape_models() {
    let dir = output_dir("on-project-several");
    let (_, project) = cube_twice("on-project-several", &dir, &[]);
    let shaping: [&[&str]; 8] = [
        &["--repair"],
        &["--drop-shells", "1"],
        &["--scale", "2"],
        &["--rotate", "45,0,0"],
        &["--only", "1"],
        &["--hollow", "1"],
        &["--supports", "medium"],
        &["--support-islands"],
    ];
    for flags in shaping {
        let args = [&[text(&project), text(&project)], flags].concat();
        let output = run(&dir, "estimate", &args);
        let said = stderr(&output);
        assert_eq!(output.status.code(), Some(1), "{flags:?}: {said}");
        assert!(said.contains("--project-out"), "{flags:?}: {said}");
    }
}

#[test]
fn a_project_no_stack_holds_is_refused_before_it_is_hollowed() {
    let dir = output_dir("on-project-tall");
    let (_, project) = cube_twice("on-project-tall", &dir, &[]);
    let args = [text(&project), "--scale", "1000", "--hollow", "2"];
    let output = run(&dir, "estimate", &args);
    assert_eq!(output.status.code(), Some(1));
    let said = stderr(&output);
    assert!(said.contains("100000 layers"), "{said}");
}

fn standing_and_trunks(report: &Value) -> (Value, Value) {
    let supports = &report["models"][0]["supports"];
    (supports["standing"].clone(), supports["trunks"].clone())
}

#[test]
fn a_saved_project_counts_its_supports_as_the_run_that_stood_them() {
    let dir = output_dir("on-project-counted");
    let model = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-prints/crustling.stl");
    let project = output_file("on-project-counted.encrust");
    let save = [text(&model), "--supports", "medium", "--lift", "5"];
    let save = [&save[..], &["--project-out", text(&project)]].concat();
    let fresh = succeeded(&run(&dir, "estimate", &save));
    let stood = standing_and_trunks(&fresh);
    let read = standing_and_trunks(&succeeded(&run(&dir, "estimate", &[text(&project)])));
    assert_eq!(read, stood, "as saved");

    let tip = &fresh["models"][0]["supports"]["contacts_at_mm"][0];
    let tip = format!("{},{},{}", tip[0], tip[1], tip[2]);
    let drained = output_file("on-project-counted-drained.encrust");
    let drill = [
        text(&project),
        "--hollow",
        "2",
        "--drain-at",
        &tip,
        "--drain",
        "3",
    ];
    let drill = [&drill[..], &["--project-out", text(&drained)]].concat();
    succeeded(&run(&dir, "estimate", &drill));
    let regrown = succeeded(&run(&dir, "estimate", &[text(&drained)]));
    let mended = [text(&project), "--drop-shells", "2"];
    let mended = succeeded(&run(&dir, "estimate", &mended));
    assert!(mended["models"][0]["supports_removed"].is_u64(), "{mended}");
    for report in [regrown, mended] {
        let count = |value: Value| value.as_u64().expect("a count");
        let (standing, trunks) = standing_and_trunks(&report);
        let (standing, trunks) = (count(standing), count(trunks));
        assert!(trunks < standing, "trees carry tips together: {report}");
    }
}

#[test]
fn a_mend_after_the_supports_counts_them_as_the_project_written_opens() {
    let dir = output_dir("on-project-recounted");
    let model = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-prints/crustling.stl");
    let edits = output_file("on-project-recounted.json");
    let mend = r#"[{"edit": "mend", "object": 1, "drop_shells": [2]}]"#;
    std::fs::write(&edits, mend).expect("the output folder takes a file");
    let project = output_file("on-project-recounted.encrust");
    let grown = [text(&model), "--supports", "medium", "--lift", "5"];
    let mended = ["--edits", text(&edits), "--project-out", text(&project)];
    let report = succeeded(&run(&dir, "estimate", &[&grown[..], &mended].concat()));
    assert!(report["models"][0]["supports_removed"].is_u64(), "{report}");

    let opened = succeeded(&run(&dir, "estimate", &[text(&project)]));
    assert_eq!(standing_and_trunks(&report), standing_and_trunks(&opened));
}
