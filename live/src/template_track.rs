//! Live camera/video template matching against a frozen template region.

use crate::{gray, rgb, rgba};
use cvg_snippets::vis::{draw_rect_mut, draw_score_heatmap, paste_inset_mut};
use image::{DynamicImage, GrayImage, Rgb, imageops};
use imageproc::template_matching::{MatchTemplateMethod, match_template as ip_match_template};
use oxipix::imgproc::template::{Method as OxiMethod, match_template as oxi_match_template};
use wasm_bindgen::prelude::*;

/// Single-frame output of [`track_template_frame`], keeping overlay, heatmap, and readout in one pass.
#[wasm_bindgen]
pub struct TemplateTrackResult {
    overlay: Vec<u8>,
    heatmap: Vec<u8>,
    readout: String,
}

#[wasm_bindgen]
impl TemplateTrackResult {
    /// Live RGBA frame with the matched rectangle and top-left template inset.
    pub fn overlay(&self) -> Vec<u8> {
        self.overlay.clone()
    }

    /// False-colour RGBA match score heatmap (bright = best match).
    pub fn heatmap(&self) -> Vec<u8> {
        self.heatmap.clone()
    }

    /// Summary line naming the backend, template size, found corner, and score.
    pub fn readout(&self) -> String {
        self.readout.clone()
    }
}

fn best_score(raw: &[f32], width: u32, minimize: bool) -> ((u32, u32), f32) {
    let init = if minimize {
        f32::INFINITY
    } else {
        f32::NEG_INFINITY
    };
    let mut best = ((0, 0), init);
    for (idx, &val) in raw.iter().enumerate() {
        let better = if minimize { val < best.1 } else { val > best.1 };
        if better {
            let x = (idx as u32) % width;
            let y = (idx as u32) / width;
            best = ((x, y), val);
        }
    }
    best
}

fn clamp_template(tmpl: GrayImage, fw: u32, fh: u32) -> GrayImage {
    let (tw, th) = tmpl.dimensions();
    let eff_w = tw.min(fw);
    let eff_h = th.min(fh);
    if eff_w == tw && eff_h == th {
        tmpl
    } else {
        imageops::crop_imm(&tmpl, 0, 0, eff_w, eff_h).to_image()
    }
}

fn match_backend(
    search: &GrayImage,
    template: &GrayImage,
    method: u32,
    backend: u32,
) -> (&'static str, Vec<f32>, (u32, u32), bool) {
    let idx = method % 4;
    let invert = idx < 2;
    if backend == 0 {
        let m = match idx {
            0 => OxiMethod::Sse,
            1 => OxiMethod::SseNormalized,
            2 => OxiMethod::Ccorr,
            _ => OxiMethod::CcorrNormalized,
        };
        let scores = oxi_match_template(search, template, m).expect("clamped template fits frame");
        let dims = scores.dimensions();
        ("oxipix (FFT)", scores.into_raw(), dims, invert)
    } else {
        let m = match idx {
            0 => MatchTemplateMethod::SumOfSquaredErrors,
            1 => MatchTemplateMethod::SumOfSquaredErrorsNormalized,
            2 => MatchTemplateMethod::CrossCorrelation,
            _ => MatchTemplateMethod::CrossCorrelationNormalized,
        };
        let scores = ip_match_template(search, template, m);
        let dims = scores.dimensions();
        ("imageproc", scores.into_raw(), dims, invert)
    }
}

/// Tracks `tmpl` inside `frame` once using `oxipix` FFT (`backend == 0`) or `imageproc` (`backend == 1`).
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn track_template_frame(
    frame: &[u8],
    fw: u32,
    fh: u32,
    tmpl: &[u8],
    tw: u32,
    th: u32,
    method: u32,
    backend: u32,
) -> TemplateTrackResult {
    let mut overlay_img = rgb(frame, fw, fh);
    if fw == 0 || fh == 0 || tw == 0 || th == 0 {
        let empty = rgba(overlay_img);
        return TemplateTrackResult {
            overlay: empty.clone(),
            heatmap: empty,
            readout: "empty frame or template".to_string(),
        };
    }

    let search = DynamicImage::ImageRgb8(overlay_img.clone()).to_luma8();
    let template = clamp_template(gray(tmpl, tw, th), fw, fh);
    let (eff_tw, eff_th) = template.dimensions();

    let (backend_name, raw_scores, score_dims, invert) =
        match_backend(&search, &template, method, backend);
    let (found, score) = best_score(&raw_scores, score_dims.0, invert);

    draw_rect_mut(
        &mut overlay_img,
        found,
        (eff_tw, eff_th),
        Rgb([255, 40, 40]),
        2,
    );
    paste_inset_mut(&mut overlay_img, &template, Rgb([255, 255, 255]));
    let heatmap_img = draw_score_heatmap(&raw_scores, score_dims, invert, found, (fw, fh));

    TemplateTrackResult {
        overlay: rgba(overlay_img),
        heatmap: rgba(heatmap_img),
        readout: format!(
            "{backend_name} · template {eff_tw}x{eff_th} -> found ({}, {}) · score {score:.4}",
            found.0, found.1
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{SIDE, assert_picture, pixels};
    use rstest::rstest;

    fn patch(x: u32, y: u32, w: u32, h: u32) -> Vec<u8> {
        let full = rgb(&pixels(), SIDE, SIDE);
        rgba(imageops::crop_imm(&full, x, y, w, h).to_image())
    }

    #[rstest]
    #[case(0)]
    #[case(1)]
    fn tracks_with_both_backends_across_all_methods(
        #[case] backend: u32,
        #[values(0, 1, 2, 3)] method: u32,
    ) {
        let frame = pixels();
        let tmpl = patch(6, 8, 8, 8);
        let res = track_template_frame(&frame, SIDE, SIDE, &tmpl, 8, 8, method, backend);
        assert_picture(&res.overlay());
        assert_picture(&res.heatmap());
        let text = res.readout();
        let expected_name = if backend == 0 {
            "oxipix (FFT)"
        } else {
            "imageproc"
        };
        assert!(text.starts_with(expected_name), "{text}");
        assert!(text.contains("template 8x8 -> found"), "{text}");
        if method != 2 {
            assert!(text.contains("found (6, 8)"), "{text}");
        }
    }

    #[rstest]
    #[case(0)]
    #[case(1)]
    fn clamps_template_larger_than_frame(#[case] backend: u32) {
        let frame = pixels();
        let big = vec![128u8; (30 * 28 * 4) as usize];
        let res = track_template_frame(&frame, SIDE, SIDE, &big, 30, 28, 3, backend);
        assert_picture(&res.overlay());
        assert_picture(&res.heatmap());
        assert!(
            res.readout().contains("template 24x24 -> found"),
            "{}",
            res.readout()
        );
    }

    #[test]
    fn handles_zero_sized_template_without_panicking() {
        let frame = pixels();
        let res = track_template_frame(&frame, SIDE, SIDE, &[], 0, 0, 3, 0);
        assert_picture(&res.overlay());
        assert_eq!(res.readout(), "empty frame or template");
    }
}
