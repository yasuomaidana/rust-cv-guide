//! OpenCV tutorial `tutorial_video_input_psnr_ssim` with `oxipix`'s quality metrics: PSNR and SSIM.
//! Run with `cargo run -p cvg-snippets --example oxipix_quality`.

use cvg_snippets::common::gray_sample;
use image::{GrayImage, imageops};
use oxipix::imgproc::quality;

/// PSNR in dB between two 8-bit grey pictures of the same size.
pub fn psnr(a: &GrayImage, b: &GrayImage) -> f64 {
    quality::psnr(a, b).expect("pictures of the same size")
}

/// Structural similarity, from 0 to 1; it looks at local structure, which PSNR does not.
pub fn ssim(a: &GrayImage, b: &GrayImage) -> f64 {
    quality::ssim(a, b).expect("pictures of the same size")
}

/// Sigma the page starts with.
pub const SIGMA: f32 = 2.0;

/// PSNR and SSIM of the building photo against a blurred copy.
pub fn report() -> String {
    let photo = gray_sample("building.jpg");
    let blurred = imageops::blur(&photo, SIGMA);
    format!(
        "psnr = {:.2} dB\nssim = {:.4}",
        psnr(&photo, &blurred),
        ssim(&photo, &blurred)
    )
}

pub fn main() {
    println!("{}", report());
}
