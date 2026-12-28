//! A line of text in a font, outlined, stood up as closed prisms and laid on a model's
//! surface, flat or bent onto it, to be raised out of it or sunk into it. See
//! `docs/design/labels.md`.

mod drape;
mod error;
mod font;
mod label;
mod outline;
mod prism;
mod sheet;

pub use error::TextError;
pub use font::{BUNDLED_FONT, Font};
pub use label::{Frame, LABEL_DEPTH_MM, LETTER_HEIGHT_MM, Label, LabelSettings, label};
pub use outline::{MOST_CHARACTERS, Shape, outline};
pub use prism::prism;
