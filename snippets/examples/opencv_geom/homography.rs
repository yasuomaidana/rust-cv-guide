//! OpenCV tutorial `tutorial_homography` with the `opencv` crate (calls native OpenCV).
//! Run with `cargo run --example homography` inside `snippets-opencv`.

use cvg_opencv::{mat_rgb, rgb_mat};
use cvg_snippets::common::{Figure, describe, unwarp_figures};
use image::RgbImage;
use opencv::core::{Mat, Point2f, Vector};
use opencv::{geometry, imgproc, prelude::*};

/// `cv::getPerspectiveTransform` then `cv::warpPerspective`: maps the quadrilateral `quad` (clockwise from the top
/// left) onto the whole picture, bilinearly.
pub fn unwarp(input: &RgbImage, quad: &[(f32, f32); 4]) -> RgbImage {
    let (w, h) = (input.width() as f32, input.height() as f32);
    let corners: Vector<Point2f> = quad.iter().map(|&(x, y)| Point2f::new(x, y)).collect();
    let page: Vector<Point2f> = [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)]
        .iter()
        .map(|&(x, y)| Point2f::new(x, y))
        .collect();
    let matrix = geometry::get_perspective_transform_def(&corners, &page).expect("homography");
    let (src, mut dst) = (rgb_mat(input).expect("mat"), Mat::default());
    let size = src.size().expect("size");
    imgproc::warp_perspective_def(&src, &mut dst, &matrix, size).expect("warpPerspective");
    mat_rgb(&dst).expect("image")
}

/// The photo and its tilted quad straightened.
pub fn figures() -> Vec<Figure> {
    unwarp_figures(unwarp)
}

pub fn main() {
    println!("{}", describe(&figures(), 60, 50));
}
