//! Tests for `examples/oxipix_features/brief_match.rs`; the page prints exactly what `report()` returns.

#[path = "../../examples/oxipix_features/brief_match.rs"]
mod example;

use cvg_snippets::brief::{Integral, bits, pairs};
use cvg_snippets::common::gray_sample;
use cvg_snippets::vis::shifted_view;
use image::{GrayImage, Luma};
use rstest::rstest;

#[test]
fn prints_the_numbers_shown_on_the_page() {
    assert_eq!(
        example::report(),
        "building: shift=(12, 7) inliers=220/221\nastronaut: shift=(12, 7) inliers=248/248\nchelsea: shift=(12, 7) inliers=234/234\ncoins: shift=(12, 7) inliers=240/245"
    );
    example::main();
}

#[rstest]
#[case(20)]
#[case(64)]
fn small_or_flat_images_return_no_descriptors(#[case] side: u32) {
    let flat = GrayImage::from_pixel(side, side, Luma([128]));
    let (points, descriptors) = example::extract_brief(&flat, 20, 50);
    assert!(points.is_empty() && descriptors.is_empty());
    let (best, pairs) = example::match_two(&flat, &flat, 20, 50, 32);
    assert!(best.is_none() && pairs.is_empty());
}

#[test]
fn a_shifted_view_matches_with_its_shift() {
    let photo = gray_sample("chelsea.png");
    let shifted = shifted_view(&photo, 5, 3, 0);
    let (best, _) = example::match_two(&photo, &shifted, 20, 100, 32);
    assert_eq!(best.map(|(shift, _)| shift), Some((5, 3)));
}

#[test]
fn descriptors_equal_the_shared_sampler_bit_for_bit() {
    let photo = gray_sample("building.jpg");
    let (points, descriptors) = example::extract_brief(&photo, 20, 50);
    let integral = Integral::new(&photo);
    for (&(x, y), words) in points.iter().zip(&descriptors) {
        let unpacked: Vec<bool> = (0..256)
            .map(|i| words[i / 64] >> (i % 64) & 1 == 1)
            .collect();
        assert_eq!(unpacked, bits(&integral, x, y, &pairs()));
    }
}
