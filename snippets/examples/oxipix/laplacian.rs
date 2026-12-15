//! OpenCV tutorial `tutorial_laplace_operator` with `oxipix`.
//! Run with `cargo run -p cvg-snippets --example oxipix_laplacian`.

use cvg_snippets::common::{Figure, describe, edge_figures};
use image::GrayImage;
use oxipix::imgproc::{
    blur::gaussian_blur,
    gradient::{laplacian as laplacian_of, normalize_abs},
};

/// Smooths with a Gaussian of spread `sigma`, takes the Laplacian and scales its absolute value to 0 to 255.
pub fn laplacian(input: &GrayImage, sigma: f32) -> GrayImage {
    normalize_abs(&laplacian_of(&gaussian_blur(input, sigma)))
}

/// Sigma the page starts with.
pub const SIGMA: f32 = 1.0;

/// The building photo and its Laplacian.
pub fn figures() -> Vec<Figure> {
    edge_figures("building.jpg", |input| laplacian(input, SIGMA))
}

/// Describes one pixel of each figure.
pub fn report() -> String {
    describe(&figures(), 430, 300)
}

pub fn main() {
    println!("{}", report());
}
