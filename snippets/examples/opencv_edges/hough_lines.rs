//! OpenCV tutorial `tutorial_hough_lines` with the `opencv` crate (calls native OpenCV).
//! Run with `cargo run --example hough_lines` inside `snippets-opencv`.

use cvg_opencv::gray_mat;
use cvg_snippets::common::{Lines, gray_sample};
use image::GrayImage;
use opencv::core::{Mat, Size, Vec2f, Vector};
use opencv::imgproc;

/// `cv::GaussianBlur`, `cv::Canny` (L2 gradient), then `cv::HoughLines`: lines that at least `votes` edge pixels
/// lie on, as `(rho, theta)`.
pub fn lines(input: &GrayImage, votes: u32) -> Lines {
    let src = gray_mat(input).expect("mat");
    let mut smooth = Mat::default();
    imgproc::gaussian_blur_def(&src, &mut smooth, Size::new(0, 0), 1.4).expect("blur");
    let mut edges = Mat::default();
    imgproc::canny(&smooth, &mut edges, 50.0, 150.0, 3, true).expect("canny");
    let mut found = Vector::<Vec2f>::new();
    let angle = std::f64::consts::PI / 180.0;
    imgproc::hough_lines_def(&edges, &mut found, 1.0, angle, votes as i32).expect("HoughLines");
    found.iter().map(|l| (l[0], l[1])).collect()
}

pub fn main() {
    let photo = gray_sample("building.jpg");
    println!("lines = {}", lines(&photo, 150).len());
}
