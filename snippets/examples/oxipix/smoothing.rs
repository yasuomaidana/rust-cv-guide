//! OpenCV tutorial `tutorial_gausian_median_blur_bilateral_filter` with `oxipix`.
//! Run with `cargo run -p cvg-snippets --example oxipix_smoothing`.

use cvg_snippets::common::{Figure, Smoothers, describe, smoothing_figures};
use image::RgbImage;
use oxipix::imgproc::{bilateral, blur, median};

/// Normalised box filter (`cv::blur`) over a square window of `2 * radius + 1` pixels.
pub fn box_blur(input: &RgbImage, radius: u32) -> RgbImage {
    blur::box_blur(input, radius)
}

/// Gaussian filter (`cv::GaussianBlur`) with spread `sigma`.
pub fn gaussian(input: &RgbImage, sigma: f32) -> RgbImage {
    blur::gaussian_blur(input, sigma)
}

/// Median filter (`cv::medianBlur`) over a window of `2 * radius + 1` pixels.
pub fn median(input: &RgbImage, radius: u32) -> RgbImage {
    median::median_blur(input, radius)
}

/// Edge-preserving smoothing (`cv::bilateralFilter`); `sigma_color` says how different two pixels may be and still mix.
pub fn bilateral(input: &RgbImage, radius: u32, sigma_color: f32) -> RgbImage {
    bilateral::bilateral_filter(input, radius, sigma_color, radius.max(1) as f32)
}

/// The photo and four 5x5 smoothings of it.
pub fn figures() -> Vec<Figure> {
    smoothing_figures(&Smoothers {
        box_blur,
        gaussian,
        median,
        bilateral,
    })
}

/// Describes one pixel of each figure.
pub fn report() -> String {
    describe(&figures(), 225, 150)
}

pub fn main() {
    println!("{}", report());
}
