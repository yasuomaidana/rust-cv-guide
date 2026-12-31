//! The same live examples computed by `oxipix`, shown beside the `image` + `imageproc` result.

use crate::{
    BILATERAL_SIGMA_COLOR, gray, marked, morph_op, outlined, rgb, rgba, sobel_op, straightened,
};
use cvg_snippets::common::{FeatureAlgorithm, draw_circles, draw_lines, hat, on_canvas};
use image::GrayImage;
use wasm_bindgen::prelude::*;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix/canny.rs"]
mod canny;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix/hough_circles.rs"]
mod hough_circles;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix/morphology.rs"]
mod morphology;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix/laplacian.rs"]
mod laplacian;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix/hough_lines.rs"]
mod hough_lines;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix/smoothing.rs"]
mod smoothing;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix_core/adding_images.rs"]
mod adding_images;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix_core/basic_linear_transform.rs"]
mod basic_linear_transform;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix_imgproc/erosion.rs"]
mod erosion;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix_imgproc/distance.rs"]
mod distance;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix_imgproc/sobel.rs"]
mod sobel;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix_imgproc/equalize.rs"]
mod equalize;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix_imgproc/filter2d.rs"]
mod filter2d;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix_imgproc/pyramids.rs"]
mod pyramids;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix_imgproc/warp_affine.rs"]
mod warp_affine;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix_imgproc/in_range.rs"]
mod in_range;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix/contours.rs"]
mod contours;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix/homography.rs"]
mod homography;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix_imgproc/threshold.rs"]
mod threshold;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix_features/fast.rs"]
mod fast;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix_features/brief_match.rs"]
mod brief_match;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix_features/orb.rs"]
mod orb;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix_features/orb_match.rs"]
mod orb_match;

/// `cv::addWeighted` with `beta = 1 - alpha`, by `oxipix`.
#[wasm_bindgen]
pub fn blend_oxipix(first: &[u8], second: &[u8], width: u32, height: u32, alpha: f32) -> Vec<u8> {
    let (a, b) = (rgb(first, width, height), rgb(second, width, height));
    rgba(adding_images::add_weighted(&a, &b, alpha).expect("same size"))
}

/// `cv::convertTo` with scale `alpha` and offset `beta`, by `oxipix`.
#[wasm_bindgen]
pub fn contrast_brightness_oxipix(
    pixels: &[u8],
    width: u32,
    height: u32,
    alpha: f32,
    beta: f32,
) -> Vec<u8> {
    rgba(basic_linear_transform::linear_transform(
        &rgb(pixels, width, height),
        alpha,
        beta,
    ))
}

/// Same `kind` and `amount` as `smooth`: 0 box, 1 Gaussian, 3 bilateral, anything else median.
#[wasm_bindgen]
pub fn smooth_oxipix(pixels: &[u8], width: u32, height: u32, kind: u32, amount: f32) -> Vec<u8> {
    let image = rgb(pixels, width, height);
    let radius = amount.round() as u32;
    rgba(match kind {
        0 => smoothing::box_blur(&image, radius),
        1 => smoothing::gaussian(&image, amount),
        3 => smoothing::bilateral(&image, radius, BILATERAL_SIGMA_COLOR),
        _ => smoothing::median(&image, radius),
    })
}

/// Canny edges with hysteresis thresholds `low` and `high`, as `edges` but by oxipix.
#[wasm_bindgen]
pub fn edges_oxipix(pixels: &[u8], width: u32, height: u32, low: f32, high: f32) -> Vec<u8> {
    rgba(canny::detect_edges(&gray(pixels, width, height), low, high))
}

/// Circles of radius `min_radius` to `max_radius` that at least `votes` Canny edge points lie on, drawn as red rings.
#[wasm_bindgen]
pub fn circles_oxipix(
    pixels: &[u8],
    width: u32,
    height: u32,
    min_radius: f32,
    max_radius: f32,
    votes: u32,
) -> Vec<u8> {
    let grey = gray(pixels, width, height);
    let found = hough_circles::circles(&grey, min_radius, max_radius, votes);
    rgba(draw_circles(&grey, &found))
}

/// As `morphology`, by `oxipix` with its Otsu mask.
#[wasm_bindgen]
pub fn morphology_oxipix(px: &[u8], w: u32, h: u32, kind: u32, radius: u32) -> Vec<u8> {
    morph_op(px, w, h, kind, radius, erosion::OPS)
}

/// As `distance_map`, by `oxipix`.
#[wasm_bindgen]
pub fn distance_map_oxipix(pixels: &[u8], width: u32, height: u32, kind: u32) -> Vec<u8> {
    let mask = distance::coin_mask(&gray(pixels, width, height));
    rgba(distance::normalized(&mask, kind))
}

/// As `morph_hats`, by oxipix.
#[wasm_bindgen]
pub fn hats_oxipix(pixels: &[u8], width: u32, height: u32, kind: u32, radius: u32) -> Vec<u8> {
    let grey = gray(pixels, width, height);
    rgba(hat(&morphology::OPS, kind, &grey, radius.min(255) as u8))
}

/// As `sobel_gradient`, by `oxipix`.
#[wasm_bindgen]
pub fn sobel_oxipix(px: &[u8], w: u32, h: u32, kind: u32) -> Vec<u8> {
    sobel_op(px, w, h, kind, sobel::OPS)
}

/// As `equalize_histogram`, by `oxipix`.
#[wasm_bindgen]
pub fn equalize_oxipix(pixels: &[u8], width: u32, height: u32) -> Vec<u8> {
    rgba(equalize::equalize(&gray(pixels, width, height)))
}

/// As `filter_2d`, by `oxipix`.
#[wasm_bindgen]
pub fn filter_2d_oxipix(pixels: &[u8], width: u32, height: u32, kind: u32, size: u32) -> Vec<u8> {
    rgba(filter2d::filter_2d(&rgb(pixels, width, height), kind, size))
}

/// As `pyramid`, by `oxipix` (`pyr_down`, and `pyr_up` when `back` is non-zero).
#[wasm_bindgen]
pub fn pyramid_oxipix(pixels: &[u8], width: u32, height: u32, levels: u32, back: u32) -> Vec<u8> {
    let result = pyramids::pyramid(&rgb(pixels, width, height), levels, back != 0);
    rgba(on_canvas(width, height, &result))
}

/// As `rotate_scale`, by `oxipix`.
#[wasm_bindgen]
pub fn rotate_scale_oxipix(px: &[u8], w: u32, h: u32, degrees: f32, scale: f32) -> Vec<u8> {
    rgba(warp_affine::rotate_scale(&rgb(px, w, h), degrees, scale))
}

/// As `colour_range`, by `oxipix`.
#[wasm_bindgen]
pub fn colour_range_oxipix(
    px: &[u8],
    w: u32,
    h: u32,
    lo: f32,
    hi: f32,
    sat: f32,
    val: f32,
) -> Vec<u8> {
    rgba(in_range::select(&rgb(px, w, h), lo, hi, sat, val))
}

/// As `laplace`, by oxipix.
#[wasm_bindgen]
pub fn laplace_oxipix(pixels: &[u8], width: u32, height: u32, sigma: f32) -> Vec<u8> {
    rgba(laplacian::laplacian(&gray(pixels, width, height), sigma))
}

/// As `lines`, by oxipix. `suppression` 0 keeps OpenCV's raw 4-neighbour peaks; >0 suppresses lines
/// within `suppression` pixels and degrees.
#[wasm_bindgen]
pub fn lines_oxipix(
    pixels: &[u8],
    width: u32,
    height: u32,
    votes: u32,
    suppression: u32,
) -> Vec<u8> {
    let grey = gray(pixels, width, height);
    rgba(draw_lines(
        &grey,
        &hough_lines::lines_with(&grey, votes, suppression),
    ))
}

/// As `outlines`, traced by oxipix (Moore neighbour, then Ramer-Douglas-Peucker).
#[wasm_bindgen]
pub fn outlines_oxipix(
    pixels: &[u8],
    width: u32,
    height: u32,
    level: u32,
    epsilon: f32,
) -> Vec<u8> {
    outlined(pixels, width, height, level, |mask| {
        contours::outlines(mask, epsilon)
    })
}

/// As `unwarp`, by oxipix.
#[wasm_bindgen]
pub fn unwarp_oxipix(pixels: &[u8], width: u32, height: u32, shrink: f32) -> Vec<u8> {
    straightened(pixels, width, height, shrink, homography::unwarp)
}

/// As `binarize`, using `oxipix::vectorize::otsu_threshold` for Otsu mode (kind 5) and
/// `oxipix::imgproc::threshold::adaptive_threshold` for adaptive mean (kind 6).
#[wasm_bindgen]
pub fn binarize_oxipix(pixels: &[u8], width: u32, height: u32, kind: u32, level: u32) -> Vec<u8> {
    let grey = gray(pixels, width, height);
    if kind == 6 {
        let radius = (level / 8).clamp(1, 31);
        return rgba(threshold::adaptive(&grey, radius));
    }
    let chosen = (kind < 5).then_some(level.min(255) as u8);
    let mode = if kind < 5 {
        threshold::Mode::from_index(kind)
    } else {
        threshold::Mode::Binary
    };
    rgba(threshold::binarize(&grey, chosen, mode))
}

/// `oxipix` FAST-9 corners, or ORB keypoints (`cv::ORB`: oriented, over a scale pyramid).
fn fast_or_orb(input: &GrayImage, algo: FeatureAlgorithm, t: u8, max: usize) -> Vec<(f32, f32)> {
    algo.run(input, t, max, fast::keypoints, orb::points)
}

/// As `features_detect`, by `oxipix`: `algo` 0 = FAST-9, 1 = ORB.
#[wasm_bindgen]
pub fn features_detect_oxipix(px: &[u8], w: u32, h: u32, algo: u32, t: u32, max: u32) -> Vec<u8> {
    marked(px, w, h, algo, t, max, fast_or_orb)
}

fn select_matcher(algo: u32) -> (&'static str, cvg_snippets::vis::Matcher) {
    match algo {
        0 => ("oxipix FAST+BRIEF", brief_match::match_two),
        _ => ("oxipix ORB", orb_match::match_two),
    }
}

crate::feature_match_exports!(
    select = select_matcher,
    shifted = match_features_oxipix,
    pair = match_pair_oxipix,
    readout = match_features_readout_oxipix,
    turned = match_turned_oxipix,
    turned_readout = match_turned_readout_oxipix,
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{SIDE, assert_picture, pixels};
    use rstest::rstest;

    #[test]
    fn both_functions_keep_the_size() {
        assert_picture(&outlines_oxipix(&pixels(), SIDE, SIDE, 100, 2.0));
        assert_picture(&unwarp_oxipix(&pixels(), SIDE, SIDE, 0.1));
    }

    #[rstest]
    #[case(0, 100)]
    #[case(1, 100)]
    #[case(2, 100)]
    #[case(3, 100)]
    #[case(4, 100)]
    #[case(5, 0)]
    #[case(6, 100)]
    fn binarize_oxipix_keeps_the_size(#[case] kind: u32, #[case] level: u32) {
        assert_picture(&binarize_oxipix(&pixels(), SIDE, SIDE, kind, level));
    }

    #[rstest]
    #[case(0, 2.0)]
    #[case(1, 1.5)]
    #[case(2, 2.0)]
    #[case(3, 2.0)]
    fn smoothing_keeps_the_size(#[case] kind: u32, #[case] amount: f32) {
        assert_picture(&smooth_oxipix(&pixels(), SIDE, SIDE, kind, amount));
    }

    #[test]
    fn blend_and_imgproc_alternatives_run() {
        assert_picture(&blend_oxipix(&pixels(), &pixels(), SIDE, SIDE, 0.5));
        assert_picture(&contrast_brightness_oxipix(
            &pixels(),
            SIDE,
            SIDE,
            1.3,
            40.0,
        ));
        assert_picture(&lines_oxipix(&pixels(), SIDE, SIDE, 10, 0));
        assert_picture(&lines_oxipix(&pixels(), SIDE, SIDE, 10, 8));
        assert_picture(&laplace_oxipix(&pixels(), SIDE, SIDE, 1.0));
        assert_picture(&hats_oxipix(&pixels(), SIDE, SIDE, 2, 1));
        assert_picture(&circles_oxipix(&pixels(), SIDE, SIDE, 4.0, 8.0, 10));
        assert_picture(&edges_oxipix(&pixels(), SIDE, SIDE, 50.0, 150.0));
        assert_picture(&equalize_oxipix(&pixels(), SIDE, SIDE));
        assert_picture(&rotate_scale_oxipix(&pixels(), SIDE, SIDE, 30.0, 0.6));
        assert_picture(&colour_range_oxipix(
            &pixels(),
            SIDE,
            SIDE,
            345.0,
            15.0,
            0.5,
            0.4,
        ));
    }

    #[rstest]
    #[case(0)]
    #[case(1)]
    #[case(2)]
    fn mode_variants_keep_the_size(#[case] kind: u32) {
        assert_picture(&morphology_oxipix(&pixels(), SIDE, SIDE, kind, 2));
        assert_picture(&distance_map_oxipix(&pixels(), SIDE, SIDE, kind));
        assert_picture(&sobel_oxipix(&pixels(), SIDE, SIDE, kind));
        assert_picture(&filter_2d_oxipix(&pixels(), SIDE, SIDE, kind, 4));
        assert_picture(&pyramid_oxipix(&pixels(), SIDE, SIDE, kind, 0));
        assert_picture(&pyramid_oxipix(&pixels(), SIDE, SIDE, kind, 1));
    }

    #[test]
    fn sobel_blend_variant_keeps_the_size() {
        assert_picture(&sobel_oxipix(&pixels(), SIDE, SIDE, 3));
    }

    #[rstest]
    #[case(0, "oxipix FAST+BRIEF")]
    #[case(1, "oxipix ORB")]
    fn feature_alternatives_keep_the_size(#[case] algo: u32, #[case] label: &str) {
        assert_picture(&features_detect_oxipix(&pixels(), SIDE, SIDE, algo, 20, 50));
        assert_picture(&match_features_oxipix(
            &pixels(),
            SIDE,
            SIDE,
            algo,
            2,
            2,
            32,
        ));
        assert_picture(&match_pair_oxipix(
            &pixels(),
            &pixels(),
            SIDE,
            SIDE,
            algo,
            32,
        ));
        let readout = match_features_readout_oxipix(&pixels(), SIDE, SIDE, algo, 2, 2, 32);
        assert_eq!(readout, format!("{label}: no matches"));
    }

    #[rstest]
    #[case(0, "oxipix FAST+BRIEF")]
    #[case(1, "oxipix ORB")]
    fn matcher_runs_on_a_turned_view(#[case] algo: u32, #[case] label: &str) {
        crate::testing::assert_turned(
            match_turned_oxipix,
            match_turned_readout_oxipix,
            algo,
            label,
        );
    }
}
