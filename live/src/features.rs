//! Features module: perspective transform, selectable FAST-9 / ORB feature detection, and BRIEF matching.

use crate::{marked, straightened};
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

crate::feature_match_exports!(
    select = select_matcher,
    shifted = match_features,
    pair = match_pair,
    readout = match_features_readout,
    turned = match_turned,
    turned_readout = match_turned_readout,
);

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
