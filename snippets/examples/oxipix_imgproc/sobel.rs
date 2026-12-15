//! OpenCV tutorial `tutorial_sobel_derivatives` with `oxipix`.
//! Run with `cargo run -p cvg-snippets --example oxipix_sobel`.

use cvg_snippets::common::{Figure, SobelOps, describe, sobel_figures};
use image::GrayImage;
use oxipix::imgproc::{
    arith::add_weighted,
    gradient::{scale_abs, sobel_x, sobel_y},
};

/// `cv::Sobel` in x, as an 8-bit picture (`convertScaleAbs`).
pub fn grad_x(input: &GrayImage) -> GrayImage {
    scale_abs(&sobel_x(input))
}

/// `cv::Sobel` in y, as an 8-bit picture.
pub fn grad_y(input: &GrayImage) -> GrayImage {
    scale_abs(&sobel_y(input))
}

/// The OpenCV tutorial's approximate gradient: half of `|x|` plus half of `|y|` (`addWeighted`).
pub fn magnitude(input: &GrayImage) -> GrayImage {
    add_weighted(&grad_x(input), &grad_y(input), (0.5, 0.5, 0.0)).expect("same size")
}

/// The x, y, and magnitude functions bundled for `cvg-live`.
pub const OPS: SobelOps = (grad_x, grad_y, magnitude);

/// The photo's x and y Sobel derivatives and the blended gradient.
pub fn figures() -> Vec<Figure> {
    sobel_figures(OPS)
}

/// Describes one pixel of each figure.
pub fn report() -> String {
    describe(&figures(), 430, 300)
}

pub fn main() {
    println!("{}", report());
}
