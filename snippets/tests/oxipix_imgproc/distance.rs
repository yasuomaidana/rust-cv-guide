//! Tests for `examples/oxipix_imgproc/distance.rs`: parity with `imgproc_morph/distance.rs`.

#![allow(dead_code)]

#[path = "../../examples/imgproc_morph/distance.rs"]
mod ip;
#[path = "../../examples/oxipix_imgproc/distance.rs"]
mod oxi;

use cvg_snippets::common::gray_sample;
use image::{GrayImage, Luma};
use rstest::rstest;

#[test]
fn prints_the_numbers_shown_on_the_page() {
    assert_eq!(oxi::report(), "peak L1 = 40.0, L2 = 34.0, LInf = 30.0");
    oxi::main();
}

#[rstest]
#[case::city_block(0, 7.0)]
#[case::straight_line(1, 5.0)]
#[case::chessboard(2, 4.0)]
fn distance_to_the_nearest_background_pixel(#[case] kind: u32, #[case] expected: f32) {
    let mut mask = GrayImage::from_pixel(8, 8, Luma([255]));
    mask.put_pixel(0, 0, Luma([0]));
    let found = oxi::distances(&mask, kind);
    assert_eq!(found[4 * 8 + 3], expected);
    assert_eq!(found[0], 0.0);
    let scaled = oxi::normalized(&mask, kind);
    assert_eq!(scaled.pixels().map(|p| p.0[0]).max(), Some(255));
    assert_eq!(scaled.get_pixel(0, 0).0, [0]);
}

#[rstest]
#[case(0)]
#[case(1)]
#[case(2)]
fn agrees_with_imageproc_on_coins(#[case] kind: u32) {
    let mask = oxi::coin_mask(&gray_sample("coins.png"));
    let ours = oxi::distances(&mask, kind);
    let theirs = ip::distances(&mask, kind);
    let max_diff = ours
        .iter()
        .zip(&theirs)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f32, f32::max);
    assert!(max_diff < 1e-3, "kind={kind}: max_diff={max_diff}");
}
