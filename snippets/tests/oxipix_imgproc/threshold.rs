//! Tests for `examples/oxipix_imgproc/threshold.rs`: parity with `imgproc_color/threshold.rs`.

#![allow(dead_code)]

#[path = "../../examples/imgproc_color/threshold.rs"]
mod ip;
#[path = "../../examples/oxipix_imgproc/threshold.rs"]
mod oxipix_ex;

use cvg_snippets::common::gray_sample;
use imageproc::contrast::ThresholdType;
use rstest::rstest;

#[rstest]
#[case(0, ThresholdType::Binary)]
#[case(1, ThresholdType::BinaryInverted)]
#[case(2, ThresholdType::Truncate)]
#[case(3, ThresholdType::ToZero)]
#[case(4, ThresholdType::ToZeroInverted)]
fn all_threshold_modes_match_imageproc(#[case] idx: u32, #[case] kind: ThresholdType) {
    let grey = gray_sample("coins.png");
    assert_eq!(
        oxipix_ex::binarize(&grey, Some(100), oxipix_ex::Mode::from_index(idx)),
        ip::binarize(&grey, Some(100), kind)
    );
}

#[rstest]
#[case(3, 15)]
#[case(7, 10)]
#[case(12, 10)]
fn adaptive_agrees_closely_with_imageproc(#[case] radius: u32, #[case] max_pct: usize) {
    let grey = gray_sample("coins.png");
    let oxi = oxipix_ex::adaptive(&grey, radius);
    let ip_res = ip::adaptive(&grey, radius);
    assert_eq!(oxi.dimensions(), ip_res.dimensions());
    let (w, h) = grey.dimensions();
    let (mut interior_diff, mut interior_total, mut all_diff) = (0usize, 0usize, 0usize);
    for y in 0..h {
        for x in 0..w {
            let differ = oxi.get_pixel(x, y) != ip_res.get_pixel(x, y);
            all_diff += usize::from(differ);
            if x >= radius && x + radius < w && y >= radius && y + radius < h {
                interior_total += 1;
                interior_diff += usize::from(differ);
            }
        }
    }
    // `oxipix` matches OpenCV (`>` rounded mean, replicate borders); `imageproc` uses `>=` floor mean and clamped borders.
    let total = (w * h) as usize;
    assert!(
        interior_diff * 100 < interior_total * max_pct,
        "radius={radius}: interior diff {interior_diff}/{interior_total} (all {all_diff}/{total})"
    );
    assert!(
        all_diff * 100 < total * (max_pct + 2),
        "radius={radius}: total diff {all_diff}/{total}"
    );
    // With `offset = 1.0` (`>=`), `oxipix` matches `imageproc`'s tie-breaking and differs far less on flat areas.
    let oxi_ge = oxipix::imgproc::threshold::adaptive_threshold(&grey, radius, 1.0);
    let ge_diff = oxi_ge
        .as_raw()
        .iter()
        .zip(ip_res.as_raw())
        .filter(|(a, b)| a != b)
        .count();
    assert!(
        ge_diff < all_diff,
        "radius={radius}: expected offset=1.0 diff ({ge_diff}) < offset=0.0 diff ({all_diff})"
    );
}

#[test]
fn otsu_report_prints() {
    assert_eq!(
        oxipix_ex::report(),
        "input(190,150) = 41\nbinary(190,150) = 0\notsu(190,150) = 0\nto_zero(190,150) = 41"
    );
    oxipix_ex::main();
}
