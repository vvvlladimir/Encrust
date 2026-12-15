use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use core_geometry::Vec3;
use egui::ColorImage;

use crate::plate::BuildPlate;
use crate::render::vertex::LabelVertex;
use crate::ui::theme;

/// The word lying in front of the plate.
const WORD: &str = "Front";

/// The depth of the band in front of the plate the word is centred in, millimetres.
const BAND_MM: f32 = 12.0;

/// Point size the word is laid out at. Only the resolution of the atlas glyphs depends on
/// it; the word is scaled to the band afterwards.
const LAYOUT_PT: f32 = 48.0;

/// How much of the band's depth the word's line height fills.
const FILL: f32 = 0.7;

/// How far the word stands over the plate, millimetres: enough that no rounding puts it
/// level with the plate's own lines.
const RELIEF_MM: f32 = 0.02;

/// A text as the font laid it out, in line heights about its own middle: corner positions
/// and atlas texels, three to a triangle.
struct Laid {
    corners: Vec<([f32; 2], [f32; 2])>,
}

/// Every text laid out so far, and the font atlas as it stood after the last of them.
#[derive(Default)]
struct Labels {
    laid: HashMap<String, Arc<Laid>>,
    atlas: Option<Arc<ColorImage>>,
}

static LABELS: Mutex<Option<Labels>> = Mutex::new(None);

/// Lays out the word and each of `texts` not laid out yet, and snapshots the font atlas
/// behind them when one was. Taking the atlas as it stands is safe: egui only appends to it.
pub fn prime(painter: &egui::Painter, texts: &[String]) {
    let Ok(mut labels) = LABELS.lock() else {
        return;
    };
    let labels = labels.get_or_insert_with(Labels::default);
    let wanted = std::iter::once(WORD).chain(texts.iter().map(String::as_str));
    let mut added = false;
    for text in wanted {
        if !labels.laid.contains_key(text) {
            labels
                .laid
                .insert(text.to_owned(), Arc::new(lay_out(painter, text)));
            added = true;
        }
    }
    if added || labels.atlas.is_none() {
        labels.atlas = Some(painter.ctx().fonts(|fonts| Arc::new(fonts.image())));
    }
}

fn lay_out(painter: &egui::Painter, text: &str) -> Laid {
    let font = egui::FontId::new(LAYOUT_PT, egui::FontFamily::Name(theme::MEDIUM.into()));
    let galley = painter.layout_no_wrap(text.to_owned(), font, egui::Color32::PLACEHOLDER);
    // Points to line heights, about the middle of the text: what is left depends on the
    // band it is put in, not on the size it happened to be laid out at.
    let scale = 1.0 / galley.rect.height().max(f32::EPSILON);
    let middle = galley.rect.center();
    let mut corners = Vec::new();
    for placed in &galley.rows {
        let mesh = &placed.row.visuals.mesh;
        for index in &mesh.indices {
            let Some(vertex) = mesh.vertices.get(*index as usize) else {
                continue;
            };
            let at = placed.pos + vertex.pos.to_vec2() - middle.to_vec2();
            corners.push(([at.x * scale, at.y * scale], [vertex.uv.x, vertex.uv.y]));
        }
    }
    Laid { corners }
}

/// The font atlas every label samples, once anything has been laid out.
pub fn atlas() -> Option<Arc<ColorImage>> {
    LABELS.lock().ok()?.as_ref()?.atlas.clone()
}

/// Where a text lies on a plate and how big: its middle, plate millimetres, the way it reads
/// and the way away from its reader, and its line height, mm.
#[derive(Debug, Clone, Copy)]
pub struct Placing {
    pub middle: Vec3,
    pub rightward: Vec3,
    pub away: Vec3,
    pub height_mm: f32,
}

/// `text` lying flat as `placing` puts it, in `colour`; nothing before it has been laid out.
///
/// Geometry rather than an overlay: it lies on the plate's plane, so it keeps the plate's
/// perspective and stays put when the camera moves.
pub fn lying(text: &str, placing: &Placing, colour: egui::Color32) -> Vec<LabelVertex> {
    let Ok(labels) = LABELS.lock() else {
        return Vec::new();
    };
    let Some(labels) = labels.as_ref() else {
        return Vec::new();
    };
    let (Some(laid), Some(atlas)) = (labels.laid.get(text), labels.atlas.as_ref()) else {
        return Vec::new();
    };
    let [width_px, height_px] = atlas.size.map(|side| side.max(1) as f32);
    let Placing {
        middle,
        rightward,
        away,
        height_mm,
    } = *placing;
    let middle = middle + Vec3::Z * RELIEF_MM;
    (laid.corners.iter())
        .map(|([x, y], [u, v])| {
            // The font lays out downwards and the plate measures away from the reader, so
            // the text's own `y` runs against the plate's.
            let at = middle + rightward * x * height_mm - away * y * height_mm;
            LabelVertex::new(at, [u / width_px, v / height_px], colour)
        })
        .collect()
}

/// The word lying before the edge `plate` calls its front, and the atlas its triangles sample.
pub fn front(plate: &BuildPlate) -> (Vec<LabelVertex>, Option<Arc<ColorImage>>) {
    let turn = plate.front_turn();
    let (rightward, away) = (turn * Vec3::X, turn * Vec3::Y);
    let depth_mm = away.x.abs() * plate.x_mm + away.y.abs() * plate.y_mm;
    let placing = Placing {
        middle: plate.center() - away * (depth_mm + BAND_MM) / 2.0,
        rightward,
        away,
        height_mm: BAND_MM * FILL,
    };
    let vertices = lying(WORD, &placing, theme::scene().label);
    let atlas = (!vertices.is_empty()).then(atlas).flatten();
    (vertices, atlas)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_drawn_before_the_word_has_been_laid_out() {
        // The atlas needs a context, which a headless test has none of; what matters is
        // that the frame asking for the word first gets an empty one rather than a panic.
        if atlas().is_none() {
            let (vertices, atlas) = front(&BuildPlate::default());
            assert!(vertices.is_empty() && atlas.is_none());
        }
    }
}
