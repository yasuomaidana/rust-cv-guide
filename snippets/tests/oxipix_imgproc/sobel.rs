//! Tests for `examples/oxipix_imgproc/sobel.rs`: parity with `imgproc_filters/sobel.rs`.

#![allow(dead_code)]

#[path = "../../examples/imgproc_filters/sobel.rs"]
mod ip;
#[path = "../../examples/oxipix_imgproc/sobel.rs"]
mod oxi;

use cvg_snippets::common::{gray_sample, mean_abs_diff};
use image::GrayImage;
use rstest::rstest;

#[rstest]
#[case(oxi::grad_x, ip::grad_x)]
#[case(oxi::grad_y, ip::grad_y)]
#[case(oxi::magnitude, ip::magnitude)]
#[case(oxi::blended, ip::blended)]
fn sobel_outputs_agree_with_imageproc(
    #[case] oxi_fn: fn(&GrayImage) -> GrayImage,
    #[case] ip_fn: fn(&GrayImage) -> GrayImage,
) {
    let grey = gray_sample("building.jpg");
    assert!(mean_abs_diff(&oxi_fn(&grey), &ip_fn(&grey)) < 3.0);
}

/// The OpenCV tutorial's `addWeighted` output is the 50/50 average of both clamped derivatives.
#[test]
fn the_blended_gradient_is_the_average_of_both_derivatives() {
    let grey = gray_sample("building.jpg");
    let (x, y) = (oxi::grad_x(&grey), oxi::grad_y(&grey));
    let blended = oxi::blended(&grey);
    let pairs = x.as_raw().iter().zip(y.as_raw());
    assert!(
        blended.as_raw().iter().zip(pairs).all(|(m, (a, b))| {
            (u16::from(*m) * 2).abs_diff(u16::from(*a) + u16::from(*b)) <= 1
        })
    );
    assert_eq!(blended.get_pixel(430, 300).0[0], 109);
}

#[test]
fn report_prints() {
    assert_eq!(
        oxi::report(),
        "grad_x(430,300) = 22\ngrad_y(430,300) = 196\nmagnitude(430,300) = 197\ninput(430,300) = 235"
    );
    oxi::main();
}
