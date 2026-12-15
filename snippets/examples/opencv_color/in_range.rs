//! OpenCV tutorial `tutorial_threshold_inRange` with the `opencv` crate (calls native OpenCV).
//! Run with `cargo run --example in_range` inside `snippets-opencv`.

use cvg_opencv::{mat_gray, rgb_mat};
use image::{GrayImage, RgbImage};
use opencv::core::{Mat, Scalar};
use opencv::{core, imgproc};

/// Hues in degrees from `low` to `high` (`low > high` wraps through red), at least `saturation` saturated and
/// `value` bright (both 0 to 1).
#[derive(Clone, Copy, Debug)]
pub struct Range {
    pub low: f32,
    pub high: f32,
    pub saturation: f32,
    pub value: f32,
}

/// The red pane of the logo, as in the other versions.
pub const RED: Range = Range {
    low: 345.0,
    high: 15.0,
    saturation: 0.5,
    value: 0.4,
};

/// 0 to 1 on the 0 to 255 scale of `COLOR_RGB2HSV_FULL`.
fn level(x: f32) -> f64 {
    f64::from((x * 255.0).round())
}

/// `cv::inRange` for hues `low..=high` in degrees.
fn between(hsv: &Mat, low: f32, high: f32, range: Range) -> Mat {
    let lower = Scalar::new(
        level(low / 360.0),
        level(range.saturation),
        level(range.value),
        0.0,
    );
    let upper = Scalar::new(level(high / 360.0), 255.0, 255.0, 0.0);
    let mut out = Mat::default();
    core::in_range(hsv, &lower, &upper, &mut out).expect("inRange");
    out
}

/// `cv::cvtColor` to HSV then `cv::inRange`: 255 where the pixel is in the range, 0 elsewhere.
pub fn in_range(input: &RgbImage, range: Range) -> GrayImage {
    let mut hsv = Mat::default();
    let src = rgb_mat(input).expect("mat");
    imgproc::cvt_color_def(&src, &mut hsv, imgproc::COLOR_RGB2HSV_FULL).expect("cvtColor");
    let mask = if range.low <= range.high {
        between(&hsv, range.low, range.high, range)
    } else {
        let mut both = Mat::default();
        core::bitwise_or_def(
            &between(&hsv, range.low, 360.0, range),
            &between(&hsv, 0.0, range.high, range),
            &mut both,
        )
        .expect("or");
        both
    };
    mat_gray(&mask).expect("image")
}

pub fn main() {
    let photo = cvg_snippets::common::sample("WindowsLogo.jpg");
    let kept = in_range(&photo, RED).iter().filter(|v| **v > 0).count();
    println!("in range = {kept} of {}", photo.width() * photo.height());
}
