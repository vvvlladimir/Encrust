//! What stands where a run writes: the last good file, the model itself, a stack before.

use std::fs;
use std::path::Path;

use crate::support::*;

fn text(path: &Path) -> &str {
    path.to_str().expect("a temp path is UTF-8")
}

/// Slices `model` for the test panel into `out` with `extra`.
fn sliced(model: &Path, out: &Path, extra: &[&str]) -> std::process::Output {
    let panel = test_panel();
    let mut args = vec![text(model), "--profile", text(&panel), "-o", text(out)];
    args.extend_from_slice(extra);
    slice(&args)
}

/// The test's cube already sliced into a `.goo`, and the bytes that file holds.
fn sliced_before(name: &str) -> (std::path::PathBuf, std::path::PathBuf, Vec<u8>) {
    let model = write_box_stl(name, 10.0, 12, 0);
    let out = output_file(&format!("{name}.goo"));
    let output = sliced(&model, &out, &["--layer-height", "1"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let bytes = fs::read(&out).expect("the file was written");
    (model, out, bytes)
}

#[test]
fn a_run_that_fails_leaves_the_file_of_the_run_before() {
    let model = write_box_stl("outputs-failed", 10.0, 12, 0);
    let out = output_file("outputs-failed.goo");
    let resin = test_resin();
    let sliced = |extra: &[&str]| {
        let printer = ["--printer", "elegoo-saturn-4-ultra", "--layer-height", "2"];
        let files = [text(&model), "-o", text(&out), "-m", text(&resin)];
        slice(&[&files[..], &printer[..], extra].concat())
    };
    let output = sliced(&[]);
    assert!(output.status.success(), "{}", stderr(&output));
    let before = fs::read(&out).expect("the file was written");

    // This machine reads one exposure for the stack, which the writer finds out at the file.
    let output = sliced(&["--exposure-at", "2:4:5"]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("cannot vary by height"),
        "{}",
        stderr(&output)
    );
    assert_eq!(fs::read(&out).expect("the file still stands"), before);
}

#[test]
fn strict_leaves_the_file_of_the_run_before() {
    let (_, out, before) = sliced_before("outputs-strict");
    let wide = write_box_stl("outputs-strict-wide", 30.0, 12, 0);
    let output = sliced(&wide, &out, &["--layer-height", "5", "--strict"]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert_eq!(fs::read(&out).expect("the file still stands"), before);
}

#[test]
fn a_file_converts_into_itself() {
    let (_, out, before) = sliced_before("outputs-converted");
    let panel = test_panel();
    let args = |to: &Path| {
        let args = ["convert", text(&out), "--profile", text(&panel)].map(str::to_owned);
        [&args[..], &["-o".to_owned(), text(to).to_owned()]].concat()
    };
    let run = |args: &[String]| encrust(&args.iter().map(String::as_str).collect::<Vec<_>>());

    let missing = std::env::temp_dir().join("encrust-cli-no-such-folder/a.goo");
    assert!(!run(&args(&missing)).status.success());
    assert_eq!(fs::read(&out).expect("the source stands"), before);

    let output = run(&args(&out));
    assert!(output.status.success(), "{}", stderr(&output));
    let info = json(&encrust(&["--json", "info", text(&out)]));
    assert_eq!(info["file"]["layers"], 10, "10 mm at 1 mm a layer: {info}");
}

#[test]
fn a_project_is_written_to_an_encrust_file_alone() {
    let model = write_box_stl("outputs-project", 10.0, 12, 0);
    let before = fs::read(&model).expect("the model was written");
    let output = estimate(&[
        text(&model),
        "--standard-machine",
        "--project-out",
        text(&model),
    ]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains(".encrust"), "{}", stderr(&output));
    assert_eq!(fs::read(&model).expect("the model stands"), before);
}

#[test]
fn an_export_never_takes_the_place_of_a_model_it_reads() {
    let model = write_box_stl("outputs-export", 10.0, 12, 0);
    let before = fs::read(&model).expect("the model was written");
    let plate = output_file("outputs-export.toml");
    fs::write(&plate, format!("[[model]]\npath = {:?}\n", text(&model))).expect("a writable temp");
    for input in [&model, &plate] {
        let output = encrust(&["export", text(input), "-o", text(&model)]);
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        assert!(stderr(&output).contains("read from"), "{}", stderr(&output));
        assert_eq!(fs::read(&model).expect("the model stands"), before);
    }
}

#[test]
fn a_recipe_never_takes_the_place_of_the_model_it_is_read_for() {
    let model = write_box_stl("outputs-recipe", 10.0, 12, 0);
    let before = fs::read(&model).expect("the model was written");
    let output = estimate(&[text(&model), "--recipe-out", text(&model)]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(fs::read(&model).expect("the model stands"), before);
}

#[test]
fn a_shorter_stack_takes_the_place_of_the_one_before_and_of_nothing_else() {
    let model = write_box_stl("outputs-stack", 10.0, 12, 0);
    let out = output_dir("outputs-stack");
    assert!(
        sliced(&model, &out, &["--layer-height", "1"])
            .status
            .success()
    );
    fs::write(out.join("notes.txt"), "mine").expect("the directory is writable");

    assert!(
        sliced(&model, &out, &["--layer-height", "5"])
            .status
            .success()
    );
    assert_eq!(written_layers(&out), 3, "10 mm at 5 mm a layer, and a note");
    assert!(out.join("notes.txt").exists());
}

#[test]
fn a_strict_stack_leaves_the_directory_as_it_was() {
    let model = write_box_stl("outputs-stack-strict", 10.0, 12, 0);
    let wide = write_box_stl("outputs-stack-wide", 30.0, 12, 0);
    let out = output_dir("outputs-stack-strict");
    assert!(
        sliced(&model, &out, &["--layer-height", "5"])
            .status
            .success()
    );
    let before = fs::read(out.join("layer_0000.png")).expect("the layer was written");

    let output = sliced(&wide, &out, &["--layer-height", "5", "--strict"]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert_eq!(written_layers(&out), 2);
    assert_eq!(
        fs::read(out.join("layer_0000.png")).expect("the layer stands"),
        before
    );
}

#[test]
fn a_misspelt_extension_is_refused_and_a_directory_with_a_dot_is_not() {
    let model = write_box_stl("outputs-misspelt", 10.0, 12, 0);
    let typo = output_file("outputs-misspelt.gooo");
    let output = sliced(&model, &typo, &["--layer-height", "5"]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let said = stderr(&output);
    assert!(said.contains(".gooo") && said.contains("goo, "), "{said}");
    assert!(!said.contains("pws,"), "a container only read: {said}");
    assert!(!typo.exists(), "nothing was written");

    let folder = output_file("outputs-stack.v2");
    let slashed = std::path::PathBuf::from(format!("{}/", text(&folder)));
    for named in [&slashed, &folder] {
        let output = sliced(&model, named, &["--layer-height", "5"]);
        assert!(output.status.success(), "{}", stderr(&output));
    }
    assert!(folder.join("layer_0000.png").exists() || folder.join("layer_0001.png").exists());
    fs::remove_dir_all(&folder).expect("the test made it");
}

#[test]
fn a_model_wholly_off_the_plate_writes_nothing() {
    let model = write_box_stl("outputs-off", 10.0, 12, 0);
    for name in ["outputs-off.goo", "outputs-off"] {
        let out = output_file(name);
        let away = ["--layer-height", "5", "--move", "500,500,0"];
        let output = sliced(&model, &out, &away);
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("print nothing"),
            "{}",
            stderr(&output)
        );
        assert!(!out.exists(), "{name} was written");

        let strict = sliced(&model, &out, &[&away[..], &["--strict"]].concat());
        assert_eq!(strict.status.code(), Some(3), "{}", stderr(&strict));
    }
}

#[test]
fn a_number_that_is_none_is_a_wrong_argument() {
    let model = write_box_stl("outputs-nan", 10.0, 12, 0);
    let out = output_file("outputs-nan.goo");
    for typed in [
        ["--layer-height", "nan"],
        ["--move", "nan,0,0"],
        ["--rotate", "0,inf,0"],
        ["--scale", "nan"],
        ["--lift", "inf"],
        ["--exposure-at", "2:4:nan"],
        ["--lift-speed", "0"],
        ["--retract-speed", "0"],
    ] {
        let output = sliced(&model, &out, &typed);
        assert_eq!(output.status.code(), Some(2), "{typed:?} was taken");
        assert!(!out.exists(), "{typed:?} wrote a file");
    }
}

/// A saved project of the test's own, and the bytes that file holds.
fn project_before(name: &str) -> (std::path::PathBuf, Vec<u8>) {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cube.encrust");
    let project = output_file(&format!("{name}.encrust"));
    fs::copy(fixture, &project).expect("a writable temp");
    let bytes = fs::read(&project).expect("the project was copied");
    (project, bytes)
}

/// Runs `args`, which must be refused with `why` and leave `file` holding `before`.
fn refused(args: &[&str], why: &str, (file, before): (&Path, &[u8])) {
    let output = encrust(args);
    let said = stderr(&output);
    assert_eq!(output.status.code(), Some(1), "{args:?}: {said}");
    assert!(said.contains(why), "{args:?}: {said}");
    assert!(
        fs::read(file).expect("the file stands") == before,
        "{args:?} wrote over {}",
        file.display()
    );
}

#[test]
fn only_a_project_takes_the_place_of_a_project() {
    let (model, goo, _) = sliced_before("outputs-over-project");
    let (project, before) = project_before("outputs-over-project");
    let (model, goo, out) = (text(&model), text(&goo), text(&project));
    let loops = ["--parts", "low", "--parts-loops-out", out];
    for args in [
        &["test-print", "detail", "-o", out][..],
        &["profiles", "show", "elegoo-saturn-4-ultra", "-o", out],
        &["info", goo, "--layer", "1", "--png", out],
        &["info", goo, "--thumbnail", out],
        &["printer", "picture", "127.0.0.1", "-o", out],
        &["estimate", model, "--recipe-out", out],
        &[&["estimate", model, "--standard-machine"][..], &loops].concat(),
    ] {
        refused(args, "--project-out", (&project, &before));
    }
}

#[test]
fn an_output_never_takes_the_place_of_a_file_its_run_reads() {
    let (model, goo, sliced) = sliced_before("outputs-over-input");
    let before = fs::read(&model).expect("the model was written");
    let (stl, layer) = (text(&model), text(&goo));
    let png = ["info", layer, "--layer", "1", "--png", layer];
    refused(&png, "read from", (&goo, &sliced));
    let thumbnail = ["info", layer, "--thumbnail", layer];
    refused(&thumbnail, "read from", (&goo, &sliced));
    let loops = ["--parts", "low", "--parts-loops-out", stl];
    let args = [&["estimate", stl, "--standard-machine"][..], &loops].concat();
    refused(&args, "read from", (&model, &before));
}

#[test]
fn an_output_never_takes_the_place_of_a_file_its_job_is_read_from() {
    let model = write_box_stl("outputs-over-job", 10.0, 12, 0);
    let copied = |from: std::path::PathBuf, name: &str| {
        let to = output_file(name);
        fs::copy(from, &to).expect("a writable temp");
        to
    };
    let panel = copied(test_panel(), "outputs-over-job-panel.toml");
    let resin = copied(test_resin(), "outputs-over-job-resin.toml");
    let edits = output_file("outputs-over-job-edits.json");
    fs::write(&edits, "[]").expect("a writable temp");
    let machine = ["--profile", text(&panel), "-m", text(&resin)];
    for file in [&panel, &resin, &edits] {
        let before = fs::read(file).expect("the file was written");
        let run = ["estimate", text(&model), "--edits", text(&edits)];
        let args = [&run[..], &machine, &["--recipe-out", text(file)]].concat();
        refused(&args, "read from", (file, &before));
    }
}

/// A link at `link` to `file`, in the place of one a run before left.
#[cfg(unix)]
fn link_to(file: &Path, link: std::path::PathBuf) -> std::path::PathBuf {
    let _ = fs::remove_file(&link);
    std::os::unix::fs::symlink(file, &link).expect("unix has links");
    link
}

#[cfg(unix)]
#[test]
fn a_link_to_a_project_is_refused_as_the_project_is() {
    let (model, goo, _) = sliced_before("outputs-link");
    let (project, before) = project_before("outputs-link");
    let panel = test_panel();
    let (model, goo, read) = (text(&model), text(&goo), text(&project));
    let on_panel = ["--profile", text(&panel)];
    let [to_goo, to_stl, to_png] = ["link.goo", "link.stl", "link.png"]
        .map(|extension| link_to(&project, project.with_extension(extension)));
    let (to_goo, to_stl, to_png) = (text(&to_goo), text(&to_stl), text(&to_png));
    for args in [
        [&["slice", model, "-o", to_goo][..], &on_panel].concat(),
        [&["convert", goo, "-o", to_goo][..], &on_panel].concat(),
        vec!["export", model, "-o", to_stl],
        vec!["render", model, "--view", "iso", "-o", to_png],
    ] {
        refused(&args, "--project-out", (&project, &before));
    }
    for args in [
        [&["slice", read, "-o", to_goo][..], &on_panel].concat(),
        vec!["render", read, "--view", "iso", "-o", to_png],
    ] {
        refused(&args, "read from", (&project, &before));
    }
}

#[cfg(unix)]
#[test]
fn a_file_the_run_names_itself_is_held_to_the_same() {
    let model = write_box_stl("outputs-named", 10.0, 12, 0);
    let (project, before) = project_before("outputs-named");
    let (panel, resin) = (test_panel(), test_resin());
    let machine = ["--profile", text(&panel), "-m", text(&resin)];

    let typed = project.with_extension("goo");
    link_to(
        &project,
        project.with_file_name("encrust-cli-out-outputs-named-plate-1.goo"),
    );
    let plates = ["slice", text(&project), "--all-plates", "-o", text(&typed)];
    let args = [&plates[..], &machine].concat();
    refused(&args, "read from", (&project, &before));

    let folder = output_dir("outputs-named-saved");
    fs::create_dir_all(&folder).expect("a writable temp");
    link_to(&project, folder.join("saved.goo"));
    let recipe = output_file("outputs-named.toml");
    let step = format!(
        "do = \"save\"\nset = {{ folder = {:?}, name = \"saved\" }}\n",
        text(&folder)
    );
    fs::write(&recipe, format!("name = \"Saving\"\n[[step]]\n{step}")).expect("a writable temp");
    let saving = ["slice", text(&model), "--recipe", text(&recipe)];
    let args = [&saving[..], &machine].concat();
    refused(&args, "--project-out", (&project, &before));
}

#[cfg(unix)]
#[test]
fn a_batch_refuses_a_link_to_a_project_before_it_cuts_a_model() {
    let folder = batch_input("outputs-batch-link");
    let (project, before) = project_before("outputs-batch-link");
    let out = output_dir("outputs-batch-link-out");
    fs::create_dir_all(&out).expect("a writable temp");
    link_to(&project, out.join("batch.json"));
    let panel = test_panel();
    let args = [
        "batch",
        text(&folder),
        "--profile",
        text(&panel),
        "-o",
        text(&out),
    ];
    refused(&args, "--project-out", (&project, &before));
    let files = fs::read_dir(&out).expect("the folder is there").count();
    assert_eq!(files, 1, "nothing but the link");
}

#[cfg(unix)]
#[test]
fn a_batch_refuses_a_link_to_another_of_its_models() {
    let folder = batch_input("outputs-batch-model");
    let out = output_dir("outputs-batch-model-out");
    fs::create_dir_all(&out).expect("a writable temp");
    let other = folder.join("beta.stl");
    let before = fs::read(&other).expect("the model was written");
    link_to(&other, out.join("alpha.goo"));
    let panel = test_panel();
    let args = [
        "batch",
        text(&folder),
        "--profile",
        text(&panel),
        "-o",
        text(&out),
    ];
    refused(&args, "read from", (&other, &before));
}

#[cfg(unix)]
#[test]
fn a_link_to_a_project_not_there_yet_makes_no_file() {
    let project = output_file("outputs-dangling.encrust");
    let link = link_to(&project, project.with_extension("link.stl"));
    let output = encrust(&["test-print", "detail", "-o", text(&link)]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(!project.exists(), "an STL under a project's name");
}

#[cfg(unix)]
#[test]
fn a_project_is_written_past_a_link_only_where_no_other_file_is_named() {
    let model = write_box_stl("outputs-project-link", 10.0, 12, 0);
    let before = fs::read(&model).expect("the model was written");
    let write_to = |link: &Path| {
        let out = [
            "--standard-machine",
            "--stage-only",
            "--project-out",
            text(link),
        ];
        estimate(&[&[text(&model)][..], &out].concat())
    };
    let output = write_to(&link_to(&model, model.with_extension("link.encrust")));
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(fs::read(&model).expect("the model stands") == before);

    let kept = output_file("outputs-project-kept");
    let link = link_to(&kept, kept.with_extension("encrust"));
    for _ in 0..2 {
        let output = write_to(&link);
        assert!(output.status.success(), "{}", stderr(&output));
    }
    assert!(kept.exists(), "a file with no extension may hold a project");
    let before = fs::read(&kept).expect("the project was written");
    let args = ["test-print", "detail", "-o", text(&link)];
    refused(&args, "--project-out", (&kept, &before));
}

/// Whether the folder holds a file being written.
#[cfg(unix)]
fn holds_a_part(folder: &Path) -> bool {
    (fs::read_dir(folder).expect("the folder is there"))
        .filter_map(Result::ok)
        .any(|entry| entry.path().extension().is_some_and(|it| it == "part"))
}

/// Runs `args` with SIGTERM sent twice at once, as `timeout` does, when a file is being written in
/// `folder`, which is left empty.
#[cfg(unix)]
fn terminated_while_writing(args: &[&str], folder: &Path) {
    use std::process::{Command, Stdio};

    fs::create_dir_all(folder).expect("a writable temp");
    let mut run = Command::new(env!("CARGO_BIN_EXE_encrust"))
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the encrust binary runs");
    while !holds_a_part(folder) {
        let ended = run.try_wait().expect("the run is ours");
        assert_eq!(ended, None, "the run ended before it wrote a file");
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let pid = run.id().to_string();
    let sent = Command::new("kill").args(["-TERM", &pid, &pid]).status();
    assert!(sent.expect("unix has kill").success());

    let ended = run.wait().expect("the run is ours");
    assert_eq!(ended.code(), Some(130), "as Ctrl-C ends it: {ended}");
    let left = fs::read_dir(folder).expect("the folder is there").count();
    assert_eq!(left, 0, "neither the file nor a part of it");
}

#[cfg(unix)]
#[test]
fn a_run_told_to_terminate_takes_back_what_it_was_writing() {
    let model = write_box_stl("outputs-terminated", 60.0, 12, 0);
    let folder = output_dir("outputs-terminated");
    let (out, resin) = (folder.join("a.goo"), test_resin());
    let args = ["slice", text(&model), "-o", text(&out), "--center"];
    let machine = ["--printer", "elegoo-saturn-4-ultra", "-m", text(&resin)];
    let cut = ["--layer-height", "0.02"];
    terminated_while_writing(&[&args[..], &machine, &cut].concat(), &folder);
}

/// A binary STL of a flat sheet, two triangles to each of `side` by `side` cells.
#[cfg(unix)]
fn write_sheet_stl(name: &str, side: u16) -> std::path::PathBuf {
    let count = u32::from(side) * u32::from(side) * 2;
    let mut bytes = vec![0; 80];
    bytes.extend(count.to_le_bytes());
    for (x, y) in (0..side).flat_map(|x| (0..side).map(move |y| (x, y))) {
        for corners in [[(0, 0), (1, 0), (1, 1)], [(0, 0), (1, 1), (0, 1)]] {
            bytes.extend([0; 12]);
            for (right, up) in corners {
                let at = [f32::from(x + right) * 0.1, f32::from(y + up) * 0.1, 1.0];
                bytes.extend(at.into_iter().flat_map(f32::to_le_bytes));
            }
            bytes.extend([0; 2]);
        }
    }
    let path = output_file(&format!("{name}.stl"));
    fs::write(&path, bytes).expect("a writable temp");
    path
}

#[cfg(unix)]
#[test]
fn an_export_told_to_terminate_writes_no_model() {
    let model = write_sheet_stl("outputs-export-terminated-in", 600);
    for name in ["a.3mf", "a.stl"] {
        let folder = output_dir(&format!("outputs-export-terminated-{}", &name[2..]));
        let out = folder.join(name);
        terminated_while_writing(&["export", text(&model), "-o", text(&out)], &folder);
    }
}
