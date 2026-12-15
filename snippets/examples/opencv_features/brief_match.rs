//! OpenCV tutorial `tutorial_feature_description` with the `opencv` crate (calls native OpenCV).
//! Run with `cargo run --example brief_match` inside `snippets-opencv`.

use cvg_opencv::gray_mat;
use cvg_snippets::vis::{ConsensusResult, MatchPair, consensus_matches, match_report};
use image::GrayImage;
use opencv::core::{DMatch, KeyPoint, Mat, NORM_HAMMING, Vector};
use opencv::features::{
    BFMatcher, FastFeatureDetector, FastFeatureDetector_DetectorType, KeyPointsFilter,
};
use opencv::prelude::*;
use opencv::xfeatures2d::BriefDescriptorExtractor;

/// The `max` strongest FAST-9 corners and their 256-bit (32-byte) `cv::xfeatures2d` BRIEF descriptors.
pub fn extract_brief(input: &GrayImage, threshold: u8, max: usize) -> (Vector<KeyPoint>, Mat) {
    let src = gray_mat(input).expect("mat");
    let kind = FastFeatureDetector_DetectorType::TYPE_9_16;
    let mut fast = FastFeatureDetector::create(i32::from(threshold), true, kind).expect("FAST");
    let (mut points, mut descriptors) = (Vector::<KeyPoint>::new(), Mat::default());
    fast.detect_def(&src, &mut points).expect("detect");
    KeyPointsFilter::retain_best(&mut points, max as i32).expect("retainBest");
    let mut brief = BriefDescriptorExtractor::create(32, false).expect("BRIEF");
    brief
        .compute(&src, &mut points, &mut descriptors)
        .expect("compute");
    (points, descriptors)
}

/// Matches each descriptor in `query` to its nearest Hamming neighbour in `train` within `max_dist`.
pub fn match_two(
    query: &GrayImage,
    train: &GrayImage,
    threshold: u8,
    max: usize,
    max_dist: u32,
) -> ConsensusResult {
    let (ka, da) = extract_brief(query, threshold, max);
    let (kb, db) = extract_brief(train, threshold, max);
    let mut matches = Vector::<DMatch>::new();
    if !da.empty() && !db.empty() {
        let matcher = BFMatcher::create(NORM_HAMMING, false).expect("matcher");
        matcher
            .train_match_def(&da, &db, &mut matches)
            .expect("match");
    }
    let at = |keys: &Vector<KeyPoint>, i: i32| {
        let p = keys.get(i as usize).expect("keypoint").pt();
        (p.x, p.y)
    };
    let pairs: Vec<MatchPair> = matches
        .iter()
        .filter(|m| m.distance <= max_dist as f32)
        .map(|m| (at(&ka, m.query_idx), at(&kb, m.train_idx)))
        .collect();
    consensus_matches(&pairs, 2.0)
}

pub fn main() {
    println!("{}", match_report(match_two, 20, 250, 32));
}
