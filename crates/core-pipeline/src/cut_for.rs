use core_format::SlicedFile;
use printer_profiles::{Catalogue, PrinterProfile};

use crate::format::SlicedFormat;
use crate::panel::file_layout;

/// The machine the masks of `file` were cut for as far as laying them out goes: `target` where
/// the file names it, else the machines of the file's panel in `catalogue`, by the name it gives,
/// where all of them take that container one way; `None` where they do not (ADR 0518).
pub fn cut_for<'a>(
    file: &SlicedFile,
    catalogue: &'a Catalogue,
    target: &'a PrinterProfile,
) -> Option<&'a PrinterProfile> {
    let named = file.machine.as_deref();
    if named.is_some_and(|machine| target.is_called(machine)) {
        return Some(target);
    }
    let panel_px = (file.width_px, file.height_px);
    let of_panel: Vec<&PrinterProfile> = (catalogue
        .printers_of_panel(panel_px.0, panel_px.1, named)
        .iter())
    .map(|entry| &entry.profile)
    .filter(|printer| (printer.display.width_px, printer.display.height_px) == panel_px)
    .collect();
    let of_format: Vec<&PrinterProfile> = (of_panel.iter().copied())
        .filter(|printer| SlicedFormat::stated_by(printer).extension() == file.format)
        .collect();
    let machines = if of_format.is_empty() {
        of_panel
    } else {
        of_format
    };
    let Some(&first) = machines.first() else {
        return Some(target);
    };
    let layout =
        |printer: &PrinterProfile| file_layout(file.format, printer.mirror, printer.machine_name());
    (machines.iter())
        .all(|printer| layout(printer) == layout(first))
        .then_some(first)
}

#[cfg(test)]
mod tests {
    use core_format::PrinterTuning;

    use super::*;

    /// An empty stack of the panel `(width_px, height_px)` that `machine` is written in.
    fn file(format: &'static str, panel_px: (u32, u32), machine: Option<&str>) -> SlicedFile {
        SlicedFile {
            format,
            version: None,
            machine: machine.map(str::to_owned),
            slicer: None,
            resin: None,
            width_px: panel_px.0,
            height_px: panel_px.1,
            display_mm: None,
            layer_height_mm: 0.05,
            exposure_s: 2.0,
            bottom_exposure_s: 20.0,
            bottom_layers: 1,
            print_time_s: None,
            volume_mm3: None,
            grey_steps: 256,
            stated: PrinterTuning::default(),
            layers: Vec::new(),
            preview: None,
        }
    }

    fn named(id: &str) -> (Catalogue, PrinterProfile) {
        let catalogue = Catalogue::bundled().expect("the shipped catalogue is valid");
        let printer = catalogue.printer(id).expect("it ships").profile.clone();
        (catalogue, printer)
    }

    fn panel_of(printer: &PrinterProfile) -> (u32, u32) {
        (printer.display.width_px, printer.display.height_px)
    }

    #[test]
    fn a_file_naming_another_machine_of_the_panel_was_cut_for_that_one() {
        let (catalogue, target) = named("elegoo-saturn-3-ultra");
        let from = file("goo", panel_of(&target), Some("ELEGOO Saturn 4"));
        let found = cut_for(&from, &catalogue, &target).map(|printer| printer.name.clone());
        assert_eq!(found.as_deref(), Some("Saturn 4"));
    }

    #[test]
    fn a_file_naming_the_target_was_cut_for_it() {
        let (catalogue, target) = named("elegoo-saturn-3-ultra");
        let from = file("goo", panel_of(&target), Some(target.machine_name()));
        assert_eq!(cut_for(&from, &catalogue, &target), Some(&target));
    }

    #[test]
    fn a_file_of_a_panel_nobody_knows_was_cut_for_the_target() {
        let (catalogue, target) = named("elegoo-saturn-3-ultra");
        let from = file("goo", (17, 9), None);
        assert_eq!(cut_for(&from, &catalogue, &target), Some(&target));
    }

    #[test]
    fn a_nameless_file_two_machines_take_two_ways_was_cut_for_nobody_known() {
        let (catalogue, target) = named("elegoo-saturn-3-ultra");
        let from = file("goo", panel_of(&target), None);
        assert_eq!(cut_for(&from, &catalogue, &target), None);
    }
}
