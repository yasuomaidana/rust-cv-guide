//! OpenCV tutorial `tutorial_homography`, perspective correction, with `oxipix` instead of `imageproc`:
//! `getPerspectiveTransform` is `warp::homography`, `warpPerspective` is `warp::warp_perspective` (bilinear).
//! Run with `cargo run -p cvg-snippets --example oxipix_homography`.

use cvg_snippets::common::{Figure, describe, unwarp_figures};
use image::RgbImage;
use oxipix::imgproc::warp::{homography, warp_perspective};

/// Maps the quadrilateral `quad` (clockwise from the top left) onto the whole picture, bilinearly.
pub fn unwarp(input: &RgbImage, quad: &[(f32, f32); 4]) -> RgbImage {
    let (w, h) = (input.width() as f32, input.height() as f32);
    let page = [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)];
    // `warp_perspective` takes the destination-to-source matrix, so the homography goes from the page to the quad.
    let to_photo = homography(&page, quad).expect("four corners in general position");
    warp_perspective(input, &to_photo, input.dimensions())
}

/// The photo and its tilted quad straightened.
pub fn figures() -> Vec<Figure> {
    unwarp_figures(unwarp)
}

/// Describes one pixel of each figure, away from the centre where the straightening moves things.
pub fn report() -> String {
    describe(&figures(), 60, 50)
}

pub fn main() {
    println!("{}", report());
}
