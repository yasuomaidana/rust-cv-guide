//! Tests for `examples/oxipix_core/basic_linear_transform.rs`: parity with `core/basic_linear_transform.rs`.

#![allow(dead_code)]

#[path = "../../examples/oxipix_core/basic_linear_transform.rs"]
mod example;
#[path = "../../examples/core/basic_linear_transform.rs"]
mod pure_rust;

use cvg_snippets::common::sample;
use image::{Rgb, RgbImage};
use rstest::rstest;

#[test]
fn prints_the_numbers_shown_on_the_page() {
    assert_eq!(
        example::report(),
        "original(300,150) = [232, 151, 62]\nadjusted(300,150) = [255, 236, 121]"
    );
}

#[rstest]
#[case(1.3, 40.0)]
#[case(0.5, -20.0)]
#[case(2.0, -300.0)]
#[case(2.0, 300.0)]
fn agrees_with_pure_rust_within_one_level(#[case] alpha: f32, #[case] beta: f32) {
    let photo = sample("coffee.png");
    let ours = pure_rust::linear_transform(&photo, alpha, beta);
    let theirs = example::linear_transform(&photo, alpha, beta);
    let max_diff = ours
        .as_raw()
        .iter()
        .zip(theirs.as_raw())
        .map(|(a, b)| a.abs_diff(*b))
        .max()
        .unwrap_or(0);
    assert!(
        max_diff <= 1,
        "alpha={alpha} beta={beta}: max_diff={max_diff}"
    );
}

#[test]
fn saturates_at_bounds_and_runs_main() {
    let tiny = RgbImage::from_pixel(2, 2, Rgb([10, 128, 250]));
    assert_eq!(
        example::linear_transform(&tiny, 2.0, -100.0)
            .get_pixel(0, 0)
            .0,
        [0, 156, 255]
    );
    example::main();
}
