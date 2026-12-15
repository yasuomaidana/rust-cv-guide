//! OpenCV tutorial `tutorial_pyramids` in pure Rust: `pyrDown` and `pyrUp`.
//! Run with `cargo run -p cvg-snippets --example pyramids`.

use cvg_snippets::common::{Figure, pyramid_figures, pyramid_report, pyramid_steps};
use image::{RgbImage, imageops};
use imageproc::filter::separable_filter_equal;

/// The 5-tap binomial kernel OpenCV's `pyrDown` blurs with.
const BINOMIAL: [f32; 5] = [1.0 / 16.0, 4.0 / 16.0, 6.0 / 16.0, 4.0 / 16.0, 1.0 / 16.0];

/// `cv::pyrDown`: blur, then keep every second row and column, so each side halves (rounded up).
pub fn pyr_down(input: &RgbImage) -> RgbImage {
    let blurred = separable_filter_equal(input, &BINOMIAL);
    RgbImage::from_fn(
        input.width().div_ceil(2),
        input.height().div_ceil(2),
        |x, y| *blurred.get_pixel(2 * x, 2 * y),
    )
}

/// `cv::pyrUp`: double each side with bilinear interpolation (OpenCV inserts zeros and blurs; the result is the same kind of smooth).
pub fn pyr_up(input: &RgbImage) -> RgbImage {
    imageops::resize(
        input,
        input.width() * 2,
        input.height() * 2,
        imageops::FilterType::Triangle,
    )
}

/// Goes down `levels` times, then, if `back` is set, up the same number of times: a blurred copy of the original size.
pub fn pyramid(input: &RgbImage, levels: u32, back: bool) -> RgbImage {
    pyramid_steps(input, levels, back, (pyr_down, pyr_up))
}

/// The photo and three levels down, and the third level brought back up.
pub fn figures() -> Vec<Figure> {
    pyramid_figures(pyramid)
}

/// Describes one pixel of each figure, then lists their sizes.
pub fn report() -> String {
    pyramid_report(&figures())
}

pub fn main() {
    println!("{}", report());
}
