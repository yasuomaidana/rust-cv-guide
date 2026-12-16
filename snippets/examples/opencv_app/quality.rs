//! OpenCV tutorial `tutorial_video_input_psnr_ssim` with the `opencv` crate (calls native OpenCV).
//! Run with `cargo run --example quality` inside `snippets-opencv`.

use cvg_opencv::gray_mat;
use image::GrayImage;
use opencv::core::{CV_64F, Mat, Scalar, Size, no_array};
use opencv::{core, imgproc, prelude::*};

/// `cv::PSNR`, capped at 100 dB for identical pictures as OpenCV's tutorial does.
pub fn psnr(a: &GrayImage, b: &GrayImage) -> f64 {
    let (a, b) = (gray_mat(a).expect("mat"), gray_mat(b).expect("mat"));
    core::psnr(&a, &b, 255.0).expect("psnr").min(100.0)
}

/// `cv::GaussianBlur` with the tutorial's 11x11 window and `sigma = 1.5`.
fn window(src: &Mat) -> Mat {
    let mut out = Mat::default();
    imgproc::gaussian_blur_def(src, &mut out, Size::new(11, 11), 1.5).expect("blur");
    out
}

fn times(a: &Mat, b: &Mat) -> Mat {
    let mut out = Mat::default();
    core::multiply_def(a, b, &mut out).expect("multiply");
    out
}

fn minus(a: &Mat, b: &Mat) -> Mat {
    let mut out = Mat::default();
    core::subtract_def(a, b, &mut out).expect("subtract");
    out
}

/// `alpha * a + b` for every element.
fn scaled_plus(a: &Mat, alpha: f64, b: f64) -> Mat {
    let mut out = Mat::default();
    a.convert_to(&mut out, -1, alpha, b).expect("scale");
    out
}

fn double(image: &GrayImage) -> Mat {
    let mut out = Mat::default();
    let src = gray_mat(image).expect("mat");
    src.convert_to_def(&mut out, CV_64F).expect("to f64");
    out
}

/// Mean structural similarity, the tutorial's `getMSSIM` over the whole picture.
pub fn ssim(a: &GrayImage, b: &GrayImage) -> f64 {
    let (c1, c2) = ((0.01 * 255.0_f64).powi(2), (0.03 * 255.0_f64).powi(2));
    let (a, b) = (double(a), double(b));
    let (mu_a, mu_b) = (window(&a), window(&b));
    let (mu_aa, mu_bb, mu_ab) = (
        times(&mu_a, &mu_a),
        times(&mu_b, &mu_b),
        times(&mu_a, &mu_b),
    );
    let var_a = minus(&window(&times(&a, &a)), &mu_aa);
    let var_b = minus(&window(&times(&b, &b)), &mu_bb);
    let covariance = minus(&window(&times(&a, &b)), &mu_ab);
    let numerator = times(
        &scaled_plus(&mu_ab, 2.0, c1),
        &scaled_plus(&covariance, 2.0, c2),
    );
    let mut sum_of_means = Mat::default();
    core::add_def(&mu_aa, &mu_bb, &mut sum_of_means).expect("add");
    let mut sum_of_vars = Mat::default();
    core::add_def(&var_a, &var_b, &mut sum_of_vars).expect("add");
    let denominator = times(
        &scaled_plus(&sum_of_means, 1.0, c1),
        &scaled_plus(&sum_of_vars, 1.0, c2),
    );
    let mut map = Mat::default();
    core::divide2_def(&numerator, &denominator, &mut map).expect("divide");
    let mean: Scalar = core::mean(&map, &no_array()).expect("mean");
    mean[0]
}

pub fn main() {
    let photo = cvg_snippets::common::gray_sample("building.jpg");
    let blurred = image::imageops::blur(&photo, 2.0);
    println!(
        "psnr = {:.2} dB\nssim = {:.4}",
        psnr(&photo, &blurred),
        ssim(&photo, &blurred)
    );
}
