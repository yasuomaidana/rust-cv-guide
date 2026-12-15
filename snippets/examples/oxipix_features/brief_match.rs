//! OpenCV tutorial `tutorial_feature_description` with `oxipix`: FAST-9 keypoints, 256-bit BRIEF descriptors and
//! brute-force Hamming matching (`fast`, `brief`, `match_nearest`). `oxipix` 0.2.0 has no ORB (no orientation, no
//! scale pyramid, OXI-143), so like the `imageproc` version this matches translated views, not rotated or scaled ones.
//! Run with `cargo run -p cvg-snippets --example oxipix_brief_match`.

use cvg_snippets::brief::{fits, pairs};
use cvg_snippets::vis::{ConsensusResult, MatchPair, consensus_matches, match_report};
use image::GrayImage;
use oxipix::imgproc::features::{Descriptor, brief, fast, match_nearest, strongest};

/// The `max` strongest FAST-9 corners (OpenCV's non-max suppression) that leave room for the 31x31 patch, and
/// their BRIEF descriptors over the guide's shared 256 test pairs.
pub fn extract_brief(
    input: &GrayImage,
    threshold: u8,
    max: usize,
) -> (Vec<(u32, u32)>, Vec<Descriptor>) {
    let (w, h) = input.dimensions();
    let mut corners = fast(input, threshold, true);
    corners.retain(|c| fits(c.x, c.y, w, h));
    let points: Vec<(u32, u32)> = strongest(corners, max).iter().map(|c| (c.x, c.y)).collect();
    let descriptors = brief(input, &points, &pairs());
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
    let (pa, da) = extract_brief(query, threshold, max);
    let (pb, db) = extract_brief(train, threshold, max);
    let at = |(x, y): (u32, u32)| (x as f32, y as f32);
    let pairs: Vec<MatchPair> = match_nearest(&da, &db, max_dist)
        .into_iter()
        .map(|(i, j, _)| (at(pa[i]), at(pb[j])))
        .collect();
    consensus_matches(&pairs, 2.0)
}

/// Default settings used on the guide page.
pub const THRESHOLD: u8 = 20;
pub const MAX: usize = 250;
pub const MAX_DIST: u32 = 32;

/// Evaluates translation shift recovery across four diverse photographs.
pub fn report() -> String {
    match_report(match_two, THRESHOLD, MAX, MAX_DIST)
}

pub fn main() {
    println!("{}", report());
}
