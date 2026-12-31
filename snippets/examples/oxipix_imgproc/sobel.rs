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

/// The Euclidean gradient magnitude `sqrt(Gx^2 + Gy^2)` from signed 16-bit derivatives, saturated to 255.
pub fn magnitude(input: &GrayImage) -> GrayImage {
    let (gx, gy) = (sobel_x(input), sobel_y(input));
    let data = gx
        .as_raw()
        .iter()
        .zip(gy.as_raw())
        .map(|(&x, &y)| {
            let (fx, fy) = (f32::from(x), f32::from(y));
            ((fx * fx + fy * fy).sqrt() as u16).min(255) as u8
        })
        .collect();
    GrayImage::from_raw(input.width(), input.height(), data).expect("one byte per pixel")
}

/// The OpenCV tutorial's approximate gradient: half of `|x|` plus half of `|y|` (`addWeighted`).
pub fn blended(input: &GrayImage) -> GrayImage {
    add_weighted(&grad_x(input), &grad_y(input), (0.5, 0.5, 0.0)).expect("same size")
}

/// The x, y, Euclidean magnitude, and OpenCV 50/50 blend functions bundled for `cvg-live`.
pub const OPS: SobelOps = (grad_x, grad_y, magnitude, blended);

/// The photo's x and y Sobel derivatives and the Euclidean gradient magnitude.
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
