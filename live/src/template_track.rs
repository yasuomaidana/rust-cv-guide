//! Unified template matching entry points for still images, video files, and live camera frames.

use crate::{gray, rgb, rgba};
use cvg_snippets::common::dim_gray;
use cvg_snippets::vis::draw_score_heatmap;
use image::{DynamicImage, GrayImage, imageops};
use oxipix::imgproc::template::Method as OxiMethod;
use wasm_bindgen::prelude::*;

#[allow(dead_code)]
#[path = "../../snippets/examples/imgproc_geom/template_matching.rs"]
mod imgproc_template_matching;

#[allow(dead_code)]
#[path = "../../snippets/examples/oxipix_imgproc/template_matching.rs"]
mod oxipix_template_matching;

/// Output of one backend's template match so JS can time each backend and overlay both boxes on one canvas.
#[wasm_bindgen]
pub struct TemplateMatchResult {
    found_x: u32,
    found_y: u32,
    score: f32,
    template_w: u32,
    template_h: u32,
    score_ox: u32,
    score_oy: u32,
    search_rgba: Vec<u8>,
    heatmap_rgba: Vec<u8>,
}

#[wasm_bindgen]
impl TemplateMatchResult {
    /// Matched top-left x coordinate inside the search image.
    pub fn found_x(&self) -> u32 {
        self.found_x
    }

    /// Matched top-left y coordinate inside the search image.
    pub fn found_y(&self) -> u32 {
        self.found_y
    }

    /// Raw score at the best match coordinate.
    pub fn score(&self) -> f32 {
        self.score
    }

    /// Effective template width after clamping to the frame.
    pub fn template_w(&self) -> u32 {
        self.template_w
    }

    /// Effective template height after clamping to the frame.
    pub fn template_h(&self) -> u32 {
        self.template_h
    }

    /// Horizontal offset where the score map sits inside the heatmap canvas.
    pub fn score_ox(&self) -> u32 {
        self.score_ox
    }

    /// Vertical offset where the score map sits inside the heatmap canvas.
    pub fn score_oy(&self) -> u32 {
        self.score_oy
    }

    /// Optional RGBA background image for the match canvas (empty when JS should reuse the live frame).
    pub fn search_rgba(&self) -> Vec<u8> {
        self.search_rgba.clone()
    }

    /// Optional false-colour RGBA score heatmap without a baked crosshair (empty when not requested).
    pub fn heatmap_rgba(&self) -> Vec<u8> {
        self.heatmap_rgba.clone()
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
            best = (((idx as u32) % width, (idx as u32) / width), val);
        }
    }
    best
}

fn prepare_search(
    frame: &[u8],
    fw: u32,
    fh: u32,
    brighten: i32,
    relit_blur: bool,
    with_preview: bool,
) -> (GrayImage, Vec<u8>) {
    if relit_blur {
        let search = imgproc_template_matching::relit(&gray(frame, fw, fh), brighten);
        let preview = if with_preview {
            rgba(dim_gray(&search, 2))
        } else {
            Vec::new()
        };
        return (search, preview);
    }
    let color = rgb(frame, fw, fh);
    if brighten != 0 {
        let lit = imageops::brighten(&color, brighten);
        let search = DynamicImage::ImageRgb8(lit.clone()).to_luma8();
        let preview = if with_preview { rgba(lit) } else { Vec::new() };
        (search, preview)
    } else {
        (DynamicImage::ImageRgb8(color).to_luma8(), Vec::new())
    }
}

fn empty_result() -> TemplateMatchResult {
    TemplateMatchResult {
        found_x: 0,
        found_y: 0,
        score: 0.0,
        template_w: 0,
        template_h: 0,
        score_ox: 0,
        score_oy: 0,
        search_rgba: Vec::new(),
        heatmap_rgba: Vec::new(),
    }
}

struct MatchRequest<'a> {
    frame: &'a [u8],
    fw: u32,
    fh: u32,
    tmpl: &'a [u8],
    tw: u32,
    th: u32,
    method: u32,
    brighten: i32,
    relit_blur: bool,
    with_heatmap: bool,
    with_preview: bool,
}

fn run_match(
    req: MatchRequest<'_>,
    score_fn: impl FnOnce(&GrayImage, &GrayImage, usize) -> (Vec<f32>, (u32, u32)),
) -> TemplateMatchResult {
    if req.fw == 0 || req.fh == 0 || req.tw == 0 || req.th == 0 {
        return empty_result();
    }
    let (search, search_rgba) = prepare_search(
        req.frame,
        req.fw,
        req.fh,
        req.brighten,
        req.relit_blur,
        req.with_preview,
    );
    let (template, _) = imgproc_template_matching::crop_template(
        &gray(req.tmpl, req.tw, req.th),
        0,
        0,
        req.tw,
        req.th,
    );
    let (template_w, template_h) = template.dimensions();
    let template = if template_w > req.fw || template_h > req.fh {
        imageops::crop_imm(
            &template,
            0,
            0,
            template_w.min(req.fw),
            template_h.min(req.fh),
        )
        .to_image()
    } else {
        template
    };
    let (eff_tw, eff_th) = template.dimensions();
    let idx = (req.method % 4) as usize;
    let invert = idx < 2;
    let (raw_scores, score_dims) = score_fn(&search, &template, idx);
    let ((found_x, found_y), score) = best_score(&raw_scores, score_dims.0, invert);
    let score_ox = req.fw.saturating_sub(score_dims.0) / 2;
    let score_oy = req.fh.saturating_sub(score_dims.1) / 2;
    let heatmap_rgba = if req.with_heatmap {
        rgba(draw_score_heatmap(
            &raw_scores,
            score_dims,
            invert,
            None,
            (req.fw, req.fh),
        ))
    } else {
        Vec::new()
    };
    TemplateMatchResult {
        found_x,
        found_y,
        score,
        template_w: eff_tw,
        template_h: eff_th,
        score_ox,
        score_oy,
        search_rgba,
        heatmap_rgba,
    }
}

/// Runs `imageproc` template matching (supporting an optional inscribed elliptical mask).
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn match_template_imageproc(
    frame: &[u8],
    fw: u32,
    fh: u32,
    tmpl: &[u8],
    tw: u32,
    th: u32,
    method: u32,
    brighten: i32,
    relit_blur: u32,
    masked: u32,
    with_heatmap: u32,
    with_preview: u32,
) -> TemplateMatchResult {
    let req = MatchRequest {
        frame,
        fw,
        fh,
        tmpl,
        tw,
        th,
        method,
        brighten,
        relit_blur: relit_blur != 0,
        with_heatmap: with_heatmap != 0,
        with_preview: with_preview != 0,
    };
    run_match(req, |search, template, idx| {
        let chosen = imgproc_template_matching::METHODS[idx];
        let scores = imgproc_template_matching::match_scores(search, template, chosen, masked != 0);
        let dims = scores.dimensions();
        (scores.into_raw(), dims)
    })
}

/// Runs FFT-accelerated `oxipix` template matching (unmasked methods 0 to 3).
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn match_template_oxipix(
    frame: &[u8],
    fw: u32,
    fh: u32,
    tmpl: &[u8],
    tw: u32,
    th: u32,
    method: u32,
    brighten: i32,
    relit_blur: u32,
    with_heatmap: u32,
    with_preview: u32,
) -> TemplateMatchResult {
    let req = MatchRequest {
        frame,
        fw,
        fh,
        tmpl,
        tw,
        th,
        method,
        brighten,
        relit_blur: relit_blur != 0,
        with_heatmap: with_heatmap != 0,
        with_preview: with_preview != 0,
    };
    run_match(req, |search, template, idx| {
        let chosen: OxiMethod = oxipix_template_matching::METHODS[idx];
        let scores = oxipix_template_matching::match_scores(search, template, chosen);
        let dims = scores.dimensions();
        (scores.into_raw(), dims)
    })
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
    #[case(0, 0, 0, 1, 1)]
    #[case(3, 50, 1, 1, 1)]
    #[case(3, 50, 1, 0, 0)]
    #[case(3, 50, 0, 0, 0)]
    fn matches_with_both_backends_and_modes(
        #[case] method: u32,
        #[case] brighten: i32,
        #[case] relit_blur: u32,
        #[case] with_heatmap: u32,
        #[case] with_preview: u32,
    ) {
        let frame = pixels();
        let tmpl = patch(6, 8, 8, 8);
        let ip = match_template_imageproc(
            &frame,
            SIDE,
            SIDE,
            &tmpl,
            8,
            8,
            method,
            brighten,
            relit_blur,
            0,
            with_heatmap,
            with_preview,
        );
        let oxi = match_template_oxipix(
            &frame,
            SIDE,
            SIDE,
            &tmpl,
            8,
            8,
            method,
            brighten,
            relit_blur,
            with_heatmap,
            with_preview,
        );
        assert_eq!((ip.template_w(), ip.template_h()), (8, 8));
        assert_eq!((oxi.template_w(), oxi.template_h()), (8, 8));
        assert_eq!((ip.found_x(), ip.found_y()), (oxi.found_x(), oxi.found_y()));
        assert_eq!(
            (ip.score_ox(), ip.score_oy()),
            (oxi.score_ox(), oxi.score_oy())
        );
        assert!(
            (ip.score() - oxi.score()).abs() < 1e-1,
            "{} vs {}",
            ip.score(),
            oxi.score()
        );
        if with_heatmap != 0 {
            assert_picture(&ip.heatmap_rgba());
            assert_picture(&oxi.heatmap_rgba());
        } else {
            assert!(ip.heatmap_rgba().is_empty() && oxi.heatmap_rgba().is_empty());
        }
        if with_preview != 0 && (relit_blur != 0 || brighten != 0) {
            assert_picture(&ip.search_rgba());
            assert_picture(&oxi.search_rgba());
        } else {
            assert!(ip.search_rgba().is_empty() && oxi.search_rgba().is_empty());
        }
    }

    #[test]
    fn handles_masked_oversized_and_empty_inputs() {
        let frame = pixels();
        let big = vec![128u8; (30 * 28 * 4) as usize];
        let ip = match_template_imageproc(&frame, SIDE, SIDE, &big, 30, 28, 3, 25, 1, 1, 1, 1);
        let oxi = match_template_oxipix(&frame, SIDE, SIDE, &big, 30, 28, 3, 25, 1, 1, 1);
        assert_eq!((ip.template_w(), ip.template_h()), (24, 24));
        assert_eq!((oxi.template_w(), oxi.template_h()), (24, 24));
        assert_picture(&ip.heatmap_rgba());
        assert_picture(&oxi.search_rgba());

        let empty = match_template_oxipix(&frame, SIDE, SIDE, &[], 0, 0, 3, 0, 0, 1, 1);
        assert_eq!((empty.template_w(), empty.template_h()), (0, 0));
        assert!(empty.heatmap_rgba().is_empty());
        assert_eq!(empty.found_x(), 0);
        assert_eq!(empty.found_y(), 0);
        assert_eq!(empty.score(), 0.0);
        assert_eq!(empty.score_ox(), 0);
        assert_eq!(empty.score_oy(), 0);
        assert!(empty.search_rgba().is_empty());
    }
}
