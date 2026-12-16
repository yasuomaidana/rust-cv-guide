//! OpenCV tutorial `tutorial_distance_transform` with the `opencv` crate (calls native OpenCV).
//! Run with `cargo run --example distance` inside `snippets-opencv`.

use cvg_opencv::gray_mat;
use cvg_snippets::common::gray_sample;
use image::GrayImage;
use opencv::core::Mat;
use opencv::{imgproc, prelude::*};

// `cv::DistanceTypes`, which the `opencv` crate does not export for OpenCV 5.
const DIST_L1: i32 = 1;
const DIST_L2: i32 = 2;
const DIST_C: i32 = 3;

/// `cv::distanceTransform` with a 3x3 mask: the distance of each mask pixel to the nearest background pixel, by
/// norm 0 (L1), 1 (L2, a chamfer approximation) or anything else (chessboard).
pub fn distances(mask: &GrayImage, kind: u32) -> Vec<f32> {
    let norm = match kind {
        0 => DIST_L1,
        1 => DIST_L2,
        _ => DIST_C,
    };
    let (src, mut dst) = (gray_mat(mask).expect("mat"), Mat::default());
    imgproc::distance_transform_def(&src, &mut dst, norm, imgproc::DIST_MASK_3)
        .expect("distanceTransform");
    dst.data_typed::<f32>().expect("f32 map").to_vec()
}

/// The largest distance, which is how far the deepest mask pixel is from the background.
pub fn peak(mask: &GrayImage, kind: u32) -> f32 {
    distances(mask, kind).into_iter().fold(0.0, f32::max)
}

pub fn main() {
    let grey = gray_sample("coins.png");
    let mask = imageproc::contrast::threshold(
        &grey,
        imageproc::contrast::otsu_level(&grey),
        imageproc::contrast::ThresholdType::Binary,
    );
    println!("peak L2 = {:.1}", peak(&mask, 1));
}
