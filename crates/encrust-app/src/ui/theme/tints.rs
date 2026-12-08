//! The tints that tell things of a kind apart: exposure bands, painted parts, the sides of a
//! cut and groups of supports.
#![expect(clippy::disallowed_methods, reason = "the palette is defined here")]

use egui::Color32;

use super::scene;

/// What an exposure band is tinted with, on the model and beside its own fields. Six
/// hues that stay apart from the model's grey and from the accent.
const BAND_TINTS: [Color32; 6] = [
    Color32::from_rgb(0x4f, 0x8e, 0xc9),
    Color32::from_rgb(0x7a, 0xa8, 0x5c),
    Color32::from_rgb(0xc9, 0x7f, 0xd1),
    Color32::from_rgb(0xe0, 0xa3, 0x3a),
    Color32::from_rgb(0x4f, 0xc9, 0xbb),
    Color32::from_rgb(0xd1, 0x58, 0x4c),
];

/// The tint of band `index`, cycling once the palette runs out.
pub fn band_tint(index: usize) -> Color32 {
    BAND_TINTS[index % BAND_TINTS.len()]
}

/// What the parts a model is painted into are washed in, apart from the selection's amber;
/// a figure past ten parts repeats them, away from each other in its numbering.
const SEGMENT_TINTS: [Color32; 10] = [
    Color32::from_rgb(0x5f, 0x9e, 0xc4),
    Color32::from_rgb(0xe0, 0x8a, 0x6a),
    Color32::from_rgb(0x7a, 0xa8, 0x5c),
    Color32::from_rgb(0xb0, 0x7c, 0xd1),
    Color32::from_rgb(0x4f, 0xc9, 0xbb),
    Color32::from_rgb(0xd1, 0x58, 0x7a),
    Color32::from_rgb(0x9c, 0x8a, 0x5a),
    Color32::from_rgb(0x6a, 0x7f, 0xd8),
    Color32::from_rgb(0xa8, 0xc4, 0x4f),
    Color32::from_rgb(0xc9, 0x6f, 0x4f),
];

/// The tint of part `index` of a painting, cycling once the palette runs out.
pub fn segment_tint(index: usize) -> Color32 {
    SEGMENT_TINTS[index % SEGMENT_TINTS.len()]
}

/// What the sides of a model about to be cut are washed in: the part a line cuts off warm,
/// the rest cool, both apart from the selection's amber and the cut line's rust.
const PART_TINTS: [Color32; 2] = [SEGMENT_TINTS[1], SEGMENT_TINTS[0]];

/// The tint of side `index` of a cut, the part first.
pub fn part_tint(index: usize) -> Color32 {
    PART_TINTS[index % PART_TINTS.len()]
}

/// What each group of supports past the first is drawn in, on the plate and beside its
/// row; the first is the scene's own support colour. Cool and apart from the marks.
const SUPPORT_TINTS: [Color32; 5] = [
    Color32::from_rgb(0x3f, 0x9e, 0x8c),
    Color32::from_rgb(0x8c, 0x6c, 0xc4),
    Color32::from_rgb(0x6f, 0x9a, 0x45),
    Color32::from_rgb(0xb8, 0x62, 0x9a),
    Color32::from_rgb(0x3f, 0x86, 0xc4),
];

/// The colour supports of `group` are drawn in, cycling once the palette runs out.
pub fn support_tint(group: usize) -> Color32 {
    match group % (SUPPORT_TINTS.len() + 1) {
        0 => scene().support,
        tint => SUPPORT_TINTS[tint - 1],
    }
}
