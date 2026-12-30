//! OpenCV tutorial `tutorial_feature_description` in pure Rust: FAST-9 keypoints + 256-bit BRIEF descriptors,
//! and single-scale oriented FAST + rotation-steered 256-bit BRIEF.
//! Run with `cargo run -p cvg-snippets --example brief_match`.

use cvg_snippets::brief::{self, suppress_non_max};
use cvg_snippets::vis::{ConsensusResult, MatchPair, consensus_matches, match_report};
use image::GrayImage;
use imageproc::{
    binary_descriptors::{
        BinaryDescriptor,
        brief::{BriefDescriptor, TestPair, brief},
    },
    corners::{corners_fast9, oriented_fast},
    point::Point,
};

/// Edge clearance passed to `oriented_fast` so rotated 31x31 BRIEF taps + 5x5 means stay inside the image.
const ORB_EDGE_RADIUS: u32 = 23;

/// The shared deterministic set of 256 BRIEF test pairs inside the 31x31 patch, as `imageproc` test pairs.
pub fn fixed_pairs() -> Vec<TestPair> {
    brief::pairs()
        .iter()
        .map(|&(x0, y0, x1, y1)| TestPair {
            p0: Point::new(x0, y0),
            p1: Point::new(x1, y1),
        })
        .collect()
}

/// Extracts at most `max` FAST-9 corners (thinned by 3x3 non-max suppression, kept 17 px clear of the edges
/// for the 31x31 BRIEF patch) and computes 256-bit BRIEF descriptors.
pub fn extract_brief(input: &GrayImage, threshold: u8, max: usize) -> Vec<BriefDescriptor> {
    let (w, h) = input.dimensions();
    if w <= 34 || h <= 34 {
        return Vec::new();
    }
    let all: Vec<(u32, u32, f32)> = corners_fast9(input, threshold)
        .iter()
        .map(|c| (c.x, c.y, c.score))
        .collect();
    let mut corners = suppress_non_max(&all);
    corners.retain(|&(x, y, _)| brief::fits(x, y, w, h));
    corners.sort_by(|a, b| b.2.total_cmp(&a.2));
    corners.truncate(max);
    let points: Vec<Point<u32>> = corners.iter().map(|&(x, y, _)| Point::new(x, y)).collect();
    if points.is_empty() {
        return Vec::new();
    }
    brief(input, &points, 256, Some(&fixed_pairs()))
        .expect("keypoints stay 17 px inside borders")
        .0
}

/// Extracts at most `max` oriented FAST-9 corners and their rotation-steered 256-bit BRIEF descriptors.
pub fn extract_orb(input: &GrayImage, threshold: u8, max: usize) -> Vec<((f32, f32), [u64; 4])> {
    let (w, h) = input.dimensions();
    if w <= ORB_EDGE_RADIUS * 2 || h <= ORB_EDGE_RADIUS * 2 {
        return Vec::new();
    }
    let test_pairs = brief::pairs();
    let integral = brief::Integral::new(input);
    oriented_fast(input, Some(threshold), max, ORB_EDGE_RADIUS, Some(1))
        .into_iter()
        .map(|c| {
            let desc = brief::rotated_bits(
                &integral,
                c.corner.x,
                c.corner.y,
                c.orientation,
                &test_pairs,
            );
            ((c.corner.x as f32, c.corner.y as f32), desc)
        })
        .collect()
}

fn match_descriptors<D>(
    query: &[((f32, f32), D)],
    train: &[((f32, f32), D)],
    max_dist: u32,
    distance: impl Fn(&D, &D) -> u32,
) -> ConsensusResult {
    let pairs: Vec<MatchPair> = query
        .iter()
        .filter_map(|(pa, da)| {
            let (pb, dist) = train
                .iter()
                .map(|(pb, db)| (*pb, distance(da, db)))
                .min_by_key(|&(_, d)| d)?;
            (dist <= max_dist).then_some((*pa, pb))
        })
        .collect();
    consensus_matches(&pairs, 2.0)
}

/// Matches each descriptor in `query` to its nearest Hamming neighbour in `train` within `max_dist`.
pub fn match_two(
    query: &GrayImage,
    train: &GrayImage,
    threshold: u8,
    max: usize,
    max_dist: u32,
) -> ConsensusResult {
    let qa: Vec<((f32, f32), BriefDescriptor)> = extract_brief(query, threshold, max)
        .into_iter()
        .map(|d| ((d.corner.x as f32, d.corner.y as f32), d))
        .collect();
    let tb: Vec<((f32, f32), BriefDescriptor)> = extract_brief(train, threshold, max)
        .into_iter()
        .map(|d| ((d.corner.x as f32, d.corner.y as f32), d))
        .collect();
    match_descriptors(&qa, &tb, max_dist, |a, b| a.hamming_distance(b))
}

/// Matches oriented FAST-9 corners with rotation-steered 256-bit BRIEF descriptors.
pub fn match_two_orb(
    query: &GrayImage,
    train: &GrayImage,
    threshold: u8,
    max: usize,
    max_dist: u32,
) -> ConsensusResult {
    let qa = extract_orb(query, threshold, max);
    let tb = extract_orb(train, threshold, max);
    match_descriptors(&qa, &tb, max_dist, brief::hamming)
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
