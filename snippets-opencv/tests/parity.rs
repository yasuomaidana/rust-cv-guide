//! Each `opencv` crate example must agree with its pure-Rust twin on the guide's photographs.
//!
//! These tests need a native OpenCV, so they run only in this standalone crate (`cargo test` here).

#![allow(dead_code)]

#[path = "../../snippets/examples/core/adding_images.rs"]
mod rust_adding;
#[path = "../../snippets/examples/imgproc_edges/canny.rs"]
mod rust_canny;
#[path = "../../snippets/examples/imgproc_color/equalize.rs"]
mod rust_equalize;
#[path = "../../snippets/examples/imgproc_morph/erosion.rs"]
mod rust_erosion;
#[path = "../../snippets/examples/imgproc_filters/laplace.rs"]
mod rust_laplace;
#[path = "../../snippets/examples/core/basic_linear_transform.rs"]
mod rust_linear;
#[path = "../../snippets/examples/imgproc_geom/pyramids.rs"]
mod rust_pyramids;
#[path = "../../snippets/examples/imgproc_filters/smoothing.rs"]
mod rust_smoothing;
#[path = "../../snippets/examples/imgproc_filters/sobel.rs"]
mod rust_sobel;
#[path = "../../snippets/examples/imgproc_geom/template_matching.rs"]
mod rust_template;
#[path = "../../snippets/examples/imgproc_color/threshold.rs"]
mod rust_threshold;
#[path = "../../snippets/examples/imgproc_geom/warp_affine.rs"]
mod rust_warp;

#[path = "../../snippets/examples/opencv_core/adding_images.rs"]
mod ocv_adding;
#[path = "../../snippets/examples/opencv_filters/canny.rs"]
mod ocv_canny;
#[path = "../../snippets/examples/opencv_color/equalize.rs"]
mod ocv_equalize;
#[path = "../../snippets/examples/opencv_morph/erosion.rs"]
mod ocv_erosion;
#[path = "../../snippets/examples/opencv_filters/laplace.rs"]
mod ocv_laplace;
#[path = "../../snippets/examples/opencv_core/basic_linear_transform.rs"]
mod ocv_linear;
#[path = "../../snippets/examples/opencv_geom/pyramids.rs"]
mod ocv_pyramids;
#[path = "../../snippets/examples/opencv_filters/smoothing.rs"]
mod ocv_smoothing;
#[path = "../../snippets/examples/opencv_filters/sobel.rs"]
mod ocv_sobel;
#[path = "../../snippets/examples/opencv_geom/template_matching.rs"]
mod ocv_template;
#[path = "../../snippets/examples/opencv_color/threshold.rs"]
mod ocv_threshold;
#[path = "../../snippets/examples/opencv_geom/warp_affine.rs"]
mod ocv_warp;

#[path = "../../snippets/examples/opencv_features/brief_match.rs"]
mod ocv_brief;
#[path = "../../snippets/examples/opencv_edges/contours.rs"]
mod ocv_contours;
#[path = "../../snippets/examples/opencv_morph/distance.rs"]
mod ocv_distance;
#[path = "../../snippets/examples/opencv_features/fast.rs"]
mod ocv_fast;
#[path = "../../snippets/examples/opencv_filters/filter2d.rs"]
mod ocv_filter2d;
#[path = "../../snippets/examples/opencv_morph/hats.rs"]
mod ocv_hats;
#[path = "../../snippets/examples/opencv_geom/homography.rs"]
mod ocv_homography;
#[path = "../../snippets/examples/opencv_edges/hough_circle.rs"]
mod ocv_hough_circle;
#[path = "../../snippets/examples/opencv_edges/hough_lines.rs"]
mod ocv_hough_lines;
#[path = "../../snippets/examples/opencv_color/in_range.rs"]
mod ocv_in_range;
#[path = "../../snippets/examples/opencv_app/quality.rs"]
mod ocv_quality;
#[path = "../../snippets/examples/oxipix/hough_circles.rs"]
mod oxi_hough_circle;
#[path = "../../snippets/examples/features/brief_match.rs"]
mod rust_brief;
#[path = "../../snippets/examples/imgproc_edges/contours.rs"]
mod rust_contours;
#[path = "../../snippets/examples/imgproc_morph/distance.rs"]
mod rust_distance;
#[path = "../../snippets/examples/features/fast.rs"]
mod rust_fast;
#[path = "../../snippets/examples/imgproc_filters/filter2d.rs"]
mod rust_filter2d;
#[path = "../../snippets/examples/imgproc_morph/hats.rs"]
mod rust_hats;
#[path = "../../snippets/examples/features/homography.rs"]
mod rust_homography;
#[path = "../../snippets/examples/imgproc_edges/hough_lines.rs"]
mod rust_hough_lines;
#[path = "../../snippets/examples/imgproc_color/in_range.rs"]
mod rust_in_range;
#[path = "../../snippets/examples/app/psnr.rs"]
mod rust_quality;

use cvg_snippets::common::{gray_sample, ink_mask, invoice_quad, sample};
use image::{GrayImage, RgbImage};
use imageproc::contrast::ThresholdType;
use imageproc::template_matching::MatchTemplateMethod;

/// Mean absolute difference between two pictures of the same size (grey levels).
fn mad(a: &[u8], b: &[u8]) -> f64 {
    assert_eq!(a.len(), b.len(), "the pictures must have the same size");
    a.iter()
        .zip(b)
        .map(|(x, y)| f64::from(x.abs_diff(*y)))
        .sum::<f64>()
        / a.len() as f64
}

/// Pearson correlation of two pictures of the same size.
fn correlation(a: &[u8], b: &[u8]) -> f64 {
    let n = a.len() as f64;
    let (ma, mb) = (
        a.iter().map(|v| f64::from(*v)).sum::<f64>() / n,
        b.iter().map(|v| f64::from(*v)).sum::<f64>() / n,
    );
    let (mut cov, mut va, mut vb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        let (dx, dy) = (f64::from(*x) - ma, f64::from(*y) - mb);
        (cov, va, vb) = (cov + dx * dy, va + dx * dx, vb + dy * dy);
    }
    cov / (va * vb).sqrt()
}

fn rgb_mad(a: &RgbImage, b: &RgbImage) -> f64 {
    assert_eq!(a.dimensions(), b.dimensions());
    mad(a.as_raw(), b.as_raw())
}

fn grey_mad(a: &GrayImage, b: &GrayImage) -> f64 {
    assert_eq!(a.dimensions(), b.dimensions());
    mad(a.as_raw(), b.as_raw())
}

#[test]
fn smoothing_agrees() {
    let photo = sample("chelsea.png");
    assert!(
        rgb_mad(
            &rust_smoothing::box_blur(&photo, 2),
            &ocv_smoothing::box_blur(&photo, 2)
        ) < 1.0
    );
    assert!(
        rgb_mad(
            &rust_smoothing::gaussian(&photo, 1.1),
            &ocv_smoothing::gaussian(&photo, 1.1)
        ) < 2.0
    );
    assert!(
        rgb_mad(
            &rust_smoothing::median(&photo, 2),
            &ocv_smoothing::median(&photo, 2)
        ) < 1.0
    );
    assert!(
        rgb_mad(
            &rust_smoothing::bilateral(&photo, 2, 30.0),
            &ocv_smoothing::bilateral(&photo, 2, 30.0)
        ) < 6.0
    );
}

#[test]
fn canny_finds_a_similar_number_of_edges() {
    let photo = gray_sample("building.jpg");
    let count = |image: &GrayImage| image.iter().filter(|v| **v > 0).count() as f64;
    let ratio = count(&ocv_canny::detect_edges(&photo, 50.0, 150.0))
        / count(&rust_canny::detect_edges(&photo, 50.0, 150.0));
    assert!((0.7..1.4).contains(&ratio), "edge count ratio {ratio}");
}

#[test]
fn derivatives_agree() {
    let photo = gray_sample("building.jpg");
    assert!(grey_mad(&rust_sobel::grad_x(&photo), &ocv_sobel::grad_x(&photo)) < 3.0);
    // Both scale by the single strongest response, so absolute levels depend on one pixel; compare the shape.
    let (rust, ocv) = (
        rust_laplace::laplacian(&photo, 1.0),
        ocv_laplace::laplacian(&photo, 1.0),
    );
    let similarity = correlation(rust.as_raw(), ocv.as_raw());
    assert!(similarity > 0.97, "laplacian correlation {similarity}");
}

#[test]
fn geometry_agrees() {
    let photo = sample("astronaut.png");
    assert!(
        rgb_mad(
            &rust_warp::rotate_scale(&photo, 30.0, 0.6),
            &ocv_warp::rotate_scale(&photo, 30.0, 0.6)
        ) < 8.0
    );
    let chelsea = sample("chelsea.png");
    assert!(
        rgb_mad(
            &rust_pyramids::pyramid(&chelsea, 3, false),
            &ocv_pyramids::pyramid(&chelsea, 3, false)
        ) < 3.0
    );
}

#[test]
fn template_matching_finds_the_same_place() {
    let photo = gray_sample("chelsea.png");
    let patch = image::imageops::crop_imm(&photo, 100, 80, 40, 40).to_image();
    let theirs = rust_template::best_match(&photo, &patch, MatchTemplateMethod::SumOfSquaredErrors);
    assert_eq!(ocv_template::best_match(&photo, &patch), theirs);
    assert_eq!(theirs, (100, 80));
}

#[test]
fn colour_and_core_operations_agree() {
    let coins = gray_sample("coins.png");
    let differing = |a: &GrayImage, b: &GrayImage| {
        a.iter().zip(b.iter()).filter(|(x, y)| x != y).count() as f64 / a.as_raw().len() as f64
    };
    let (mine, theirs) = (
        ocv_threshold::binarize(&coins, None),
        rust_threshold::binarize(&coins, None, ThresholdType::Binary),
    );
    assert!(differing(&mine, &theirs) < 0.01);
    let building = gray_sample("building.jpg");
    assert!(
        grey_mad(
            &rust_equalize::equalize(&building),
            &ocv_equalize::equalize(&building)
        ) < 3.0
    );
    let (a, b) = (sample("LinuxLogo.jpg"), sample("WindowsLogo.jpg"));
    let (ours, theirs) = (
        ocv_adding::add_weighted(&a, &b, 0.5, 0.5).unwrap(),
        rust_adding::add_weighted(&a, &b, 0.5, 0.5).unwrap(),
    );
    assert!(rgb_mad(&ours, &theirs) < 1.1);
    let coffee = sample("coffee.png");
    assert!(
        rgb_mad(
            &rust_linear::linear_transform(&coffee, 1.3, 40.0),
            &ocv_linear::linear_transform(&coffee, 1.3, 40.0)
        ) < 1.1
    );
    let mask = rust_threshold::binarize(&coins, None, ThresholdType::Binary);
    assert!(
        differing(
            &rust_erosion::shrink(&mask, 2),
            &ocv_erosion::shrink(&mask, 2)
        ) < 0.01
    );
}

#[test]
fn quality_metrics_agree() {
    let photo = gray_sample("building.jpg");
    let blurred = rust_quality::degrade(&photo, 2.0);
    let psnr = |f: fn(&GrayImage, &GrayImage) -> f64| f(&photo, &blurred);
    assert!((psnr(ocv_quality::psnr) - psnr(rust_quality::psnr)).abs() < 0.01);
    assert!((psnr(ocv_quality::ssim) - psnr(rust_quality::ssim)).abs() < 0.01);
    assert_eq!(ocv_quality::psnr(&photo, &photo), 100.0);
}

#[rstest::rstest]
#[case::red(345.0, 15.0)]
#[case::green(90.0, 150.0)]
fn colour_ranges_agree(#[case] low: f32, #[case] high: f32) {
    let photo = sample("WindowsLogo.jpg");
    let count = |mask: GrayImage| mask.iter().filter(|v| **v > 0).count() as f64;
    let theirs = rust_in_range::Range {
        low,
        high,
        saturation: 0.5,
        value: 0.4,
    };
    let ours = ocv_in_range::Range {
        low,
        high,
        saturation: 0.5,
        value: 0.4,
    };
    let (a, b) = (
        count(rust_in_range::in_range(&photo, theirs)),
        count(ocv_in_range::in_range(&photo, ours)),
    );
    assert!((a - b).abs() / a < 0.05, "{a} vs {b}");
}

#[test]
fn morphology_figures_agree() {
    let (ours, theirs) = (ocv_hats::figures(), rust_hats::figures());
    for ((name, a), (_, b)) in ours.iter().zip(&theirs) {
        let gap = grey_mad(&a.to_luma8(), &b.to_luma8());
        assert!(gap < 1.0, "{name}: {gap}");
    }
}

#[rstest::rstest]
#[case::city_block(0, 0.01)]
#[case::chamfer(1, 0.1)]
#[case::chessboard(2, 0.01)]
fn distances_agree(#[case] kind: u32, #[case] tolerance: f32) {
    let mask = rust_distance::coin_mask(&gray_sample("coins.png"));
    let (ours, theirs) = (
        ocv_distance::peak(&mask, kind),
        rust_distance::peak(&mask, kind),
    );
    assert!(
        (ours - theirs).abs() / theirs < tolerance,
        "{ours} vs {theirs}"
    );
}

#[test]
fn contours_describe_the_same_shapes() {
    let mask = ink_mask(&gray_sample("invoice.png"), 128);
    let (ours, theirs) = (
        ocv_contours::outlines(&mask, 2.0),
        rust_contours::outlines(&mask, 2.0),
    );
    let ratio = ours.len() as f64 / theirs.len() as f64;
    assert!(
        (0.9..1.1).contains(&ratio),
        "{} vs {}",
        ours.len(),
        theirs.len()
    );
}

#[test]
fn filters_and_warps_agree() {
    let photo = sample("chelsea.png");
    assert!(
        rgb_mad(
            &ocv_filter2d::box_filter(&photo, 5),
            &rust_filter2d::filter_2d(&photo, rust_filter2d::Preset::Box(5))
        ) < 1.0
    );
    assert!(
        rgb_mad(
            &ocv_filter2d::filter_2d(&photo, &ocv_filter2d::SHARPEN, 3),
            &rust_filter2d::filter_2d(&photo, rust_filter2d::Preset::Sharpen)
        ) < 1.0
    );
    let invoice = sample("invoice_photo.png");
    let quad = invoice_quad(invoice.width(), invoice.height(), 0.0);
    assert!(
        rgb_mad(
            &ocv_homography::unwarp(&invoice, &quad),
            &rust_homography::unwarp(&invoice, &quad)
        ) < 4.0
    );
}

#[test]
fn hough_transforms_find_similar_shapes() {
    let building = gray_sample("building.jpg");
    let lines = ocv_hough_lines::lines(&building, 150).len() as f64;
    let reference = rust_hough_lines::lines_with(&building, 150, 1).len() as f64;
    assert!(
        (0.5..2.0).contains(&(lines / reference)),
        "{lines} vs {reference}"
    );
    let coins = gray_sample("coins.png");
    let ours = ocv_hough_circle::circles(&coins, 15.0, 40.0, 25).len() as f64;
    let theirs = oxi_hough_circle::circles(&coins, 15.0, 40.0, 25).len() as f64;
    assert!((0.7..1.4).contains(&(ours / theirs)), "{ours} vs {theirs}");
}

#[test]
fn feature_detectors_and_matchers_agree() {
    let photo = gray_sample("building.jpg");
    let count = |keypoints: Vec<(f32, f32)>| keypoints.len() as f64;
    let ours = count(ocv_fast::keypoints(&photo, 20, usize::MAX));
    let theirs = count(rust_fast::keypoints(&photo, 20, usize::MAX));
    assert!((0.7..1.4).contains(&(ours / theirs)), "{ours} vs {theirs}");
    assert_eq!(ocv_fast::orb_keypoints(&photo, 20, 100).len(), 100);
    assert_eq!(ocv_fast::keypoints(&photo, 20, 50).len(), 50);
    let shifted =
        image::imageops::crop_imm(&photo, 12, 7, photo.width() - 12, photo.height() - 7).to_image();
    let (shift, _) = ocv_brief::match_two(&photo, &shifted, 20, 250, 32);
    let (theirs, _) = rust_brief::match_two(&photo, &shifted, 20, 250, 32);
    assert_eq!(shift.map(|(s, _)| s), theirs.map(|(s, _)| s));
}
