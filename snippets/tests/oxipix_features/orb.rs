//! Tests for `examples/oxipix_features/orb.rs`; the page prints exactly what `report()` returns.

#[path = "../../examples/oxipix_features/orb.rs"]
mod example;

use cvg_snippets::common::gray_sample;
use image::{GrayImage, Luma};
use rstest::rstest;
use std::collections::BTreeSet;

#[test]
fn prints_the_numbers_shown_on_the_page() {
    assert_eq!(
        example::report(),
        "keypoints = 300\nlevels = 8\npatch = 31 to 111 px\nangles = 0 to 359 degrees"
    );
    example::main();
}

#[rstest]
#[case(20)]
#[case(64)]
fn small_or_flat_images_have_no_keypoints(#[case] side: u32) {
    let flat = GrayImage::from_pixel(side, side, Luma([128]));
    assert!(example::points(&flat, 20, 50).is_empty());
}

/// `cv::ORB::create(250)` on the building photo keeps 250 keypoints, as the OpenCV harness counts.
#[rstest]
#[case(250)]
#[case(50)]
fn the_cap_is_the_number_of_features(#[case] max: usize) {
    assert_eq!(
        example::points(&gray_sample("building.jpg"), 20, max).len(),
        max
    );
}

#[test]
fn keypoints_are_oriented_and_sized_by_their_level() {
    let found = example::keypoints(&gray_sample("building.jpg"), 20, 300);
    assert!(found.iter().all(|k| (0.0..360.0).contains(&k.angle)));
    let sectors: BTreeSet<u32> = found.iter().map(|k| k.angle as u32 / 45).collect();
    assert_eq!(sectors.len(), 8, "orientations point every way");
    for k in &found {
        let want = 31.0 * 1.2f32.powi(k.octave as i32);
        assert!(
            (k.size - want).abs() < 1e-3,
            "{} at octave {}",
            k.size,
            k.octave
        );
    }
}
