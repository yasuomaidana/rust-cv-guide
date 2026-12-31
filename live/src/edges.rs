//! Image processing: edge detection.

use crate::{gray, outlined, rgba};
use cvg_snippets::common::draw_lines;
use wasm_bindgen::prelude::*;

#[allow(dead_code)]
#[path = "../../snippets/examples/imgproc_edges/canny.rs"]
mod canny;

#[allow(dead_code)]
#[path = "../../snippets/examples/imgproc_edges/contours.rs"]
mod contours;

#[allow(dead_code)]
#[path = "../../snippets/examples/imgproc_edges/hough_lines.rs"]
mod hough_lines;

/// Canny edges with hysteresis thresholds `low` and `high`.
#[wasm_bindgen]
pub fn edges(pixels: &[u8], width: u32, height: u32, low: f32, high: f32) -> Vec<u8> {
    rgba(canny::detect_edges(&gray(pixels, width, height), low, high))
}

/// The outer outlines of the regions brighter than `level` (after a blur), simplified to `epsilon` pixels, drawn in red.
#[wasm_bindgen]
pub fn outlines(pixels: &[u8], width: u32, height: u32, level: u32, epsilon: f32) -> Vec<u8> {
    outlined(pixels, width, height, level, |mask| {
        contours::outlines(mask, epsilon)
    })
}

/// Straight lines that at least `votes` Canny edge pixels lie on, drawn in red.
/// `suppression` is the accumulator neighbourhood radius (0 maps to 1, matching raw `cv::HoughLines`).
#[wasm_bindgen]
pub fn lines(pixels: &[u8], width: u32, height: u32, votes: u32, suppression: u32) -> Vec<u8> {
    let grey = gray(pixels, width, height);
    let radius = suppression.max(1);
    rgba(draw_lines(
        &grey,
        &hough_lines::lines_with(&grey, votes, radius),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{SIDE, assert_picture, pixels};

    #[test]
    fn edges_and_outlines_run() {
        assert_picture(&edges(&pixels(), SIDE, SIDE, 50.0, 150.0));
        assert_picture(&outlines(&pixels(), SIDE, SIDE, 100, 2.0));
        assert_picture(&lines(&pixels(), SIDE, SIDE, 10, 0));
        assert_picture(&lines(&pixels(), SIDE, SIDE, 10, 8));
    }
}
