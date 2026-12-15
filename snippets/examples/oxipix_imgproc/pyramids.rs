//! OpenCV tutorial `tutorial_pyramids` with `oxipix`: `pyrDown` and `pyrUp`, both bit-exact with OpenCV.
//! Run with `cargo run -p cvg-snippets --example oxipix_pyramids`.

use cvg_snippets::common::{Figure, pyramid_figures, pyramid_report, pyramid_steps};
use image::RgbImage;
use oxipix::imgproc::pyramid::{pyr_down, pyr_up};

/// Goes down `levels` times (each `pyrDown` blurs and halves both sides, rounded up), then, if `back` is set,
/// up the same number of times (each `pyrUp` doubles both sides and blurs): a blurred copy of about the input size.
pub fn pyramid(input: &RgbImage, levels: u32, back: bool) -> RgbImage {
    pyramid_steps(input, levels, back, (pyr_down, pyr_up))
}

/// The photo, three pyramid levels down, and the third level brought back up.
pub fn figures() -> Vec<Figure> {
    pyramid_figures(pyramid)
}

/// Describes one pixel of each figure and lists their sizes.
pub fn report() -> String {
    pyramid_report(&figures())
}

pub fn main() {
    println!("{}", report());
}
