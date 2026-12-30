//! Features module: perspective transform, selectable FAST-9 / ORB feature detection, and BRIEF matching.

use crate::{
    gray, marked, match_readout, matched_pair, matched_shifted, matched_turned, shifted_pair,
    straightened, turn_readout,
};
use wasm_bindgen::prelude::*;

#[allow(dead_code)]
#[path = "../../snippets/examples/features/homography.rs"]
mod homography;

#[allow(dead_code)]
#[path = "../../snippets/examples/features/fast.rs"]
mod fast;

#[allow(dead_code)]
#[path = "../../snippets/examples/features/brief_match.rs"]
mod brief_match;

/// Straightens the invoice quad, pulled `shrink` of the way to its centre, bilinearly.
#[wasm_bindgen]
pub fn unwarp(pixels: &[u8], width: u32, height: u32, shrink: f32) -> Vec<u8> {
    straightened(pixels, width, height, shrink, homography::unwarp)
}

/// Feature keypoints (`algo`: 0 = FAST-9, 1 = ORB-style) via `imageproc`, marked with crosses.
#[wasm_bindgen]
pub fn features_detect(px: &[u8], w: u32, h: u32, algo: u32, thresh: u32, max: u32) -> Vec<u8> {
    marked(px, w, h, algo, thresh, max, fast::detect)
}

fn select_matcher(algo: u32) -> (&'static str, cvg_snippets::vis::Matcher) {
    match algo {
        0 => ("imageproc FAST+BRIEF", brief_match::match_two),
        _ => ("imageproc ORB (oriented FAST)", brief_match::match_two_orb),
    }
}

/// Descriptor matches against a copy cropped by `(dx, dy)` (`algo`: 0 = FAST+BRIEF, 1 = oriented FAST + rotated BRIEF).
#[wasm_bindgen]
pub fn match_features(p: &[u8], w: u32, h: u32, algo: u32, dx: u32, dy: u32, d: u32) -> Vec<u8> {
    let (_, matcher) = select_matcher(algo);
    matched_shifted(p, w, h, dx, dy, d, matcher)
}

/// Descriptor matches between two separate images `a` and `b` (`algo`: 0 = FAST+BRIEF, 1 = oriented FAST + rotated BRIEF).
#[wasm_bindgen]
pub fn match_pair(a: &[u8], b: &[u8], w: u32, h: u32, algo: u32, d: u32) -> Vec<u8> {
    let (_, matcher) = select_matcher(algo);
    matched_pair(a, b, w, h, d, matcher)
}

/// Text summary of `imageproc` matching on the shifted view.
#[wasm_bindgen]
pub fn match_features_readout(
    p: &[u8],
    w: u32,
    h: u32,
    algo: u32,
    dx: u32,
    dy: u32,
    d: u32,
) -> String {
    let (label, matcher) = select_matcher(algo);
    let views = shifted_pair(p, w, h, dx, dy);
    match_readout(label, views, d, matcher)
}

/// Matches against a copy turned by `degrees` (`algo`: 0 = FAST+BRIEF, 1 = oriented FAST + rotated BRIEF).
#[wasm_bindgen]
pub fn match_turned(p: &[u8], w: u32, h: u32, algo: u32, degrees: f32, d: u32) -> Vec<u8> {
    let (_, matcher) = select_matcher(algo);
    matched_turned(p, w, h, degrees, d, matcher)
}

/// Text summary of `imageproc` matching on the turned view.
#[wasm_bindgen]
pub fn match_turned_readout(p: &[u8], w: u32, h: u32, algo: u32, degrees: f32, d: u32) -> String {
    let (label, matcher) = select_matcher(algo);
    let grey = gray(p, w, h);
    turn_readout(label, &grey, degrees, d, matcher)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{SIDE, assert_picture, pixels};
    use rstest::rstest;

    #[test]
    fn unwarping_keeps_the_size() {
        assert_picture(&unwarp(&pixels(), SIDE, SIDE, 0.1));
    }

    #[rstest]
    #[case(0)]
    #[case(1)]
    fn features_detect_keeps_the_size(#[case] algo: u32) {
        assert_picture(&features_detect(&pixels(), SIDE, SIDE, algo, 20, 50));
    }

    #[rstest]
    #[case(0, "imageproc FAST+BRIEF")]
    #[case(1, "imageproc ORB (oriented FAST)")]
    fn matching_runs_on_shifted_and_paired_views(#[case] algo: u32, #[case] label: &str) {
        assert_picture(&match_features(&pixels(), SIDE, SIDE, algo, 2, 2, 32));
        assert_picture(&match_pair(&pixels(), &pixels(), SIDE, SIDE, algo, 32));
        assert_eq!(
            match_features_readout(&pixels(), SIDE, SIDE, algo, 2, 2, 32),
            format!("{label}: no matches")
        );
        let mut img = image::GrayImage::new(64, 64);
        for (bx, by) in [(24, 24), (40, 24), (24, 40), (40, 40)] {
            for dy in 0..3 {
                for dx in 0..3 {
                    img.put_pixel(bx + dx, by + dy, image::Luma([255]));
                }
            }
        }
        let textured = crate::rgba(img);
        assert!(match_features_readout(&textured, 64, 64, algo, 2, 2, 32).contains("inliers"));
    }

    #[rstest]
    #[case(0, "imageproc FAST+BRIEF")]
    #[case(1, "imageproc ORB (oriented FAST)")]
    fn matching_runs_on_a_turned_view(#[case] algo: u32, #[case] label: &str) {
        crate::testing::assert_turned(match_turned, match_turned_readout, algo, label);
    }
}
