//! OpenCV tutorial `tutorial_feature_detection` with `oxipix` ORB: `orb_detect` returns the keypoints of
//! `cv::ORB::detect`, keypoint for keypoint (FAST-9 on an 8-level pyramid, ranked by the Harris response, each
//! with the orientation of its intensity centroid). Run with `cargo run -p cvg-snippets --example oxipix_orb`.

use cvg_snippets::common::gray_sample;
use image::GrayImage;
use oxipix::imgproc::orb::{KeyPoint, OrbParams, orb_detect};

/// `cv::ORB::create(max)` with FAST threshold `threshold` and OpenCV's other defaults (scale 1.2, 8 levels,
/// 31x31 patch, Harris ranking).
pub fn keypoints(input: &GrayImage, threshold: u8, max: usize) -> Vec<KeyPoint> {
    let params = OrbParams {
        n_features: max,
        fast_threshold: threshold,
        ..OrbParams::default()
    };
    orb_detect(input, &params).expect("OpenCV's default ORB parameters are valid")
}

/// The positions of [`keypoints`], in the coordinates of the input picture.
pub fn points(input: &GrayImage, threshold: u8, max: usize) -> Vec<(f32, f32)> {
    let found = keypoints(input, threshold, max);
    found.iter().map(|k| (k.x, k.y)).collect()
}

/// Settings the page starts with.
pub const THRESHOLD: u8 = 20;
pub const MAX: usize = 300;

/// Counts the keypoints on the building photo, how many pyramid levels they come from, and the range of their
/// patch sizes and orientations.
pub fn report() -> String {
    let found = keypoints(&gray_sample("building.jpg"), THRESHOLD, MAX);
    let levels = found.iter().map(|k| k.octave).max().map_or(0, |o| o + 1);
    let range = |f: fn(&KeyPoint) -> f32| {
        let values = found.iter().map(f);
        let low = values.clone().fold(f32::INFINITY, f32::min);
        (low, values.fold(0.0, f32::max))
    };
    let ((small, large), (first, last)) = (range(|k| k.size), range(|k| k.angle));
    format!(
        "keypoints = {}\nlevels = {levels}\npatch = {small:.0} to {large:.0} px\nangles = {first:.0} to {last:.0} degrees",
        found.len()
    )
}

pub fn main() {
    println!("{}", report());
}
