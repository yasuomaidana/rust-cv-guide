//! Tests for `examples/oxipix_imgproc/pyramids.rs`.

#![allow(dead_code)]

#[path = "../../examples/oxipix_imgproc/pyramids.rs"]
mod example;

use image::{Rgb, RgbImage};
use rstest::rstest;

#[rstest]
#[case(7, 5, 1, false, (4, 3))]
#[case(8, 8, 2, false, (2, 2))]
#[case(9, 9, 0, false, (9, 9))]
#[case(7, 5, 1, true, (8, 6))]
#[case(9, 9, 2, true, (12, 12))]
#[case(9, 9, 0, true, (9, 9))]
fn down_halves_and_up_doubles_the_sides(
    #[case] width: u32,
    #[case] height: u32,
    #[case] levels: u32,
    #[case] back: bool,
    #[case] expected: (u32, u32),
) {
    let flat = RgbImage::from_pixel(width, height, Rgb([70, 140, 210]));
    let result = example::pyramid(&flat, levels, back);
    assert_eq!(result.dimensions(), expected);
    assert!(result.pixels().all(|p| p.0 == [70, 140, 210]));
}

#[test]
fn prints_the_numbers_shown_on_the_page() {
    assert_eq!(
        example::report(),
        "input(50,30) = [110, 71, 42]\ndown1(50,30) = [134, 97, 66]\ndown2(50,30) = [84, 55, 17]\ndown3(50,30) = [143, 120, 111]\nup3(50,30) = [124, 82, 52]\nsizes = 451x300, 226x150, 113x75, 57x38, 456x304"
    );
    example::main();
}
