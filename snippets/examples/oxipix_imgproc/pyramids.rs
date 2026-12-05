//! OpenCV tutorial `tutorial_pyramids` with `oxipix`: `pyrDown` only.
//! Run with `cargo run -p cvg-snippets --example oxipix_pyramids`.
//! `oxipix` has no `pyrUp` yet (OXI-142), so this example only goes down.

use cvg_snippets::common::{Figure, chelsea_variants, pyramid_report};
use image::RgbImage;
use oxipix::imgproc::pyramid::pyr_down;

/// Goes down `levels` times: each `pyrDown` blurs and halves both sides (rounded up).
pub fn pyramid(input: &RgbImage, levels: u32) -> RgbImage {
    (0..levels).fold(input.clone(), |picture, _| pyr_down(&picture))
}

/// The photo and three pyramid levels down.
pub fn figures() -> Vec<Figure> {
    chelsea_variants([("down1", 1), ("down2", 2), ("down3", 3)], pyramid)
}

/// Describes one pixel of each figure and lists their sizes.
pub fn report() -> String {
    pyramid_report(&figures())
}

pub fn main() {
    println!("{}", report());
}
