//! OpenCV tutorial `tutorial_hough_circle` with `oxipix`: the gradient method.
//! Run with `cargo run -p cvg-snippets --example oxipix_hough_circles`.

use cvg_snippets::common::gray_sample;
use image::GrayImage;
use oxipix::imgproc::hough::{CircleParams, hough_circles};

/// Circles with a radius from `min_radius` to `max_radius` pixels that gather at least `votes` votes, as `(x, y, radius)`.
pub fn circles(
    input: &GrayImage,
    min_radius: f32,
    max_radius: f32,
    votes: u32,
) -> Vec<(f32, f32, f32)> {
    let smallest = (min_radius.round() as u32).max(1);
    let params = CircleParams {
        min_radius: smallest,
        max_radius: (max_radius.round() as u32).max(smallest),
        min_distance: 20.0,
        canny_high: 150.0,
        votes,
    };
    hough_circles(input, &params)
        .iter()
        .map(|c| (c.x, c.y, c.radius))
        .collect()
}

/// Settings the page starts with.
pub const MIN_RADIUS: f32 = 15.0;
pub const MAX_RADIUS: f32 = 40.0;
pub const VOTES: u32 = 25;

/// How many coins the Hough transform finds in the coin photograph.
pub fn report() -> String {
    let found = circles(&gray_sample("coins.png"), MIN_RADIUS, MAX_RADIUS, VOTES);
    format!("circles = {}", found.len())
}

pub fn main() {
    println!("{}", report());
}
