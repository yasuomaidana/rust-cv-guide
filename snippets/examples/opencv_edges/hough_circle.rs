//! OpenCV tutorial `tutorial_hough_circle` with the `opencv` crate (calls native OpenCV).
//! Run with `cargo run --example hough_circles` inside `snippets-opencv`.

use cvg_opencv::gray_mat;
use cvg_snippets::common::gray_sample;
use image::GrayImage;
use opencv::core::{Vec3f, Vector};
use opencv::imgproc;

/// `cv::HoughCircles` with the gradient method: circles with a radius from `min_radius` to `max_radius` pixels that
/// gather at least `votes` votes, as `(x, y, radius)`.
pub fn circles(
    input: &GrayImage,
    min_radius: f32,
    max_radius: f32,
    votes: u32,
) -> Vec<(f32, f32, f32)> {
    let smallest = (min_radius.round() as i32).max(1);
    let largest = (max_radius.round() as i32).max(smallest);
    let mut found = Vector::<Vec3f>::new();
    let src = gray_mat(input).expect("mat");
    let method = imgproc::HOUGH_GRADIENT;
    let (min_distance, canny_high) = (20.0, 150.0);
    imgproc::hough_circles(
        &src,
        &mut found,
        method,
        1.0,
        min_distance,
        canny_high,
        f64::from(votes),
        smallest,
        largest,
    )
    .expect("HoughCircles");
    found.iter().map(|c| (c[0], c[1], c[2])).collect()
}

pub fn main() {
    let photo = gray_sample("coins.png");
    println!("circles = {}", circles(&photo, 15.0, 40.0, 25).len());
}
