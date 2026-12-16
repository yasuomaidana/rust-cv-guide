//! OpenCV tutorial `tutorial_feature_description` with `oxipix` ORB: `orb_detect_and_compute` returns the
//! keypoints and 256-bit descriptors of `cv::ORB::detectAndCompute` byte for byte (oriented FAST on a scale
//! pyramid, BRIEF tests turned by each keypoint's angle), and `match_nearest` pairs them by Hamming distance as
//! `cv::BFMatcher(NORM_HAMMING)` does. Unlike FAST + BRIEF, the matches survive a turn of the picture.
//! Run with `cargo run -p cvg-snippets --example oxipix_orb_match`.

use cvg_snippets::rotate::turn_report;
use cvg_snippets::vis::{ConsensusResult, MatchPair, consensus_matches, match_report};
use image::GrayImage;
use oxipix::imgproc::features::{Descriptor, match_nearest};
use oxipix::imgproc::orb::{KeyPoint, OrbParams, orb_detect_and_compute};

/// `cv::ORB::create(max)` with FAST threshold `threshold`: the keypoints and their descriptors.
pub fn extract_orb(
    input: &GrayImage,
    threshold: u8,
    max: usize,
) -> (Vec<KeyPoint>, Vec<Descriptor>) {
    let params = OrbParams {
        n_features: max,
        fast_threshold: threshold,
        ..OrbParams::default()
    };
    orb_detect_and_compute(input, &params).expect("OpenCV's default ORB parameters are valid")
}

/// Matches each descriptor in `query` to its nearest Hamming neighbour in `train` within `max_dist`.
pub fn match_two(
    query: &GrayImage,
    train: &GrayImage,
    threshold: u8,
    max: usize,
    max_dist: u32,
) -> ConsensusResult {
    let (ka, da) = extract_orb(query, threshold, max);
    let (kb, db) = extract_orb(train, threshold, max);
    let pairs: Vec<MatchPair> = match_nearest(&da, &db, max_dist)
        .into_iter()
        .map(|(i, j, _)| ((ka[i].x, ka[i].y), (kb[j].x, kb[j].y)))
        .collect();
    consensus_matches(&pairs, 2.0)
}

/// Default settings used on the guide page.
pub const THRESHOLD: u8 = 20;
pub const MAX: usize = 250;
pub const MAX_DIST: u32 = 32;
/// The turn of the rotated view.
pub const DEGREES: f32 = 30.0;

/// Shift recovery across four photographs, then the correct matches against copies turned by [`DEGREES`].
pub fn report() -> String {
    let shifted = match_report(match_two, THRESHOLD, MAX, MAX_DIST);
    let turned = turn_report(match_two, (THRESHOLD, MAX, MAX_DIST), DEGREES);
    format!("{shifted}\n{turned}")
}

pub fn main() {
    println!("{}", report());
}
