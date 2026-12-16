//! Benchmark specs for core, app, features, color, and morphology tutorials.

use crate::spec::{Assets, BenchSpec};
use crate::{
    adding_images, basic_linear_transform, bench_spec, brief_match, contours, distance, equalize,
    erosion, fast, hats, homography, in_range, op_closures, psnr, threshold,
};
use cvg_snippets::common::FeatureAlgorithm;
use imageproc::contrast::ThresholdType;

/// The work of the `feature_detection_orb` row as OpenCV (`cv::ORB::create(250)->detectAndCompute`) and `oxipix`
/// (`orb::orb_detect_and_compute` with `oxi::orb_params`) do it. `imageproc` has no ORB: its column is the lighter
/// single-level `oriented_fast` (threshold 30, no pyramid, no descriptors), which the row's `warning_note` says.
pub const ORB_OPERATION: &str =
    "ORB detectAndCompute (250 features, 8 levels, scale 1.2, FAST t=20, 31x31 patch)";

fn feature_spec<'a>(
    a: &'a Assets,
    id: &'static str,
    op: &'static str,
    iters: usize,
    alg: FeatureAlgorithm,
    (max, ticket): (usize, Option<&'static str>),
) -> BenchSpec<'a> {
    bench_spec!(
        id,
        "tutorial_feature_detection",
        "features",
        op,
        "868x600 grey",
        iters,
        ticket,
        op_closures!(fast::detect(&a.building, alg, 30, max))
    )
}

/// Builds benchmark specifications for core, app, features, color, and morph tutorials.
pub fn collect(a: &Assets) -> Vec<BenchSpec<'_>> {
    vec![
        bench_spec!(
            "adding_images",
            "tutorial_adding_images",
            "core",
            "addWeighted (0.5 / 0.5)",
            "320x240 RGB",
            30,
            None,
            op_closures!(adding_images::add_weighted(
                &a.linux_logo,
                &a.win_logo,
                0.5,
                0.5
            ))
        ),
        bench_spec!(
            "basic_linear_transform",
            "tutorial_basic_linear_transform",
            "core",
            "Contrast + brightness (a=1.3, b=40)",
            "600x400 RGB",
            30,
            Some("OXI-88"),
            op_closures!(basic_linear_transform::linear_transform(
                &a.coffee, 1.3, 40.0
            ))
        ),
        bench_spec!(
            "psnr",
            "tutorial_video_input_psnr_ssim",
            "app",
            "PSNR",
            "640x480 grey",
            30,
            None,
            op_closures!(psnr::psnr(&a.building, &a.building_blur))
        ),
        bench_spec!(
            "ssim",
            "tutorial_video_input_psnr_ssim",
            "app",
            "SSIM (11x11 Gaussian)",
            "640x480 grey",
            15,
            None,
            op_closures!(psnr::ssim(&a.building, &a.building_blur))
        ),
        feature_spec(
            a,
            "feature_detection_fast",
            "FAST-9 corners (t=30, 3x3 non-max suppression, uncapped)",
            20,
            FeatureAlgorithm::Fast,
            (usize::MAX, None),
        ),
        feature_spec(
            a,
            "feature_detection_orb",
            ORB_OPERATION,
            10,
            FeatureAlgorithm::Orb,
            (250, None),
        ),
        bench_spec!(
            "feature_description",
            "tutorial_feature_description",
            "features",
            "FAST + BRIEF matching (t=20, 250 kp, up to 32 bits)",
            "868x600 vs 856x593 grey",
            10,
            None,
            op_closures!(brief_match::match_two(
                &a.building,
                &a.building_shift,
                20,
                250,
                32
            ))
        ),
        bench_spec!(
            "homography",
            "tutorial_homography",
            "features",
            "Perspective unwarp (4-point quad)",
            "640x480 RGB",
            20,
            None,
            op_closures!(homography::unwarp(&a.invoice_photo, &a.quad))
        ),
        bench_spec!(
            "threshold",
            "tutorial_threshold",
            "imgproc",
            "Otsu binary threshold",
            "384x303 grey",
            30,
            Some("OXI-89"),
            op_closures!(threshold::binarize(&a.coins, None, ThresholdType::Binary))
        ),
        bench_spec!(
            "threshold_inRange",
            "tutorial_threshold_inRange",
            "imgproc",
            "HSV red range mask",
            "320x240 RGB",
            30,
            Some("OXI-90"),
            op_closures!(in_range::in_range(&a.win_logo, in_range::RED))
        ),
        bench_spec!(
            "equalize",
            "tutorial_histogram_equalization",
            "imgproc",
            "Histogram equalisation",
            "640x480 grey",
            30,
            None,
            op_closures!(equalize::equalize(&a.building))
        ),
        bench_spec!(
            "erosion",
            "tutorial_erosion_dilatation",
            "imgproc",
            "Erode (5x5 square, r=2)",
            "384x303 grey",
            20,
            None,
            op_closures!(erosion::shrink(&a.coins_mask, 2))
        ),
        bench_spec!(
            "opening_closing_hats",
            "tutorial_opening_closing_hats",
            "imgproc",
            "Top-hat morphology (7x7, r=3)",
            "384x303 grey",
            15,
            None,
            op_closures!(hats::top_hat(&a.coins, 3))
        ),
        bench_spec!(
            "distance_transform",
            "tutorial_distance_transform",
            "imgproc",
            "Distance transform (L2)",
            "384x303 mask",
            20,
            Some("OXI-91"),
            op_closures!(distance::distances(&a.coins_mask, 1))
        ),
        bench_spec!(
            "find_contours",
            "tutorial_find_contours",
            "imgproc",
            "Find contours + approxPolyDP",
            "560x420 mask",
            15,
            None,
            op_closures!(contours::outlines(&a.invoice_mask, 2.0))
        ),
    ]
}
