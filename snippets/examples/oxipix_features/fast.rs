//! OpenCV tutorial `tutorial_feature_detection` with `oxipix`: FAST-9 corners, the same as `cv::FAST` with
//! non-max suppression, and the strongest `max` of them. Its "descriptor-ready" keypoints are FAST-9 corners far
//! enough from the border for BRIEF, without an orientation; `orb` gives oriented keypoints over a scale pyramid.
//! Run with `cargo run -p cvg-snippets --example oxipix_fast`.

use cvg_snippets::brief::fits;
use cvg_snippets::common::{FeatureAlgorithm, gray_sample};
use image::GrayImage;
use oxipix::imgproc::features::{Corner, fast, fast9, strongest, suppress_non_max};

pub type Algorithm = FeatureAlgorithm;

fn points(corners: &[Corner]) -> Vec<(f32, f32)> {
    corners.iter().map(|c| (c.x as f32, c.y as f32)).collect()
}

/// The `max` strongest FAST-9 corners whose ring differs from the centre by more than `threshold` levels,
/// after OpenCV's 3x3 non-max suppression.
pub fn keypoints(input: &GrayImage, threshold: u8, max: usize) -> Vec<(f32, f32)> {
    points(&strongest(fast(input, threshold, true), max))
}

/// As [`keypoints`], keeping only corners at least 17 pixels inside, where a 31x31 BRIEF patch fits.
pub fn descriptor_ready(input: &GrayImage, threshold: u8, max: usize) -> Vec<(f32, f32)> {
    let (w, h) = input.dimensions();
    let mut corners = fast(input, threshold, true);
    corners.retain(|c| fits(c.x, c.y, w, h));
    points(&strongest(corners, max))
}

/// Dispatches FAST-9 or descriptor-ready detection with the shared `(threshold, max)` controls.
pub fn detect(input: &GrayImage, algo: Algorithm, threshold: u8, max: usize) -> Vec<(f32, f32)> {
    algo.run(input, threshold, max, keypoints, descriptor_ready)
}

/// Settings the page starts with.
pub const THRESHOLD: u8 = 20;
pub const MAX: usize = 300;

/// Counts FAST-9 corners before and after non-max suppression (done in two steps here to show both), then the
/// kept and descriptor-ready keypoints, on the building photo.
pub fn report() -> String {
    let photo = gray_sample("building.jpg");
    let (w, h) = photo.dimensions();
    let all = fast9(&photo, THRESHOLD);
    let suppressed = suppress_non_max(&all, w, h).len();
    let kept = keypoints(&photo, THRESHOLD, MAX).len();
    let ready = descriptor_ready(&photo, THRESHOLD, MAX).len();
    format!(
        "raw = {}\ncorners = {suppressed}\nkept = {kept}\ndescriptor_ready = {ready}",
        all.len()
    )
}

pub fn main() {
    println!("{}", report());
}
