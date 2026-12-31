//! OpenCV tutorial `tutorial_basic_linear_transform` with `oxipix` (`cv::convertTo`).
//! Run with `cargo run -p cvg-snippets --example oxipix_basic_linear_transform`.

use cvg_snippets::common::{Figure, describe, linear_transform_figures};
use image::RgbImage;
use oxipix::imgproc::arith;

/// Adjusts contrast (`alpha`) and brightness (`beta`) for every pixel channel:
/// `dst(x, y) = clamp(alpha * src(x, y) + beta, 0, 255)`.
pub fn linear_transform(image: &RgbImage, alpha: f32, beta: f32) -> RgbImage {
    arith::convert_scale(image, alpha, beta)
}

/// A photograph and the same photograph with contrast 1.3 and brightness +40.
pub fn figures() -> Vec<Figure> {
    linear_transform_figures(linear_transform)
}

/// Describes one pixel of each figure.
pub fn report() -> String {
    describe(&figures(), 300, 150)
}

pub fn main() {
    println!("{}", report());
}
