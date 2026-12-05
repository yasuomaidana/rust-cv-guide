//! OpenCV tutorial `tutorial_erosion_dilatation` with `oxipix`.
//! Run with `cargo run -p cvg-snippets --example oxipix_erosion`.

use cvg_snippets::common::{Figure, MorphOps, morph_figures, white_pixel_report};
use image::GrayImage;
use oxipix::imgproc::{
    morph::{dilate, erode},
    threshold::{otsu_level, threshold_binary},
};

/// The coin mask: bright pixels above Otsu's level.
pub fn coin_mask(grey: &GrayImage) -> GrayImage {
    threshold_binary(grey, otsu_level(grey))
}

/// Erosion with a square structuring element of `2 * radius + 1` pixels.
pub fn shrink(mask: &GrayImage, radius: u8) -> GrayImage {
    erode(mask, radius.into(), radius.into())
}

/// Dilation with a square structuring element of `2 * radius + 1` pixels.
pub fn grow(mask: &GrayImage, radius: u8) -> GrayImage {
    dilate(mask, radius.into(), radius.into())
}

/// The mask, erode, and dilate functions bundled for `cvg-live`.
pub const OPS: MorphOps = (coin_mask, shrink, grow);

/// The coin mask, eroded and dilated with a 5x5 square (radius 2).
pub fn figures() -> Vec<Figure> {
    morph_figures(OPS)
}

/// Counts white pixels before and after erosion/dilation.
pub fn report() -> String {
    white_pixel_report(figures())
}

pub fn main() {
    println!("{}", report());
}
