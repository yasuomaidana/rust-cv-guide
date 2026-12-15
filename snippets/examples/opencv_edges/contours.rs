//! OpenCV tutorial `tutorial_find_contours` with the `opencv` crate (calls native OpenCV).
//! Run with `cargo run --example contours` inside `snippets-opencv`.

use cvg_opencv::gray_mat;
use cvg_snippets::common::{Outlines, gray_sample, ink_mask, outline_report};
use image::GrayImage;
use opencv::core::{Point, Vector};
use opencv::{geometry, imgproc};

/// `cv::findContours` (every border) then `cv::approxPolyDP`; fragments below three points are not shapes.
pub fn outlines(mask: &GrayImage, epsilon: f32) -> Outlines {
    let src = gray_mat(mask).expect("mat");
    let mut found = Vector::<Vector<Point>>::new();
    let (mode, method) = (imgproc::RETR_LIST, imgproc::CHAIN_APPROX_SIMPLE);
    imgproc::find_contours_def(&src, &mut found, mode, method).expect("findContours");
    let simplify = |contour: Vector<Point>| -> Vec<(f32, f32)> {
        let mut polygon = Vector::<Point>::new();
        geometry::approx_poly_dp(&contour, &mut polygon, f64::from(epsilon), true)
            .expect("approxPolyDP");
        polygon.iter().map(|p| (p.x as f32, p.y as f32)).collect()
    };
    found
        .iter()
        .map(simplify)
        .filter(|outline| outline.len() >= 3)
        .collect()
}

pub fn main() {
    let mask = ink_mask(&gray_sample("invoice.png"), 128);
    println!("{}", outline_report(&outlines(&mask, 2.0)));
}
