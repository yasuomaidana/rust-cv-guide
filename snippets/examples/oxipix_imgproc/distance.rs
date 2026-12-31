//! OpenCV tutorial `tutorial_distance_transform` with `oxipix`.
//! Run with `cargo run -p cvg-snippets --example oxipix_distance`.

use cvg_snippets::common::{distance_report, gray_sample, normalize_distances};
use image::GrayImage;
use oxipix::imgproc::{
    distance,
    threshold::{otsu_level, threshold_binary},
};

/// The coin mask: bright pixels above Otsu's level are 255.
pub fn coin_mask(grey: &GrayImage) -> GrayImage {
    threshold_binary(grey, otsu_level(grey))
}

/// `cv::distanceTransform`: distance to the nearest zero pixel by norm 0 (L1, city block),
/// 1 (L2, exact Euclidean), or anything else (chessboard).
pub fn distances(mask: &GrayImage, kind: u32) -> Vec<f32> {
    match kind {
        0 => distance::city_block(mask),
        1 => distance::euclidean(mask),
        _ => distance::chessboard(mask),
    }
}

/// The distances scaled so the largest is 255, matching `cv::normalize(.., 0, 1)`.
pub fn normalized(mask: &GrayImage, kind: u32) -> GrayImage {
    normalize_distances(&distances(mask, kind), mask.width(), mask.height())
}

/// The deepest point of the coins under each norm.
pub fn report() -> String {
    distance_report(&coin_mask(&gray_sample("coins.png")), distances)
}

pub fn main() {
    println!("{}", report());
}
