//! OpenCV tutorial `tutorial_filter_2d` with `oxipix`.
//! Run with `cargo run -p cvg-snippets --example oxipix_filter2d`.

use cvg_snippets::common::{Figure, chelsea_variants, describe};
use image::RgbImage;
use oxipix::imgproc::filter2d::filter2d;

/// The weights and side of the kernel `kind`: 0 = box of `side` x `side`, 1 = sharpen, 2 = outline, 3 = emboss.
pub fn kernel_for(kind: u32, side: u32) -> (Vec<f32>, usize) {
    match kind {
        0 => {
            let s = (side | 1) as usize;
            (vec![1.0 / (s * s) as f32; s * s], s)
        }
        1 => (vec![0., -1., 0., -1., 5., -1., 0., -1., 0.], 3),
        2 => (vec![-1., -1., -1., -1., 8., -1., -1., -1., -1.], 3),
        _ => (vec![-2., -1., 0., -1., 1., 1., 0., 1., 2.], 3),
    }
}

/// `cv::filter2D`: slides the kernel over every channel and clamps the result to 0 to 255.
pub fn filter_2d(input: &RgbImage, kind: u32, side: u32) -> RgbImage {
    let (weights, side) = kernel_for(kind, side);
    filter2d(input, &weights, side)
}

const KERNELS: [(&str, (u32, u32)); 4] = [
    ("box", (0, 5)),
    ("sharpen", (1, 3)),
    ("outline", (2, 3)),
    ("emboss", (3, 3)),
];

/// The photo and four kernels applied to it.
pub fn figures() -> Vec<Figure> {
    chelsea_variants(KERNELS, |img, (k, s)| filter_2d(img, k, s))
}

/// Describes one pixel of each figure.
pub fn report() -> String {
    describe(&figures(), 225, 150)
}

pub fn main() {
    println!("{}", report());
}
