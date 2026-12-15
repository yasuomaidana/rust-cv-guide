//! OpenCV tutorial `tutorial_histogram_equalization` with `oxipix`.
//! Run with `cargo run -p cvg-snippets --example oxipix_equalize`.

use cvg_snippets::common::{Figure, describe, luma_pair_figures};
use image::GrayImage;
use oxipix::imgproc::equalize::equalize_hist;

/// `cv::equalizeHist`.
pub fn equalize(input: &GrayImage) -> GrayImage {
    equalize_hist(input)
}

/// A hazy photo in grey levels and the same photo with its histogram equalised.
pub fn figures() -> Vec<Figure> {
    luma_pair_figures("building.jpg", "equalized", equalize)
}

/// Describes one pixel of each figure.
pub fn report() -> String {
    describe(&figures(), 100, 60)
}

pub fn main() {
    println!("{}", report());
}
