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
fn one_file_typed_two_ways_is_still_one() {
    let model = write_box_stl("held-typed", 10.0, 12, 0);
    let folder = output_dir("held-typed");
    fs::create_dir_all(folder.join("in")).expect("a writable temp");
    let out = folder.join("plate.goo");
    let round = folder.join("in").join("..").join("plate.goo");
    let mut typed = vec![round];
    if cfg!(any(target_os = "macos", windows)) {
        typed.push(folder.join("PLATE.goo"));
    }
    for loops in &typed {
        let args = ["slice", text(&model), "-o", text(&out), "--parts", "low"];
        let output = on_machine(&[&args[..], &["--parts-loops-out", text(loops)]].concat());

        let said = stderr(&output);
        assert_eq!(output.status.code(), Some(1), "{loops:?}: {said}");
        assert!(said.contains("--parts-loops-out too"), "{loops:?}: {said}");
        assert!(!out.exists(), "{loops:?} wrote a file");
    }
}

#[test]
fn loops_never_take_the_place_of_the_output_nobody_typed() {
    let model = write_box_stl("held-untyped", 10.0, 12, 0);
    let folder = output_dir("held-untyped");
    fs::create_dir_all(&folder).expect("a writable temp");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_encrust"))
        .current_dir(&folder)
        .args(["slice", text(&model), "--profile", text(&whole_panel())])
        .args(["-m", text(&test_resin()), "--parts", "low"])
        .args(["--parts-loops-out", "out"])
        .output()
        .expect("the encrust binary runs");

    let said = stderr(&output);
    assert_eq!(output.status.code(), Some(1), "{said}");
    assert!(said.contains("--parts-loops-out too"), "{said}");
    assert!(!folder.join("out").exists(), "nothing was written");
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

/// The project's panel on a network where its one printer, idle, takes no file.
fn panel_refusing_files() -> PathBuf {
    use std::io::{Read as _, Write as _};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("loopback binds");
    let address = listener.local_addr().expect("a bound socket has one");
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut request = [0u8; 4096];
            let read = stream.read(&mut request).unwrap_or_default();
            let (code, body) = match request[..read].starts_with(b"GET") {
                true => ("200 OK", r#"{"printer":{"state":"IDLE"}}"#),
                false => ("507 Insufficient Storage", ""),
            };
            let length = body.len();
            let _ = write!(
                stream,
                "HTTP/1.1 {code}\r\nConnection: close\r\nContent-Length: {length}\r\n\r\n{body}"
            );
        }
    });
    let panel = project_fixture().with_file_name("project-panel.toml");
    let panel = fs::read_to_string(panel).expect("a fixture");
    let path = output_file("held-unsent-panel.toml");
    let text =
        format!("connection = \"prusa-link\"\n{panel}\n[[machines]]\naddress = \"{address}\"\n");
    fs::write(&path, text).expect("a writable temp");
    path
}

#[test]
fn a_plate_the_printer_would_not_take_leaves_the_project_written() {
    let project = last_good("held-unsent.encrust");
    let (panel, resin) = (panel_refusing_files(), test_resin());
    let goo = output_file("held-unsent.goo");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_encrust"))
        .env("ENCRUST_PRUSALINK_KEY", "k3y")
        .args(["slice", text(&project_fixture()), "--all-plates", "--send"])
        .args(["--profile", text(&panel), "-m", text(&resin)])
        .args(["-o", text(&goo), "--project-out", text(&project)])
        .output()
        .expect("the encrust binary runs");

    let said = stderr(&output);
    assert_eq!(output.status.code(), Some(1), "{said}");
    assert!(said.contains("not every plate was sent"), "{said}");
    load(&project).expect("the plates cut stand, and so does their project");
}
