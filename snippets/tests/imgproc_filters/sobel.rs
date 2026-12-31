//! Tests for `examples/imgproc_filters/sobel.rs`; the page prints exactly what `report()` returns.

#[path = "../../examples/imgproc_filters/sobel.rs"]
mod example;

use cvg_snippets::common::gray_sample;

#[test]
fn prints_the_numbers_shown_on_the_page() {
    assert_eq!(
        example::report(),
        "grad_x(430,300) = 22\ngrad_y(430,300) = 196\nmagnitude(430,300) = 197\ninput(430,300) = 235"
    );
    assert_eq!(
        example::blended(&gray_sample("building.jpg"))
            .get_pixel(430, 300)
            .0[0],
        109
    );
}

#[test]
fn main_prints_the_report() {
    example::main();
}
