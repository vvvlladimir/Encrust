//! Written containers: what a `.goo` and a `.ctb` carry, reading one back with `info`,
//! and writing it again with `convert`.

use std::fs;
use std::path::Path;

use crate::support::*;

fn be_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_be_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn be_f32(bytes: &[u8], offset: usize) -> f32 {
    f32::from_be_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

/// Walks the layer contents of a `.goo` file; field offsets: `docs/formats/goo.md`.
fn goo_layers(file: &[u8]) -> Vec<(f32, Vec<u8>)> {
    const HEADER_SIZE: usize = 0x0002_FB95;
    const DEFINITION_SIZE: usize = 2 + 15 * 4 + 2 + 2;

    let layer_count = be_u32(file, 195_310) as usize;
    let mut layers = Vec::with_capacity(layer_count);
    let mut cursor = HEADER_SIZE;

    for _ in 0..layer_count {
        let exposure = be_f32(file, cursor + 10);
        cursor += DEFINITION_SIZE;

        let size = be_u32(file, cursor) as usize;
        cursor += 4;
        assert_eq!(file[cursor], 0x55, "a layer must open with the magic byte");

        let data = &file[cursor + 1..cursor + size - 1];
        assert_eq!(
            file[cursor + size - 1],
            format_goo::checksum(data),
            "the checksum must be the negated byte sum"
        );
        cursor += size + 2;

        let pixels = format_goo::decode(data)
            .expect("the file we just wrote decodes")
            .iter()
            .flat_map(|run| std::iter::repeat_n(run.value, run.length as usize))
            .collect();
        layers.push((exposure, pixels));
    }

    assert_eq!(
        cursor + 11,
        file.len(),
        "nothing may follow the ending string"
    );
    layers
}

fn le_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn le_f32(bytes: &[u8], offset: usize) -> f32 {
    f32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

/// Walks the layer table of a `.ctb` file; field offsets: `docs/formats/chitu.md`.
fn ctb_layers(file: &[u8]) -> Vec<(f32, f32, Vec<u8>)> {
    const LAYER_DEF_BYTES: usize = 36;
    const LAYER_DEF_EX_BYTES: u32 = 84;

    const LAYER_TAIL_BYTES: usize = 8;
    let table = le_u32(file, 0x40) as usize;
    let layer_count = le_u32(file, 0x44) as usize;
    let key = le_u32(file, 0x64);
    let mut layers = Vec::with_capacity(layer_count);

    for index in 0..layer_count {
        let row = table + index * LAYER_DEF_BYTES;
        let address = le_u32(file, row + 12) as usize;
        let size = le_u32(file, row + 16) as usize;
        assert_eq!(
            le_u32(file, row + 24),
            LAYER_DEF_EX_BYTES,
            "layer {index} must declare the extended block in front of its data"
        );

        // The extended block repeats the row and states the bytes it covers with the data.
        let extended = address - LAYER_DEF_EX_BYTES as usize;
        assert_eq!(
            &file[extended..extended + LAYER_DEF_BYTES],
            &file[row..row + LAYER_DEF_BYTES],
            "layer {index} must repeat its table row in front of its data"
        );
        assert_eq!(
            le_u32(file, extended + LAYER_DEF_BYTES) as usize,
            LAYER_DEF_EX_BYTES as usize + size + LAYER_TAIL_BYTES,
            "layer {index} must state the size of its own block"
        );

        let mut data = file[address..address + size].to_vec();
        core_format::chitu_layer_crypt(key, index as u32, &mut data);
        let pixels = core_format::decode_rle7(&data)
            .expect("the file we just wrote decodes")
            .iter()
            .flat_map(|run| std::iter::repeat_n(run.value, run.length as usize))
            .collect();
        layers.push((le_f32(file, row), le_f32(file, row + 4), pixels));
    }
    layers
}

#[test]
fn a_cube_becomes_a_printable_goo_file() {
    let path = write_box_stl("goo-cube", 10.0, 12, 0);
    let out = output_file("cube.goo");
    let output = slice(&[
        path.to_str().unwrap(),
        "--profile",
        test_panel().to_str().unwrap(),
        "--material",
        test_resin().to_str().unwrap(),
        "--layer-height",
        "1",
        "-o",
        out.to_str().unwrap(),
    ]);
    let text = stdout(&output);
    assert!(output.status.success(), "{text}");
    assert_eq!(
        field(&text, "masks"),
        format!("10 written to {}", out.display())
    );

    let file = fs::read(&out).expect("the goo file was written");
    assert_eq!(&file[..4], b"V3.0");
    assert_eq!(
        &file[4..12],
        [0x07, 0x00, 0x00, 0x00, 0x44, 0x4C, 0x50, 0x00]
    );
    assert_eq!(
        &file[file.len() - 11..],
        [
            0x00, 0x00, 0x00, 0x07, 0x00, 0x00, 0x00, 0x44, 0x4C, 0x50, 0x00
        ]
    );
    assert_eq!(be_u32(&file, 195_310), 10);
    // The header records where layer content starts, seven bytes before its own end.
    assert_eq!(be_u32(&file, 0x0002_FB95 - 7), 0x0002_FB95);

    let layers = goo_layers(&file);
    assert_eq!(layers.len(), 10);
    for (index, (_, pixels)) in layers.iter().enumerate() {
        assert_eq!(
            pixels.len(),
            200 * 200,
            "layer {index} must define every pixel of the panel"
        );
        assert_eq!(
            pixels.iter().filter(|&&p| p == 255).count(),
            100 * 100,
            "a 10 mm cube at a 0.1 mm pitch exposes 100 x 100 whole pixels"
        );
    }
}

#[test]
fn the_goo_layers_carry_the_bottom_and_transition_exposures() {
    let path = write_box_stl("goo-exposure", 10.0, 12, 0);
    let out = output_file("exposure.goo");
    let output = slice(&[
        path.to_str().unwrap(),
        "--profile",
        test_panel().to_str().unwrap(),
        "--material",
        test_resin().to_str().unwrap(),
        "--layer-height",
        "0.1",
        "-o",
        out.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stdout(&output));

    let exposures: Vec<f32> = goo_layers(&fs::read(&out).expect("the goo file was written"))
        .iter()
        .map(|(exposure, _)| *exposure)
        .collect();

    // Six bottom layers at 30 s, then eight falling evenly to the 4.12 s that 0.1 mm takes of a
    // resin measured at 2.5 s and 0.05 mm.
    assert!((exposures[0] - 30.0).abs() < 1e-5);
    assert!((exposures[5] - 30.0).abs() < 1e-5);
    assert!((exposures[14] - 4.1218).abs() < 1e-3);
    let step_s = (30.0 - exposures[14]) / 9.0;
    for (index, pair) in exposures[5..=14].windows(2).enumerate() {
        assert!(
            (pair[0] - pair[1] - step_s).abs() < 1e-3,
            "step {index} of the ramp is {step_s} s, got {pair:?}"
        );
    }
}

#[test]
fn a_goo_name_without_a_machine_is_refused_rather_than_left_unwritten() {
    let path = write_box_stl("goo-no-profile", 10.0, 12, 0);
    let out = output_file("no-profile.goo");
    let output = slice(&[path.to_str().unwrap(), "-o", out.to_str().unwrap()]);

    assert_eq!(
        output.status.code(),
        Some(1),
        "a run that wrote no file must not report success: {}",
        stderr(&output)
    );
    assert!(stderr(&output).contains("--printer"), "{}", stderr(&output));
    assert!(!out.exists(), "without a panel there is nothing to write");
}

#[test]
fn a_cube_becomes_a_printable_ctb_file() {
    let path = write_box_stl("ctb-cube", 10.0, 12, 0);
    let out = output_file("cube.ctb");
    let output = slice(&[
        path.to_str().unwrap(),
        "--profile",
        test_panel().to_str().unwrap(),
        "--material",
        test_resin().to_str().unwrap(),
        "--layer-height",
        "1",
        "-o",
        out.to_str().unwrap(),
    ]);
    let text = stdout(&output);
    assert!(output.status.success(), "{text}");
    assert_eq!(
        field(&text, "masks"),
        format!("10 written to {}", out.display())
    );

    let file = fs::read(&out).expect("the ctb file was written");
    assert_eq!(le_u32(&file, 0), 0x12FD_0106, "the .ctb magic");
    assert_eq!(le_u32(&file, 4), 5, "the default revision");
    assert_eq!(le_u32(&file, 0x44), 10);
    assert_ne!(le_u32(&file, 0x64), 0, "the layers are covered");

    let layers = ctb_layers(&file);
    assert_eq!(layers.len(), 10);
    for (index, (z, _, pixels)) in layers.iter().enumerate() {
        assert!(
            (z - (index + 1) as f32).abs() < 1e-5,
            "layer {index} sits at the top of its own millimetre"
        );
        assert_eq!(
            pixels.len(),
            200 * 200,
            "layer {index} must define every pixel of the panel"
        );
        assert_eq!(
            pixels.iter().filter(|&&p| p == 255).count(),
            100 * 100,
            "a 10 mm cube at a 0.1 mm pitch exposes 100 x 100 whole pixels"
        );
    }
}

#[test]
fn the_ctb_version_flag_picks_the_revision() {
    let path = write_box_stl("ctb-five", 10.0, 12, 0);
    let out = output_file("five.ctb");
    let output = slice(&[
        path.to_str().unwrap(),
        "--profile",
        test_panel().to_str().unwrap(),
        "--material",
        test_resin().to_str().unwrap(),
        "--layer-height",
        "2",
        "--ctb-version",
        "5",
        "-o",
        out.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stdout(&output));

    let file = fs::read(&out).expect("the ctb file was written");
    assert_eq!(le_u32(&file, 0), 0x12FD_0106, "version 5 shares the magic");
    assert_eq!(le_u32(&file, 4), 5);
    assert_eq!(ctb_layers(&file).len(), 5);
}

#[test]
fn a_goo_name_on_a_chitu_machine_is_written_but_reported() {
    let path = write_box_stl("format-mismatch", 10.0, 12, 0);
    let out = output_file("mismatch.goo");
    let output = slice(&[
        path.to_str().unwrap(),
        "--printer",
        "elegoo-mars-3-pro",
        "--material",
        test_resin().to_str().unwrap(),
        "--layer-height",
        "2",
        "-o",
        out.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stdout(&output));
    assert!(out.exists(), "the extension still decides the writer");

    let warning = stderr(&output);
    assert!(
        warning.contains(".ctb encrypted") && warning.contains(".goo"),
        "the warning is a log line, so it goes to stderr: {warning}"
    );
}

#[test]
fn adaptive_is_refused_before_the_stack_is_cut_on_a_machine_that_steps_by_the_header() {
    let path = write_box_stl("adaptive-refused", 10.0, 12, 0);
    let out = output_file("adaptive-refused.goo");
    let output = slice(&[
        path.to_str().unwrap(),
        "--profile",
        test_panel().to_str().unwrap(),
        "--layer-height",
        "1",
        "--adaptive",
        "-o",
        out.to_str().unwrap(),
    ]);

    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    assert!(
        stderr(&output).contains("variable_layer_height"),
        "the refusal names the profile field that allows it: {}",
        stderr(&output)
    );
    assert!(
        !out.exists(),
        "nothing was written on the way to the refusal"
    );
}

#[test]
fn convert_writes_the_same_masks_into_another_container() {
    let path = write_box_stl("convert-me", 10.0, 12, 0);
    let goo = output_file("convert-me.goo");
    let panel = test_panel();
    let written = slice(&[
        path.to_str().unwrap(),
        "--profile",
        panel.to_str().unwrap(),
        "--layer-height",
        "1",
        "-o",
        goo.to_str().unwrap(),
    ]);
    assert!(written.status.success(), "{}", stderr(&written));

    let ctb = output_file("convert-me.ctb");
    let output = encrust(&[
        "convert",
        goo.to_str().unwrap(),
        "-o",
        ctb.to_str().unwrap(),
        "--profile",
        panel.to_str().unwrap(),
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(json(&output)["layers"].as_u64(), Some(10));

    // The same layer out of either file is the same image.
    let layer = |file: &Path, name: &str| {
        let dir = output_dir(name);
        fs::create_dir_all(&dir).expect("a fresh directory");
        let png = dir.join("layer_0000.png");
        let out = encrust(&[
            "info",
            file.to_str().unwrap(),
            "--layer",
            "5",
            "--png",
            png.to_str().unwrap(),
        ]);
        assert!(out.status.success(), "{}", stderr(&out));
        layer_pixels(&dir, 0)
    };
    assert_eq!(layer(&goo, "convert-goo"), layer(&ctb, "convert-ctb"));
}

#[test]
fn convert_refuses_a_machine_it_cannot_draw_the_masks_for() {
    let path = write_box_stl("convert-refused", 10.0, 12, 0);
    let goo = output_file("convert-refused.goo");
    let panel = test_panel();
    let written = slice(&[
        path.to_str().unwrap(),
        "--profile",
        panel.to_str().unwrap(),
        "--layer-height",
        "2",
        "-o",
        goo.to_str().unwrap(),
    ]);
    assert!(written.status.success(), "{}", stderr(&written));
    let ctb = output_file("convert-refused.ctb");

    let no_printer = encrust(&[
        "convert",
        goo.to_str().unwrap(),
        "-o",
        ctb.to_str().unwrap(),
    ]);
    assert_eq!(no_printer.status.code(), Some(1));
    assert!(
        stderr(&no_printer).contains("--printer"),
        "{}",
        stderr(&no_printer)
    );

    let other_panel = encrust(&[
        "convert",
        goo.to_str().unwrap(),
        "-o",
        ctb.to_str().unwrap(),
        "--profile",
        shipped_profile().to_str().unwrap(),
    ]);
    assert_eq!(other_panel.status.code(), Some(1));
    assert!(
        stderr(&other_panel).contains("resampled"),
        "{}",
        stderr(&other_panel)
    );
    assert!(!ctb.exists(), "nothing is left behind");
}

#[test]
fn info_takes_one_layer_out_as_a_png() {
    let path = write_box_stl("layer-out", 10.0, 12, 0);
    let goo = output_file("layer-out.goo");
    let written = slice(&[
        path.to_str().unwrap(),
        "--profile",
        test_panel().to_str().unwrap(),
        "--layer-height",
        "1",
        "--no-anti-alias",
        "-o",
        goo.to_str().unwrap(),
    ]);
    assert!(written.status.success(), "{}", stderr(&written));

    let dir = output_dir("layer-out-png");
    fs::create_dir_all(&dir).expect("a fresh directory");
    let png = dir.join("layer_0000.png");
    let output = encrust(&[
        "info",
        goo.to_str().unwrap(),
        "--layer",
        "3",
        "--png",
        png.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));

    // A 10 mm cube on a 0.1 mm pitch lights a square 100 pixels a side.
    let (width, height, pixels) = layer_pixels(&dir, 0);
    assert_eq!((width, height), (200, 200), "the whole panel");
    assert_eq!(pixels.iter().filter(|&&grey| grey > 0).count(), 100 * 100);

    let past = encrust(&[
        "info",
        goo.to_str().unwrap(),
        "--layer",
        "99",
        "--png",
        png.to_str().unwrap(),
    ]);
    assert_eq!(past.status.code(), Some(1), "the stack has ten layers");
    assert!(
        stderr(&past).contains("layer 99 was asked for in a file of 10 layers"),
        "the number answered is the number asked for: {}",
        stderr(&past)
    );
}

#[test]
fn info_writes_the_files_own_preview_and_refuses_a_file_without_one() {
    let path = write_box_stl("preview-out", 10.0, 12, 0);
    let goo = output_file("preview-out.goo");
    let panel = test_panel();
    let written = slice(&[
        path.to_str().unwrap(),
        "--profile",
        panel.to_str().unwrap(),
        "--layer-height",
        "2",
        "-o",
        goo.to_str().unwrap(),
    ]);
    assert!(written.status.success(), "{}", stderr(&written));

    let png = output_file("preview-out.png");
    let output = encrust(&[
        "info",
        goo.to_str().unwrap(),
        "--thumbnail",
        png.to_str().unwrap(),
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(json(&output)["thumbnail"].as_str(), png.to_str());
    let mut reader = png::Decoder::new(std::io::BufReader::new(
        fs::File::open(&png).expect("a PNG was written"),
    ))
    .read_info()
    .expect("the preview is a PNG");
    let mut pixels = vec![0; reader.output_buffer_size().expect("a bounded image")];
    let frame = reader.next_frame(&mut pixels).expect("one frame");
    assert_eq!(
        (frame.width, frame.height),
        (290, 290),
        "the .goo's large preview"
    );
    let colours: std::collections::HashSet<_> = pixels.chunks(3).collect();
    assert!(colours.len() > 2, "the rendered plate, not a blank record");

    let cws = output_file("preview-out.cws");
    let written = slice(&[
        path.to_str().unwrap(),
        "--profile",
        panel.to_str().unwrap(),
        "--layer-height",
        "2",
        "-o",
        cws.to_str().unwrap(),
    ]);
    assert!(written.status.success(), "{}", stderr(&written));
    let none = encrust(&[
        "info",
        cws.to_str().unwrap(),
        "--thumbnail",
        png.to_str().unwrap(),
    ]);
    assert_eq!(none.status.code(), Some(1));
    assert!(
        stderr(&none).contains("carries no preview"),
        "{}",
        stderr(&none)
    );
}

#[test]
fn a_thumbnail_is_the_files_picture_within_the_side_asked_for() {
    let path = write_box_stl("thumbnail", 10.0, 12, 0);
    let panel = test_panel();
    let sliced = |name: &str| {
        let out = output_file(name);
        let written = slice(&[
            path.to_str().unwrap(),
            "--profile",
            panel.to_str().unwrap(),
            "--layer-height",
            "2",
            "-o",
            out.to_str().unwrap(),
        ]);
        assert!(written.status.success(), "{}", stderr(&written));
        out
    };
    let png = output_file("thumbnail.png");
    let thumbnail = |file: &Path| {
        let (file, png) = (file.to_str().unwrap(), png.to_str().unwrap());
        encrust(&["thumbnail", file, png, "--size", "96", "--json"])
    };

    let output = thumbnail(&sliced("thumbnail.goo"));
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(json(&output)["thumbnail"].as_str(), png.to_str());
    assert_eq!(json(&output)["width_px"], 96, "a square picture of 290 px");
    let reader = png::Decoder::new(std::io::BufReader::new(
        fs::File::open(&png).expect("a PNG was written"),
    ))
    .read_info()
    .expect("the thumbnail is a PNG");
    assert_eq!((reader.info().width, reader.info().height), (96, 96));

    let none = thumbnail(&sliced("thumbnail.cws"));
    assert_eq!(none.status.code(), Some(1));
    assert!(stderr(&none).contains("no picture"), "{}", stderr(&none));
}

#[test]
fn info_reports_one_layer_on_its_own_and_every_run_of_exposures() {
    let path = write_box_stl("layer-facts", 10.0, 12, 0);
    let goo = output_file("layer-facts.goo");
    let written = slice(&[
        path.to_str().unwrap(),
        "--profile",
        test_panel().to_str().unwrap(),
        "--material",
        test_resin().to_str().unwrap(),
        "--layer-height",
        "1",
        "-o",
        goo.to_str().unwrap(),
    ]);
    assert!(written.status.success(), "{}", stderr(&written));

    let one = encrust(&["info", goo.to_str().unwrap(), "--layer", "3"]);
    assert!(one.status.success(), "{}", stderr(&one));
    let text = stdout(&one);
    assert!(text.contains("layer         3 of 10"), "{text}");
    assert!(text.contains("3.000 mm above the plate"), "{text}");
    assert!(text.contains("1.0000 mm thick"), "{text}");
    assert!(text.contains("lit pixels"), "{text}");

    let document = json(&encrust(&[
        "info",
        goo.to_str().unwrap(),
        "--layer",
        "3",
        "--json",
    ]));
    assert_eq!(document["layer"]["layer"], 3);
    assert_eq!(document["layer"]["of"], 10);
    assert!(
        document["layer"]["exposure_s"].as_f64().unwrap_or(0.0) > 0.0,
        "{document}"
    );
    assert!(
        document["layer"].get("png").is_none(),
        "no image was asked for: {document}"
    );

    // The test resin ramps over the eight layers above its six bottom ones, so the last
    // four layers of a ten-layer stack carry an exposure of their own.
    let whole = encrust(&["info", goo.to_str().unwrap()]);
    assert!(whole.status.success(), "{}", stderr(&whole));
    assert!(stdout(&whole).contains("layers 7-10"), "{}", stdout(&whole));

    let document = json(&encrust(&["info", goo.to_str().unwrap(), "--json"]));
    let bands = document["exposure_bands"]
        .as_array()
        .expect("a list of runs");
    assert_eq!(bands.len(), 1, "{document}");
    assert_eq!(bands[0]["from_layer"], 7);
    assert_eq!(bands[0]["to_layer"], 10);
}

#[test]
fn a_layer_past_what_the_machine_takes_is_written_but_reported() {
    let path = write_box_stl("past-limit", 10.0, 12, 0);
    let out = output_file("past-limit.goo");
    let output = slice(&[
        path.to_str().unwrap(),
        "--printer",
        "creality-halot-mage-pro-cl-103",
        "--material",
        test_resin().to_str().unwrap(),
        "--layer-height",
        "0.3",
        "-o",
        out.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stdout(&output));
    assert!(out.exists(), "a limit warns, it does not stop the run");

    let warning = stderr(&output);
    assert!(
        warning.contains("layer_height_mm is 0.3") && warning.contains("takes 0.01 to 0.2"),
        "the warning names the setting and the span the machine takes: {warning}"
    );
}

/// Slices a cube for `printer` at twice the height the resin was measured at.
fn sliced_thick(name: &str, printer: &str) -> std::path::PathBuf {
    let model = write_box_stl(name, 10.0, 12, 0);
    let out = output_file(name);
    let resin = test_resin();
    let output = slice(&[
        model.to_str().unwrap(),
        "--printer",
        printer,
        "-m",
        resin.to_str().unwrap(),
        "--layer-height",
        "0.1",
        "-o",
        out.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    out
}

#[test]
fn a_file_cut_off_the_resins_height_converts_for_its_own_machine() {
    let file = sliced_thick("own-thick.goo", "elegoo-saturn-4-ultra");
    let again = output_file("own-thick-again.goo");
    let resin = test_resin();
    let output = encrust(&[
        "convert",
        file.to_str().unwrap(),
        "--printer",
        "elegoo-saturn-4-ultra",
        "-m",
        resin.to_str().unwrap(),
        "-o",
        again.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
}

#[test]
fn info_states_the_panel_and_the_exposure_the_file_prints_with() {
    let info = |file: &std::path::Path| {
        json(&encrust(&["--json", "info", file.to_str().unwrap()]))["file"].clone()
    };
    let oblong = info(&sliced_thick("oblong.m5sp", "anycubic-photon-mono-m5s-pro"));
    let width_mm = oblong["display_mm"][0].as_f64().expect("a width");
    assert!((width_mm - 223.642).abs() < 0.1, "got {width_mm} mm");

    let archive = info(&sliced_thick("thick.pm7", "anycubic-photon-mono-m7"));
    let exposure_s = archive["exposure_s"].as_f64().expect("an exposure");
    // 2.5 s at 0.05 mm, along the working curve of a depth of 0.1 mm.
    assert!((exposure_s - 4.1218).abs() < 1e-3, "got {exposure_s} s");
}
