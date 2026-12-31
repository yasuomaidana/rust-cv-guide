//! Tests for `examples/imgproc_color/threshold.rs`; the page prints exactly what `report()` returns.

#[path = "../../examples/imgproc_color/threshold.rs"]
mod example;

use cvg_snippets::common::gray_sample;
use rstest::rstest;

#[test]
fn prints_the_numbers_shown_on_the_page() {
    assert_eq!(
        example::report(),
        "input(190,150) = 41\nbinary(190,150) = 0\notsu(190,150) = 0\nto_zero(190,150) = 41"
    );
}

#[rstest]
#[case(3)]
#[case(7)]
#[case(12)]
fn adaptive_produces_binary_mask(#[case] radius: u32) {
    let grey = gray_sample("coins.png");
    let mask = example::adaptive(&grey, radius);
    assert_eq!(mask.dimensions(), grey.dimensions());
    assert!(mask.as_raw().iter().all(|&p| p == 0 || p == 255));
    let white = mask.as_raw().iter().filter(|&&p| p == 255).count();
    assert!(white > 0 && white < mask.as_raw().len());
}

#[test]
fn main_prints_the_report() {
    example::main();
}
