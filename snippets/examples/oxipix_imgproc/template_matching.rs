//! OpenCV tutorial `tutorial_template_matching` with `oxipix` (FFT-accelerated).
//! Run with `cargo run -p cvg-snippets --example oxipix_template_matching`.

use cvg_snippets::common::gray_sample;
use image::{GrayImage, imageops};
use oxipix::imgproc::template::{Method, Scores, match_template};

/// Matching methods offered on the guide page, in menu order.
pub const METHODS: [Method; 4] = [
    Method::Sse,
    Method::SseNormalized,
    Method::Ccorr,
    Method::CcorrNormalized,
];

/// Patch side length and brightness shift matching the `imageproc` example.
pub const SIZE: u32 = 40;
pub const BRIGHTEN: i32 = 50;

/// Extracts a `size` x `size` patch slightly above the centre of `grey` alongside its origin.
pub fn cut_patch(grey: &GrayImage, size: u32) -> (GrayImage, (u32, u32)) {
    let (w, h) = grey.dimensions();
    let side = size.min(w).min(h);
    let origin = (
        w.saturating_sub(side) / 2,
        (h * 2 / 5).saturating_sub(side / 2),
    );
    let patch = imageops::crop_imm(grey, origin.0, origin.1, side, side).to_image();
    (patch, origin)
}

/// Blurs and brightens `grey` to simulate matching under altered lighting.
pub fn relit(grey: &GrayImage, brighten: i32) -> GrayImage {
    imageops::brighten(&imageops::blur(grey, 1.5), brighten)
}

/// Runs `oxipix::imgproc::template::match_template` using FFT correlation and integral energy tables.
pub fn match_scores(search: &GrayImage, template: &GrayImage, method: Method) -> Scores {
    match_template(search, template, method).expect("template must be non-empty and fit in image")
}

/// Error metrics favour the lowest score; correlations favour the highest score.
pub fn is_error_method(method: Method) -> bool {
    matches!(method, Method::Sse | Method::SseNormalized)
}

/// Returns the best-scoring `(x, y)` corner and its score in `scores`.
pub fn best_match_in(scores: &Scores, method: Method) -> ((u32, u32), f32) {
    let minimize = is_error_method(method);
    let init = if minimize {
        f32::INFINITY
    } else {
        f32::NEG_INFINITY
    };
    let mut best = ((0, 0), init);
    for (x, y, pixel) in scores.enumerate_pixels() {
        let value = pixel.0[0];
        let better = if minimize {
            value < best.1
        } else {
            value > best.1
        };
        if better {
            best = ((x, y), value);
        }
    }
    best
}

/// Convenience wrapper returning only the top-left corner of the best match.
pub fn best_match(search: &GrayImage, template: &GrayImage, method: Method) -> (u32, u32) {
    best_match_in(&match_scores(search, template, method), method).0
}

/// Reports where the default patch was cut and where each `oxipix` method finds it in the relit photo.
pub fn report() -> String {
    let photo = gray_sample("chelsea.png");
    let (template, corner) = cut_patch(&photo, SIZE);
    let search = relit(&photo, BRIGHTEN);
    let labels = ["sse", "sse_normed", "ccorr", "ccorr_normed"];
    let mut lines = vec![format!("template = {corner:?}")];
    for (method, name) in METHODS.iter().zip(labels) {
        let found = best_match(&search, &template, *method);
        lines.push(format!("{name} = {found:?}"));
    }
    lines.join("\n")
}

pub fn main() {
    println!("{}", report());
}
