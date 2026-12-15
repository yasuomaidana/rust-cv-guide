//! Same-pixel parity of the `oxipix` 0.2.0 kernels the harness times against OpenCV: both libraries get the very
//! same decoded picture (through the `opencv` crate), so a difference between the JPEG decoders of `bench.cpp`
//! (OpenCV's `imread`) and of the Rust side (`image`) can neither hide a gap nor cause one.

use crate::spec::Assets;
use cvg_opencv::{gray_mat, mat_gray, mat_rgb, rgb_mat};
use image::{GrayImage, RgbImage};
use opencv::core::{KeyPoint, Mat, Point, Vector};
use opencv::prelude::*;
use opencv::{features as opencv_features, geometry, imgproc};
use oxipix::imgproc::{contours, features, pyramid};
use rstest::rstest;
use std::sync::OnceLock;

fn assets() -> &'static Assets {
    static ASSETS: OnceLock<Assets> = OnceLock::new();
    ASSETS.get_or_init(Assets::load)
}

/// OpenCV `RETR_LIST` borders of `mask` and how many keep three or more vertices after `approxPolyDP(2, closed)`.
fn opencv_outlines(mask: &GrayImage) -> (usize, usize) {
    let image = gray_mat(mask).expect("mask to Mat");
    let mut found = Vector::<Vector<Point>>::new();
    imgproc::find_contours_def(
        &image,
        &mut found,
        imgproc::RETR_LIST,
        imgproc::CHAIN_APPROX_SIMPLE,
    )
    .expect("findContours");
    let kept = found
        .iter()
        .filter(|c| {
            let mut poly = Vector::<Point>::new();
            geometry::approx_poly_dp(&c, &mut poly, 2.0, true).expect("approxPolyDP");
            poly.len() >= 3
        })
        .count();
    (found.len(), kept)
}

#[test]
fn find_contours_matches_opencv_on_the_same_mask() {
    let mask = &assets().invoice_mask;
    let (borders, kept) = opencv_outlines(mask);
    let ours = contours::find_contours(mask, contours::Retrieval::Tree);
    assert_eq!(ours.len(), borders, "borders (outer + holes)");
    assert_eq!(crate::oxi::outlines(mask).len(), kept, "outlines kept");
}

/// `cv::pyrDown` or `cv::pyrUp` with the default arguments, through the `opencv` crate.
fn opencv_pyr(input: &Mat, up: bool) -> Mat {
    let mut out = Mat::default();
    if up {
        imgproc::pyr_up_def(input, &mut out).expect("pyrUp");
    } else {
        imgproc::pyr_down_def(input, &mut out).expect("pyrDown");
    }
    out
}

/// How one picture type crosses into OpenCV and back, and the `oxipix` pyramid steps `[down, up]` for it.
struct PyramidKind<I> {
    to_mat: fn(&I) -> opencv::Result<Mat>,
    from_mat: fn(&Mat) -> opencv::Result<I>,
    steps: [fn(&I) -> I; 2],
}

/// Asserts that one `oxipix` pyramid step on `picture` equals OpenCV's, pixel for pixel.
fn assert_pyramid_step<I: PartialEq + std::fmt::Debug>(
    picture: &I,
    up: bool,
    kind: PyramidKind<I>,
) {
    let theirs = (kind.from_mat)(&opencv_pyr(&(kind.to_mat)(picture).expect("to Mat"), up));
    assert_eq!(
        (kind.steps[usize::from(up)])(picture),
        theirs.expect("from Mat")
    );
}

#[rstest]
fn pyramids_are_bit_exact(#[values(false, true)] up: bool, #[values(false, true)] colour: bool) {
    if colour {
        let kind = PyramidKind::<RgbImage> {
            to_mat: rgb_mat,
            from_mat: mat_rgb,
            steps: [pyramid::pyr_down, pyramid::pyr_up],
        };
        assert_pyramid_step(&assets().chelsea, up, kind);
    } else {
        let kind = PyramidKind::<GrayImage> {
            to_mat: gray_mat,
            from_mat: mat_gray,
            steps: [pyramid::pyr_down, pyramid::pyr_up],
        };
        assert_pyramid_step(&assets().building, up, kind);
    }
}

#[rstest]
#[case(20)]
#[case(30)]
fn fast_matches_opencv_corner_for_corner(#[case] threshold: u8) {
    let picture = &assets().building;
    let mut keypoints = Vector::<KeyPoint>::new();
    opencv_features::fast_with_type(
        &gray_mat(picture).expect("to Mat"),
        &mut keypoints,
        i32::from(threshold),
        true,
        opencv_features::FastFeatureDetector_DetectorType::TYPE_9_16,
    )
    .expect("FAST");
    let mut theirs: Vec<(u32, u32, u32)> = keypoints
        .iter()
        .map(|k| (k.pt().x as u32, k.pt().y as u32, k.response() as u32))
        .collect();
    let mut ours: Vec<(u32, u32, u32)> = features::fast(picture, threshold, true)
        .iter()
        .map(|c| (c.x, c.y, c.score))
        .collect();
    theirs.sort_unstable();
    ours.sort_unstable();
    assert_eq!(ours, theirs);
}
