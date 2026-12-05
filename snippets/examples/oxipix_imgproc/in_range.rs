//! OpenCV tutorial `tutorial_threshold_inRange` with `oxipix`.
//! Run with `cargo run -p cvg-snippets --example oxipix_in_range`.

use cvg_snippets::common::{mask_keep, sample};
use image::{GrayImage, Luma, RgbImage};
use oxipix::imgproc::threshold::{HsvRange, in_range_hsv};

/// HSV thresholds (`low`/`high` hue in degrees, `saturation` and `value` in 0..=1).
#[derive(Clone, Copy, Debug)]
pub struct Range {
    pub low: f32,
    pub high: f32,
    pub saturation: f32,
    pub value: f32,
}

/// 255 where the pixel is in the range. `oxipix` counts hue from 0 to 255 around the circle, and a range with
/// `low > high` wraps through red.
pub fn in_range(input: &RgbImage, range: Range) -> GrayImage {
    let hue = |degrees: f32| (degrees * 256.0 / 360.0).round().min(255.0) as u8;
    let level = |share: f32| (share * 255.0).ceil() as u8;
    let range = HsvRange {
        hue_low: hue(range.low),
        hue_high: hue(range.high),
        saturation: level(range.saturation),
        value: level(range.value),
    };
    in_range_hsv(input, &[range])
}

/// Keeps only the pixels where `mask` is non-zero.
pub fn keep(input: &RgbImage, mask: &GrayImage) -> RgbImage {
    mask_keep(input, mask)
}

/// Selects pixels whose HSV colour lies in `(low..=high, saturation, value)`.
pub fn select(input: &RgbImage, low: f32, high: f32, saturation: f32, value: f32) -> RgbImage {
    let range = Range {
        low,
        high,
        saturation,
        value,
    };
    keep(input, &in_range(input, range))
}

/// The red pane of the logo: hues from 345 through 0 to 15 degrees.
pub const RED: Range = Range {
    low: 345.0,
    high: 15.0,
    saturation: 0.5,
    value: 0.4,
};

/// How many pixels the red range selects on `WindowsLogo.jpg`.
pub fn report() -> String {
    let photo = sample("WindowsLogo.jpg");
    let mask = in_range(&photo, RED);
    let kept = mask.pixels().filter(|p| p == &&Luma([255])).count();
    let result = keep(&photo, &mask);
    format!(
        "in range = {kept} of {}\nred pane (150,80) = {:?}\ngreen pane (190,95) = {:?}",
        photo.width() * photo.height(),
        result.get_pixel(150, 80).0,
        result.get_pixel(190, 95).0
    )
}

pub fn main() {
    println!("{}", report());
}
