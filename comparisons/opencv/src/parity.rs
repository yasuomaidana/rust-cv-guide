//! Same-pixel parity of the `oxipix` 0.2.1 kernels the harness times against OpenCV: both libraries get the very
//! same decoded picture (through the `opencv` crate), so a difference between the JPEG decoders of `bench.cpp`
//! (OpenCV's `imread`) and of the Rust side (`image`) can neither hide a gap nor cause one.

use crate::spec::Assets;
use cvg_opencv::{gray_mat, mat_gray, mat_rgb, rgb_mat};
use image::{GrayImage, RgbImage};
use opencv::core::{self, KeyPoint, Mat, Point, Vector};
use opencv::prelude::*;
use opencv::{features as opencv_features, geometry, imgproc};
use oxipix::imgproc::{contours, features, orb, pyramid};
use rstest::{fixture, rstest};

/// The harness inputs, loaded once for every test.
#[fixture]
#[once]
fn assets() -> Assets {
    Assets::load()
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

#[rstest]
fn find_contours_matches_opencv_on_the_same_mask(assets: &Assets) {
    let mask = &assets.invoice_mask;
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
fn pyramids_are_bit_exact(
    assets: &Assets,
    #[values(false, true)] up: bool,
    #[values(false, true)] colour: bool,
) {
    if colour {
        let kind = PyramidKind::<RgbImage> {
            to_mat: rgb_mat,
            from_mat: mat_rgb,
            steps: [pyramid::pyr_down, pyramid::pyr_up],
        };
        assert_pyramid_step(&assets.chelsea, up, kind);
    } else {
        let kind = PyramidKind::<GrayImage> {
            to_mat: gray_mat,
            from_mat: mat_gray,
            steps: [pyramid::pyr_down, pyramid::pyr_up],
        };
        assert_pyramid_step(&assets.building, up, kind);
    }
}

#[rstest]
#[case(20)]
#[case(30)]
fn fast_matches_opencv_corner_for_corner(assets: &Assets, #[case] threshold: u8) {
    let picture = &assets.building;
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

/// One ORB keypoint as the bits of `x, y, size, angle, response`, its octave, and its descriptor bytes.
type OrbRow = ([u32; 5], u32, Vec<u8>);

/// `cv::ORB::create(n_features)->detectAndCompute` with OpenCV's other defaults, through the `opencv` crate.
fn opencv_orb(picture: &GrayImage, n_features: usize) -> Vec<OrbRow> {
    let p = orb::OrbParams {
        n_features,
        ..crate::oxi::orb_params()
    };
    let mut detector = opencv_features::ORB::create(
        n_features as i32,
        p.scale_factor,
        p.n_levels as i32,
        p.edge_threshold as i32,
        p.first_level as i32,
        i32::from(p.wta_k),
        opencv_features::ORB_ScoreType::HARRIS_SCORE,
        p.patch_size as i32,
        i32::from(p.fast_threshold),
    )
    .expect("ORB::create");
    let (mut keypoints, mut descriptors) = (Vector::<KeyPoint>::new(), Mat::default());
    let image = gray_mat(picture).expect("to Mat");
    detector
        .detect_and_compute_def(&image, &core::no_array(), &mut keypoints, &mut descriptors)
        .expect("detectAndCompute");
    let bytes = descriptors.data_bytes().expect("continuous descriptors");
    keypoints
        .iter()
        .zip(bytes.as_chunks::<32>().0)
        .map(|(k, d)| {
            let fields = [k.pt().x, k.pt().y, k.size(), k.angle(), k.response()];
            (fields.map(f32::to_bits), k.octave() as u32, d.to_vec())
        })
        .collect()
}

/// The same rows from `oxipix`, in its order.
fn oxipix_orb(picture: &GrayImage, n_features: usize) -> Vec<OrbRow> {
    let params = orb::OrbParams {
        n_features,
        ..crate::oxi::orb_params()
    };
    let (keypoints, descriptors) = orb::orb_detect_and_compute(picture, &params).expect("ORB");
    keypoints
        .iter()
        .zip(&descriptors)
        .map(|(k, d)| {
            let fields = [k.x, k.y, k.size, k.angle, k.response];
            let bytes = orb::descriptor_bytes(d).to_vec();
            (fields.map(f32::to_bits), k.octave, bytes)
        })
        .collect()
}

#[rstest]
fn orb_equals_opencv_keypoint_for_keypoint_and_byte_for_byte(
    assets: &Assets,
    #[values(false, true)] coins: bool,
    #[values(250, 500)] n_features: usize,
) {
    let picture = if coins {
        &assets.coins
    } else {
        &assets.building
    };
    let theirs = opencv_orb(picture, n_features);
    assert!(
        theirs.len() >= n_features.min(200),
        "{} keypoints",
        theirs.len()
    );
    assert_eq!(oxipix_orb(picture, n_features), theirs);
}

#[rstest]
fn the_orb_row_counts_the_keypoints_opencv_finds(assets: &'static Assets) {
    let (op, digest) = crate::oxi::lookup("feature_detection_orb", assets);
    op.expect("an oxipix ORB backend")();
    let count = digest.and_then(|mut d| d()).map(|d| (d.w, d.h));
    let theirs = opencv_orb(&assets.building, 250).len() as u32;
    assert_eq!(count, Some((theirs, 1)));
}

/// The row times detection only, as `bench.cpp`'s `orb->detect` and the `opencv` crate row do: `orb::orb_detect`
/// finds the keypoints `cv::ORB::detect` finds, at the same positions.
#[rstest]
fn the_orb_row_detects_what_cv_orb_detect_finds(assets: &Assets) {
    let p = crate::oxi::orb_params();
    let theirs = crate::ocv_fast::orb_keypoints(&assets.building, p.fast_threshold, p.n_features);
    let ours = orb::orb_detect(&assets.building, &p).expect("ORB");
    let ours: Vec<(f32, f32)> = ours.iter().map(|k| (k.x, k.y)).collect();
    assert_eq!(ours, theirs);
}

#[test]
fn the_orb_row_label_states_the_work_opencv_and_oxipix_do() {
    let p = crate::oxi::orb_params();
    let label = crate::cases_basic::ORB_OPERATION;
    let named = [
        format!("{} features", p.n_features),
        format!("{} levels", p.n_levels),
        format!("scale {}", p.scale_factor),
        format!("FAST t={}", p.fast_threshold),
        format!("{0}x{0} patch", p.patch_size),
    ];
    for part in named {
        assert!(label.contains(&part), "{label:?} does not say {part:?}");
    }
}
