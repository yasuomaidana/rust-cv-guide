//! OpenCV tutorial `tutorial_opening_closing_hats` with `oxipix`.
//! Run with `cargo run -p cvg-snippets --example oxipix_morphology`.

use cvg_snippets::common::{Figure, Hats, describe, hat_figures};
use image::GrayImage;
use oxipix::imgproc::morph;

/// Opening with a square window of `2 * radius + 1` pixels.
pub fn open(grey: &GrayImage, radius: u8) -> GrayImage {
    morph::open(grey, radius.into(), radius.into())
}

/// Closing with the same window.
pub fn close(grey: &GrayImage, radius: u8) -> GrayImage {
    morph::close(grey, radius.into(), radius.into())
}

/// The picture minus its opening.
pub fn top_hat(grey: &GrayImage, radius: u8) -> GrayImage {
    morph::top_hat(grey, radius.into(), radius.into())
}

/// The closing minus the picture.
pub fn black_hat(grey: &GrayImage, radius: u8) -> GrayImage {
    morph::black_hat(grey, radius.into(), radius.into())
}

/// Dilation minus erosion.
pub fn gradient(grey: &GrayImage, radius: u8) -> GrayImage {
    morph::gradient(grey, radius.into(), radius.into())
}

/// Every operation of the tutorial, ready for the shared figures code.
pub const OPS: Hats = Hats {
    open,
    close,
    top_hat,
    black_hat,
    gradient,
};

/// The coin photo and the five operations on it with a 7x7 window.
pub fn figures() -> Vec<Figure> {
    hat_figures(&OPS)
}

/// Describes one pixel of each figure, on the edge of a coin.
pub fn report() -> String {
    describe(&figures(), 190, 150)
}

pub fn main() {
    println!("{}", report());
}
