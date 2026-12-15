//! OpenCV tutorial `tutorial_feature_detection` with the `opencv` crate (calls native OpenCV).
//! Run with `cargo run --example fast` inside `snippets-opencv`.

use cvg_opencv::gray_mat;
use cvg_snippets::common::gray_sample;
use image::GrayImage;
use opencv::core::{KeyPoint, Mat, Ptr, Vector, no_array};
use opencv::features::{
    FastFeatureDetector, FastFeatureDetector_DetectorType, KeyPointsFilter, ORB, ORB_ScoreType,
};
use opencv::prelude::*;

/// `cv::FastFeatureDetector` (`TYPE_9_16`) with non-max suppression.
fn detector(threshold: u8) -> Ptr<FastFeatureDetector> {
    let kind = FastFeatureDetector_DetectorType::TYPE_9_16;
    FastFeatureDetector::create(i32::from(threshold), true, kind).expect("FAST")
}

fn points(keypoints: &Vector<KeyPoint>) -> Vec<(f32, f32)> {
    keypoints.iter().map(|k| (k.pt().x, k.pt().y)).collect()
}

/// The `max` strongest FAST-9 corners whose ring differs from the centre by more than `threshold` levels.
pub fn keypoints(input: &GrayImage, threshold: u8, max: usize) -> Vec<(f32, f32)> {
    let mut found = Vector::<KeyPoint>::new();
    let src = gray_mat(input).expect("mat");
    detector(threshold)
        .detect_def(&src, &mut found)
        .expect("detect");
    if max < found.len() {
        KeyPointsFilter::retain_best(&mut found, max as i32).expect("retainBest");
    }
    points(&found)
}

/// `cv::ORB`: oriented FAST over a scale pyramid with rotated BRIEF, the real thing the Rust crates lack.
pub fn orb_keypoints(input: &GrayImage, threshold: u8, max: usize) -> Vec<(f32, f32)> {
    let score = ORB_ScoreType::HARRIS_SCORE;
    let count = i32::try_from(max).unwrap_or(i32::MAX);
    let mut orb =
        ORB::create(count, 1.2, 8, 31, 0, 2, score, 31, i32::from(threshold)).expect("ORB");
    let (mut found, mut descriptors) = (Vector::<KeyPoint>::new(), Mat::default());
    let src = gray_mat(input).expect("mat");
    orb.detect_and_compute_def(&src, &no_array(), &mut found, &mut descriptors)
        .expect("ORB");
    points(&found)
}

pub fn main() {
    let photo = gray_sample("building.jpg");
    println!(
        "kept = {}\norb_kept = {}",
        keypoints(&photo, 20, 300).len(),
        orb_keypoints(&photo, 20, 300).len()
    );
}
