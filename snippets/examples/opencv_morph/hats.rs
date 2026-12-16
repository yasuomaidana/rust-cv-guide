//! OpenCV tutorial `tutorial_opening_closing_hats` with the `opencv` crate (calls native OpenCV).
//! Run with `cargo run --example hats` inside `snippets-opencv`.

use cvg_opencv::{gray_mat, mat_gray};
use cvg_snippets::common::{Figure, Hats, describe, hat_figures};
use image::GrayImage;
use opencv::core::{Mat, Size};
use opencv::imgproc;

/// `cv::morphologyEx` with a square window of side `2 * radius + 1`.
fn morphology(grey: &GrayImage, op: i32, radius: u8) -> GrayImage {
    let side = 2 * i32::from(radius) + 1;
    let kernel = imgproc::get_structuring_element_def(imgproc::MORPH_RECT, Size::new(side, side))
        .expect("kernel");
    let (src, mut dst) = (gray_mat(grey).expect("mat"), Mat::default());
    imgproc::morphology_ex_def(&src, &mut dst, op, &kernel).expect("morphologyEx");
    mat_gray(&dst).expect("image")
}

pub fn opening(grey: &GrayImage, radius: u8) -> GrayImage {
    morphology(grey, imgproc::MORPH_OPEN, radius)
}

pub fn closing(grey: &GrayImage, radius: u8) -> GrayImage {
    morphology(grey, imgproc::MORPH_CLOSE, radius)
}

pub fn top_hat(grey: &GrayImage, radius: u8) -> GrayImage {
    morphology(grey, imgproc::MORPH_TOPHAT, radius)
}

pub fn black_hat(grey: &GrayImage, radius: u8) -> GrayImage {
    morphology(grey, imgproc::MORPH_BLACKHAT, radius)
}

pub fn gradient(grey: &GrayImage, radius: u8) -> GrayImage {
    morphology(grey, imgproc::MORPH_GRADIENT, radius)
}

/// The five operations as the shared figures code takes them.
pub const OPS: Hats = Hats {
    open: opening,
    close: closing,
    top_hat,
    black_hat,
    gradient,
};

/// The coin photo and the five operations on it with a 7x7 window.
pub fn figures() -> Vec<Figure> {
    hat_figures(&OPS)
}

pub fn main() {
    println!("{}", describe(&figures(), 190, 150));
}
