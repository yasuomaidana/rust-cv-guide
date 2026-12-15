//! OpenCV tutorial `tutorial_warp_affine` with `oxipix`.
//! Run with `cargo run -p cvg-snippets --example oxipix_warp_affine`.

use cvg_snippets::common::{Figure, describe, rgb_figures, sample};
use image::RgbImage;
use oxipix::imgproc::warp::warp_affine;

/// The destination-to-source matrix of "turn clockwise by `degrees` and scale by `scale` about `(cx, cy)`".
fn rotation_map((cx, cy): (f32, f32), degrees: f32, scale: f32) -> [f32; 6] {
    let (s, c) = (-degrees.to_radians()).sin_cos();
    let k = 1.0 / scale;
    [
        c * k,
        -s * k,
        cx - (c * cx - s * cy) * k,
        s * k,
        c * k,
        cy - (s * cx + c * cy) * k,
    ]
}

/// Rotates by `degrees` clockwise and scales by `scale` about the image centre (`cv::warpAffine`).
pub fn rotate_scale(input: &RgbImage, degrees: f32, scale: f32) -> RgbImage {
    let centre = (input.width() as f32 / 2.0, input.height() as f32 / 2.0);
    warp_affine(
        input,
        &rotation_map(centre, degrees, scale),
        input.dimensions(),
    )
}

/// The photo turned 30 degrees, shrunk to 0.6, and both.
pub fn figures() -> Vec<Figure> {
    let input = sample("astronaut.png");
    let results = [
        ("rotated", rotate_scale(&input, 30.0, 1.0)),
        ("scaled", rotate_scale(&input, 0.0, 0.6)),
        ("both", rotate_scale(&input, 30.0, 0.6)),
    ];
    rgb_figures(input, results)
}

/// Describes one pixel of each figure.
pub fn report() -> String {
    describe(&figures(), 300, 200)
}

pub fn main() {
    println!("{}", report());
}
