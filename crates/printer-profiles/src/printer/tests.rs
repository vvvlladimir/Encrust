use super::*;
use crate::PrinterTuning;

const SAMPLE: &str = r#"
name = "Test"
manufacturer = "Test"

[display]
width_px = 100
height_px = 50
width_mm = 10.0
height_mm = 5.0

[build_volume]
x = 10.0
y = 5.0
z = 100.0
"#;

fn path() -> &'static Path {
    Path::new("inline.toml")
}

#[test]
fn a_profile_that_names_no_machine_writes_its_own_name() {
    let profile = PrinterProfile::from_toml_str(SAMPLE, path()).expect("a valid profile");
    assert_eq!(profile.machine_name(), "Test");

    let named = SAMPLE.replace(
        r#"manufacturer = "Test""#,
        "manufacturer = \"Test\"\nmachine_name = \"TEST Machine 1\"",
    );
    let profile = PrinterProfile::from_toml_str(&named, path()).expect("a valid profile");
    assert_eq!(profile.machine_name(), "TEST Machine 1");
    assert_eq!(
        profile.name, "Test",
        "the picker still shows the short name"
    );
}

#[test]
fn a_profile_that_states_no_grey_range_keeps_every_grey() {
    let profile = PrinterProfile::from_toml_str(SAMPLE, path()).expect("a valid profile");
    assert_eq!(
        (profile.display.grey_min, profile.display.grey_max),
        (0, 255)
    );
}

#[test]
fn a_grey_range_whose_bottom_is_over_its_top_is_rejected() {
    let inverted = SAMPLE.replace("[display]", "[display]\ngrey_min = 200\ngrey_max = 100");
    assert!(matches!(
        PrinterProfile::from_toml_str(&inverted, path()),
        Err(ProfileError::InvertedGreyRange { min: 200, max: 100 })
    ));
}

#[test]
fn a_profile_that_says_nothing_reads_its_per_layer_tables() {
    let profile = PrinterProfile::from_toml_str(SAMPLE, path()).expect("a valid profile");
    assert!(profile.firmware.per_layer_settings);
    assert!(!profile.firmware.variable_layer_height);

    let older = format!("{SAMPLE}\n[firmware]\nper_layer_settings = false\n");
    let profile = PrinterProfile::from_toml_str(&older, path()).expect("a valid profile");
    assert!(!profile.firmware.per_layer_settings);
}

#[test]
fn the_blank_machine_is_a_profile_that_loads() {
    let blank = PrinterProfile::default();
    let text = toml::to_string(&blank).expect("serialises");
    let parsed = PrinterProfile::from_toml_str(&text, path()).expect("a valid profile");
    assert_eq!(parsed, blank);
}

#[test]
fn a_profile_naming_no_format_gets_goo_and_one_naming_ctb_keeps_it() {
    let profile = PrinterProfile::from_toml_str(SAMPLE, path()).expect("valid profile");
    assert_eq!(profile.output, OutputFormat::Goo);

    let chitu = SAMPLE.replace(
        "manufacturer = \"Test\"",
        "manufacturer = \"Test\"\noutput = \"ctb5\"",
    );
    let profile = PrinterProfile::from_toml_str(&chitu, path()).expect("valid profile");
    assert_eq!(profile.output, OutputFormat::Ctb5);
}

#[test]
fn a_profile_naming_no_connection_takes_files_on_a_stick() {
    let profile = PrinterProfile::from_toml_str(SAMPLE, path()).expect("valid profile");
    assert_eq!(profile.connection, Connection::None);

    let networked = SAMPLE.replace(
        "manufacturer = \"Test\"",
        "manufacturer = \"Test\"\nconnection = \"sdcp\"",
    );
    let profile = PrinterProfile::from_toml_str(&networked, path()).expect("valid profile");
    assert_eq!(profile.connection, Connection::Sdcp);
}

#[test]
fn a_profile_lists_its_printers_on_the_network_and_writes_them_back() {
    let listed = SAMPLE.replace(
        "manufacturer = \"Test\"",
        "manufacturer = \"Test\"\nconnection = \"sdcp\"\n\n\
             [[machines]]\nname = \"Bench A\"\naddress = \"192.168.1.133\"\n\
             board = \"d85f46e4d7d90100\"\n\n\
             [[machines]]\naddress = \"192.168.1.140\"",
    );
    let profile = PrinterProfile::from_toml_str(&listed, path()).expect("valid profile");
    assert_eq!(profile.machines.len(), 2);
    assert_eq!(profile.machines[0].label(), "Bench A");
    assert_eq!(
        profile.machines[0].board.as_deref(),
        Some("d85f46e4d7d90100")
    );
    assert_eq!(
        profile.machines[1].label(),
        "192.168.1.140",
        "no name shows the address"
    );

    let written = profile
        .to_toml_string(path())
        .expect("a valid profile writes");
    let read = PrinterProfile::from_toml_str(&written, path()).expect("and reads back");
    assert_eq!(read.machines, profile.machines);
    let plain = PrinterProfile::from_toml_str(SAMPLE, path()).expect("valid profile");
    let written = plain
        .to_toml_string(path())
        .expect("a valid profile writes");
    assert!(
        !written.contains("machines"),
        "an empty list is left out: {written}"
    );
}

#[test]
fn a_printer_listed_without_an_address_is_refused() {
    let listed = SAMPLE.replace(
        "manufacturer = \"Test\"",
        "manufacturer = \"Test\"\n\n[[machines]]\nname = \"Bench A\"\naddress = \" \"",
    );
    assert!(matches!(
        PrinterProfile::from_toml_str(&listed, path()),
        Err(ProfileError::NoAddress { index: 0 })
    ));
}

#[test]
fn a_locked_setting_overrides_the_resin_and_one_left_open_keeps_it() {
    let locked = format!("{SAMPLE}\n[locked]\nlift_speed_mm_min = 0.05\nlight_pwm = 255\n");
    let profile = PrinterProfile::from_toml_str(&locked, path()).expect("valid profile");
    let resin = MaterialProfile {
        lift_speed_mm_min: 65.0,
        light_pwm: 200,
        exposure_s: 2.5,
        ..MaterialProfile::default()
    };

    let printed = resin.on(&profile);
    assert_eq!((printed.lift_speed_mm_min, printed.light_pwm), (0.05, 255));
    assert_eq!(
        printed.exposure_s, 2.5,
        "what is not locked stays the resin's"
    );

    let written = profile
        .to_toml_string(path())
        .expect("a valid profile writes");
    let read = PrinterProfile::from_toml_str(&written, path()).expect("and reads back");
    assert_eq!(read.locked, profile.locked);
    let plain = PrinterProfile::from_toml_str(SAMPLE, path()).expect("valid profile");
    let written = plain
        .to_toml_string(path())
        .expect("a valid profile writes");
    assert!(
        !written.contains("locked"),
        "nothing locked is left out: {written}"
    );
}

#[test]
fn a_resins_table_for_the_machine_overrides_its_lock_and_another_machines_does_not() {
    let locked = format!("{SAMPLE}\n[locked]\ntransition_layers = 8\n");
    let profile = PrinterProfile::from_toml_str(&locked, path()).expect("valid profile");
    let mut resin = MaterialProfile::default();
    let zero = PrinterTuning {
        transition_layers: Some(0),
        ..PrinterTuning::default()
    };
    resin.printers.insert("ceres".to_owned(), zero.clone());
    resin.printers.insert("other".to_owned(), zero);
    resin.last_printer = Some("other".to_owned());

    let here = resin.starting_point("ceres").on(&profile);
    assert_eq!(here.transition_layers, 0, "the table for this machine wins");
    let fresh = resin.starting_point("new-machine").on(&profile);
    assert_eq!(
        fresh.transition_layers, 8,
        "another machine's table is no statement here"
    );
    assert_eq!(MaterialProfile::default().on(&profile).transition_layers, 8);
}

#[test]
fn a_locked_speed_of_zero_is_refused() {
    let locked = format!("{SAMPLE}\n[locked]\nlift_speed_mm_min = 0.0\n");
    let error = PrinterProfile::from_toml_str(&locked, path()).expect_err("no speed is a lock");
    let ProfileError::Locked { source } = error else {
        panic!("a lock's own error, got {error:?}");
    };
    assert!(matches!(
        *source,
        ProfileError::NonPositive {
            field: "lift_speed_mm_min",
            ..
        }
    ));
}

#[test]
fn a_locked_number_past_its_range_is_refused_by_its_key() {
    for (key, value) in [
        ("exposure_s", "1e30"),
        ("lift_distance_mm", "inf"),
        ("lift_distance_mm", "nan"),
        ("light_off_delay_s", "1e30"),
    ] {
        let locked = format!(
            "{SAMPLE}
[locked]
{key} = {value}
"
        );
        let error = PrinterProfile::from_toml_str(&locked, path()).expect_err("past any machine");
        let ProfileError::Locked { source } = error else {
            panic!("a lock's own error, got {error:?}");
        };
        assert!(
            matches!(*source, ProfileError::OutOfRange { field, .. } if field == key),
            "{key} = {value}: {source:?}"
        );
    }
}

#[test]
fn a_buffer_past_its_range_is_refused_by_its_key() {
    let buffer = format!(
        "{SAMPLE}
[buffer]
enabled = true
height_mm = 1e30
speed_mm_min = 60
"
    );
    assert!(matches!(
        PrinterProfile::from_toml_str(&buffer, path()),
        Err(ProfileError::OutOfRange {
            field: "buffer.height_mm",
            ..
        })
    ));
}

#[test]
fn pitch_is_area_over_pixel_count() {
    let profile = PrinterProfile::from_toml_str(SAMPLE, path()).expect("valid profile");
    assert_eq!(profile.display.pixel_pitch_mm(), (0.1, 0.1));
    assert_eq!(profile.mirror, Mirror::Normal);
}

#[test]
fn zero_dimension_is_rejected() {
    let broken = SAMPLE.replace("width_mm = 10.0", "width_mm = 0.0");
    let err = PrinterProfile::from_toml_str(&broken, path()).unwrap_err();
    assert!(matches!(
        err,
        ProfileError::OutOfRange {
            field: "display.width_mm",
            ..
        }
    ));
}

#[test]
fn malformed_toml_reports_its_path() {
    let err = PrinterProfile::from_toml_str("name = ", path()).unwrap_err();
    assert!(matches!(err, ProfileError::Parse { .. }));
}

fn listing(addresses: &[&str]) -> PrinterProfile {
    PrinterProfile {
        machines: addresses
            .iter()
            .map(|address| NetworkMachine {
                name: String::new(),
                address: (*address).to_owned(),
                board: None,
            })
            .collect(),
        ..PrinterProfile::default()
    }
}

fn address(machine: Option<&NetworkMachine>) -> Option<&str> {
    machine.map(|machine| machine.address.as_str())
}

#[test]
fn a_bound_plate_goes_to_its_listed_printer_even_when_taken() {
    let profile = listing(&["10.0.0.1", "10.0.0.2"]);
    let to = profile.machine_for(Some(" 10.0.0.2 "), Some("10.0.0.1"), &["10.0.0.2"]);
    assert_eq!(address(to), Some("10.0.0.2"));
}

#[test]
fn an_unlisted_binding_falls_back_to_the_preferred_printer() {
    let profile = listing(&["10.0.0.1", "10.0.0.2"]);
    let to = profile.machine_for(Some("10.0.0.9"), Some("10.0.0.2"), &[]);
    assert_eq!(address(to), Some("10.0.0.2"));
}

#[test]
fn unbound_plates_of_one_run_spread_over_the_listed_printers() {
    let profile = listing(&["10.0.0.1", "10.0.0.2", "10.0.0.3"]);
    let first = profile.machine_for(None, Some("10.0.0.2"), &[]);
    assert_eq!(address(first), Some("10.0.0.2"), "the preferred one first");
    let second = profile.machine_for(None, Some("10.0.0.2"), &["10.0.0.2"]);
    assert_eq!(address(second), Some("10.0.0.1"), "then the list in order");
}

#[test]
fn plates_past_the_listed_printers_share_the_preferred_one() {
    let profile = listing(&["10.0.0.1", "10.0.0.2"]);
    let to = profile.machine_for(None, Some("10.0.0.2"), &["10.0.0.1", "10.0.0.2"]);
    assert_eq!(address(to), Some("10.0.0.2"));
    assert_eq!(listing(&[]).machine_for(None, None, &[]), None);
}

#[test]
fn an_unbound_plate_whose_pick_does_not_answer_goes_to_the_next_free_printer() {
    let profile = listing(&["10.0.0.1", "10.0.0.2", "10.0.0.3"]);
    let answers = |machine: &NetworkMachine| match machine.address.as_str() {
        "10.0.0.3" => Ok(()),
        other => Err(other.to_owned()),
    };
    let to = profile.reach_for(None, None, &["10.0.0.2"], answers);
    let (machine, ()) = to.expect("listed").expect("10.0.0.3 answers");
    assert_eq!(machine.address, "10.0.0.3");
}

#[test]
fn a_bound_plate_whose_printer_does_not_answer_goes_nowhere_else() {
    let profile = listing(&["10.0.0.1", "10.0.0.2"]);
    let answers = |machine: &NetworkMachine| match machine.address.as_str() {
        "10.0.0.2" => Ok(()),
        other => Err(other.to_owned()),
    };
    let to = profile.reach_for(Some("10.0.0.1"), None, &[], answers);
    assert_eq!(
        to.expect("listed").map(|(m, ())| m.address.clone()),
        Err("10.0.0.1".to_owned())
    );
    assert!(listing(&[]).reach_for(None, None, &[], answers).is_none());
}

#[test]
fn a_build_volume_no_printer_has_is_refused_by_its_axis() {
    for (axis, field) in [
        ("x", "build_volume.x"),
        ("y", "build_volume.y"),
        ("z", "build_volume.z"),
    ] {
        for value in ["1e30", "inf", "0.0"] {
            let mut table: Table = toml::from_str(SAMPLE).expect("the sample is TOML");
            let volume = table["build_volume"].as_table_mut().expect("a table");
            let number = value.parse().expect("a number");
            volume.insert(axis.to_owned(), Value::Float(number));
            let error = PrinterProfile::from_toml_str(&table.to_string(), path());
            assert!(
                matches!(error, Err(ProfileError::OutOfRange { field: named, .. }) if named == field),
                "{field} = {value}: {error:?}"
            );
        }
    }
}

#[test]
fn a_key_no_printer_has_is_refused_and_one_an_older_release_wrote_is_not() {
    for (table, slip) in [("[display]", "widthpx = 1"), ("[build_volume]", "w = 1.0")] {
        let odd = SAMPLE.replace(table, &format!("{table}\n{slip}"));
        assert!(matches!(
            PrinterProfile::from_toml_str(&odd, path()),
            Err(ProfileError::Parse { .. })
        ));
    }
    let old = SAMPLE.replace("[display]", "[display]\ngrey_floor = 10");
    PrinterProfile::from_toml_str(&old, path()).expect("a floor read before ADR 0378 loads");
}
