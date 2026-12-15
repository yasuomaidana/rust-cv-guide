//! OpenCV tutorial `tutorial_adding_images` with `oxipix` (`cv::addWeighted`).
//! Run with `cargo run -p cvg-snippets --example oxipix_adding_images`.

use cvg_snippets::common::{Figure, describe, sample};
use image::{DynamicImage, RgbImage};
use oxipix::imgproc::arith;

/// Blends two same-size images with `dst = alpha * a + (1 - alpha) * b`.
/// Returns `None` when the sizes differ.
pub fn add_weighted(a: &RgbImage, b: &RgbImage, alpha: f32) -> Option<RgbImage> {
    arith::add_weighted(a, b, (alpha, 1.0 - alpha, 0.0))
}

/// The tutorial's two logos and their 70 % / 30 % blend.
pub fn figures() -> Vec<Figure> {
    let first = sample("LinuxLogo.jpg");
    let second = sample("WindowsLogo.jpg");
    let blended = add_weighted(&first, &second, 0.7).expect("same size");
    vec![
        ("first", DynamicImage::ImageRgb8(first)),
        ("second", DynamicImage::ImageRgb8(second)),
        ("blended", DynamicImage::ImageRgb8(blended)),
    ]
}

/// Describes the centre pixel of each figure.
pub fn report() -> String {
    describe(&figures(), 160, 120)
}

pub fn main() {
    println!("{}", report());
}
