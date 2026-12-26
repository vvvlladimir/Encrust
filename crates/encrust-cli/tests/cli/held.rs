//! What a run writes beside its main output takes its place last: a project, a recipe, loops.

use std::fs;
use std::path::{Path, PathBuf};

use core_engine::project::load;

use crate::parts::write_dumbbell_stl;
use crate::support::*;

fn text(path: &Path) -> &str {
    path.to_str().expect("a temp path is UTF-8")
}

/// A file named `name` that a run before left.
fn last_good(name: &str) -> PathBuf {
    let path = output_file(name);
    fs::write(&path, "the last good run").expect("the temp folder takes a file");
    path
}

/// `args` on the test's printer and resin.
fn on_machine(args: &[&str]) -> std::process::Output {
    let (panel, resin) = (whole_panel(), test_resin());
    encrust(&[args, &["--profile", text(&panel), "-m", text(&resin)]].concat())
}

fn project_fixture() -> PathBuf {
    test_panel().with_file_name("cube.encrust")
}

#[test]
fn a_run_that_fails_leaves_every_file_it_would_have_written() {
    let model = write_box_stl("held-failed", 10.0, 12, 0);
    let dumbbell = write_dumbbell_stl("held-failed-parts");
    let cube = project_fixture();
    // The folder is not there, which the run finds out once the plate is staged.
    let nowhere = output_dir("held-nowhere").join("plate.goo");
    let gone = output_file("held-gone.stl");
    let (cube, nowhere) = (text(&cube), text(&nowhere));

    for (name, flag, args) in [
        (
            "models.encrust",
            "--project-out",
            ["slice", text(&model), "-o", nowhere],
        ),
        (
            "project.encrust",
            "--project-out",
            ["slice", cube, "-o", nowhere],
        ),
        (
            "recipe.toml",
            "--recipe-out",
            ["estimate", text(&gone), "--scale", "2"],
        ),
        (
            "loops.json",
            "--parts-loops-out",
            ["slice", text(&dumbbell), "-o", nowhere],
        ),
    ] {
        let out = last_good(&format!("held-failed-{name}"));
        let parts: &[&str] = match flag {
            "--parts-loops-out" => &["--parts", "low", "--arrange"],
            _ => &[],
        };
        let output = on_machine(&[&args[..], parts, &[flag, text(&out)]].concat());

        let said = stderr(&output);
        assert_eq!(output.status.code(), Some(1), "{name}: {said}");
        let left = fs::read(&out).expect("the file stands");
        assert!(left == b"the last good run", "{name}: {said}");
    }
}

#[test]
fn loops_never_take_the_place_of_the_file_the_run_is_for() {
    let model = write_box_stl("held-twice", 10.0, 12, 0);
    let folder = output_dir("held-twice");
    let models = batch_input("held-twice");
    fs::create_dir_all(&folder).expect("a writable temp");
    for (args, name) in [
        (&["slice", text(&model), "-o"][..], "plate.goo"),
        (&["export", text(&model), "-o"], "plate.3mf"),
        (
            &["render", text(&model), "--view", "top", "-o"],
            "plate.png",
        ),
        (&["estimate", text(&model), "--recipe-out"], "recipe.toml"),
        (&["batch", text(&models), "-o"], "batch.json"),
    ] {
        let out = folder.join(name);
        let typed = if args[0] == "batch" { &folder } else { &out };
        fs::write(&out, "the last good run").expect("the folder takes a file");
        let loops = ["--parts", "low", "--parts-loops-out", text(&out)];
        let output = on_machine(&[args, &[text(typed)], &loops].concat());

        let said = stderr(&output);
        assert_eq!(output.status.code(), Some(1), "{args:?}: {said}");
        assert!(said.contains("--parts-loops-out too"), "{args:?}: {said}");
        let left = fs::read(&out).expect("the file stands");
        assert!(left == b"the last good run", "{args:?}: {said}");
    }
}

#[test]
fn strict_leaves_the_project_and_says_so() {
    let wide = write_box_stl("held-strict", 100.0, 12, 0);
    for command in ["estimate", "render"] {
        let project = last_good(&format!("held-strict-{command}.encrust"));
        let picture = output_file("held-strict.png");
        let own: &[&str] = match command {
            "render" => &["--view", "top", "-o", text(&picture)],
            _ => &["--layer-height", "5"],
        };
        let args = [
            command,
            text(&wide),
            "--strict",
            "--project-out",
            text(&project),
        ];
        let output = on_machine(&[&args[..], own].concat());

        let said = stderr(&output);
        assert_eq!(output.status.code(), Some(3), "{command}: {said}");
        let left = fs::read(&project).expect("the file stands");
        assert!(left == b"the last good run", "{command}: {said}");
        assert!(said.contains("was not kept"), "{command}: {said}");
    }
}

#[test]
fn every_command_that_ends_well_writes_the_project() {
    let folder = output_dir("held-written");
    fs::create_dir_all(&folder).expect("a writable temp");
    let models = batch_input("held-written");
    let cube = project_fixture();
    let (goo, three_mf, png) = (
        folder.join("plate.goo"),
        folder.join("plate.3mf"),
        folder.join("plate.png"),
    );
    let cube = text(&cube);
    for args in [
        &["slice", cube, "-o", text(&goo)][..],
        &["slice", cube, "--all-plates", "-o", text(&goo)],
        &["estimate", cube],
        &["estimate", cube, "--stage-only"],
        &["estimate", cube, "--all-plates"],
        &["export", cube, "-o", text(&three_mf)],
        &["render", cube, "--view", "top", "-o", text(&png)],
        &["batch", text(&models), "-o", text(&folder), "--jobs", "1"],
    ] {
        let out = last_good("held-written.encrust");
        let output = on_machine(&[args, &["--project-out", text(&out)]].concat());

        assert!(output.status.success(), "{args:?}: {}", stderr(&output));
        let written = load(&out).unwrap_or_else(|error| panic!("{args:?}: {error}"));
        assert_eq!(written.manifest.objects.len(), 1, "{args:?}");
    }
}
