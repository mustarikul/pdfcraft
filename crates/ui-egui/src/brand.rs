//! The PDFgear logo, drawn from a raw 128x128 RGBA image baked in at build time.

use std::sync::Arc;

use craft::ui::contract::Show as _;
use craft::ui::display::{Picture, PictureSize};

const LOGO_RGBA: &[u8] = include_bytes!("../../../assets/app-icon/pdfgear-logo-128.rgba");
const LOGO_PX: usize = 128;

fn logo_image() -> egui::ColorImage {
    egui::ColorImage::from_rgba_unmultiplied([LOGO_PX, LOGO_PX], LOGO_RGBA)
}

/// The square PDFgear logo at `size`.
pub(crate) fn mark(ui: &mut egui::Ui, size: PictureSize) {
    let _ = Picture::new("PDFgear".to_string(), 0x5044_4667_6561_72, &logo_image).extent(size).show(ui);
}

/// The PDFgear logo for the About window.
pub(crate) fn logo() -> Arc<egui::ColorImage> {
    Arc::new(logo_image())
}
