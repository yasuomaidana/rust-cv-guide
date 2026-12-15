//! OpenCV tutorial `tutorial_filter_2d` with the `opencv` crate (calls native OpenCV).
//! Run with `cargo run --example filter2d` inside `snippets-opencv`.

use cvg_opencv::{mat_rgb, rgb_mat};
use image::RgbImage;
use opencv::core::Mat;
use opencv::imgproc;

/// `cv::filter2D` with a `side` x `side` kernel given row by row.
pub fn filter_2d(input: &RgbImage, weights: &[f32], side: i32) -> RgbImage {
    let flat = Mat::from_slice(weights).expect("kernel");
    let kernel = opencv::prelude::MatTraitConst::reshape(&flat, 1, side).expect("square kernel");
    let (src, mut dst) = (rgb_mat(input).expect("mat"), Mat::default());
    imgproc::filter_2d_def(&src, &mut dst, -1, &kernel).expect("filter2D");
    mat_rgb(&dst).expect("image")
}

/// The normalised box filter: every weight equal.
pub fn box_filter(input: &RgbImage, side: i32) -> RgbImage {
    let weights = vec![1.0 / (side * side) as f32; (side * side) as usize];
    filter_2d(input, &weights, side)
}

/// Adds the difference from the four neighbours back to the centre.
pub const SHARPEN: [f32; 9] = [0., -1., 0., -1., 5., -1., 0., -1., 0.];

pub fn main() {
    let photo = cvg_snippets::common::sample("chelsea.png");
    println!(
        "box = {:?}\nsharpen = {:?}",
        box_filter(&photo, 5).get_pixel(225, 150).0,
        filter_2d(&photo, &SHARPEN, 3).get_pixel(225, 150).0
    );
}
