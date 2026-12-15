//! Tests for `examples/oxipix_imgproc/equalize.rs`: parity with `imgproc_color/equalize.rs`.

#![allow(dead_code)]

#[path = "../../examples/imgproc_color/equalize.rs"]
mod ip;
#[path = "../../examples/oxipix_imgproc/equalize.rs"]
mod oxi;

use cvg_snippets::common::{gray_sample, mean_abs_diff};

#[test]
fn equalized_image_matches_imageproc_closely() {
    let grey = gray_sample("building.jpg");
    let diff = mean_abs_diff(&oxi::equalize(&grey), &ip::equalize(&grey));
    assert!(diff < 2.0, "mean diff = {diff}");
    assert_eq!(
        oxi::report(),
        "input(100,60) = 153\nequalized(100,60) = 128"
    );
    oxi::main();
}
