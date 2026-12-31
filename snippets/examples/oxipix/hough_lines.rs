//! OpenCV tutorial `tutorial_hough_lines` with `oxipix`.
//! Run with `cargo run -p cvg-snippets --example oxipix_hough_lines`.

use cvg_snippets::common::{Lines, gray_sample, suppress_lines};
use image::GrayImage;
use oxipix::imgproc::{canny::canny, hough::hough_lines};

/// Lines that more than `votes` Canny edge pixels lie on, strongest first, as `cv::HoughLines` finds them.
pub fn lines(input: &GrayImage, votes: u32) -> Lines {
    hough_lines(&canny(input, 50.0, 150.0), votes)
}

/// [`lines`] with optional post-suppression: `radius == 0` keeps OpenCV's raw 4-neighbour peaks, while `radius > 0`
/// drops weaker lines within `radius` pixels and `radius` degrees of a stronger kept line.
pub fn lines_with(input: &GrayImage, votes: u32, radius: u32) -> Lines {
    let found = lines(input, votes);
    if radius > 0 {
        suppress_lines(&found, radius as f32, (radius as f32).to_radians())
    } else {
        found
    }
}

/// Votes the page starts with.
pub const VOTES: u32 = 150;

/// How many lines the building photo gives.
pub fn report() -> String {
    format!(
        "lines = {}",
        lines(&gray_sample("building.jpg"), VOTES).len()
    )
}

pub fn main() {
    println!("{}", report());
}
