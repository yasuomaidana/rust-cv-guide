//! Tests for `examples/oxipix_imgproc/template_matching.rs`: parity with `imgproc_geom/template_matching.rs`.

#![allow(dead_code)]

#[path = "../../examples/imgproc_geom/template_matching.rs"]
mod ip;
#[path = "../../examples/oxipix_imgproc/template_matching.rs"]
mod oxi;

use cvg_snippets::common::gray_sample;
use oxipix::imgproc::template::Method;
use rstest::rstest;

#[rstest]
#[case::sse(0, true)]
#[case::sse_normed(1, true)]
#[case::ccorr(2, false)]
#[case::ccorr_normed(3, true)]
fn finds_exact_corner_in_untouched_image(#[case] idx: usize, #[case] exact: bool) {
    let photo = gray_sample("chelsea.png");
    let (template, corner) = oxi::cut_patch(&photo, oxi::SIZE);
    let found = oxi::best_match(&photo, &template, oxi::METHODS[idx]);
    assert_eq!(found == corner, exact, "{found:?} vs {corner:?}");
}

#[test]
fn ccorr_normed_survives_brightness_shift() {
    let photo = gray_sample("chelsea.png");
    let (template, corner) = oxi::cut_patch(&photo, oxi::SIZE);
    let search = oxi::relit(&photo, oxi::BRIGHTEN);
    let found = oxi::best_match(&search, &template, Method::CcorrNormalized);
    assert!(
        found.0.abs_diff(corner.0) <= 2 && found.1.abs_diff(corner.1) <= 2,
        "{found:?} vs {corner:?}"
    );
}

#[rstest]
#[case::sse(0)]
#[case::sse_normed(1)]
#[case::ccorr(2)]
#[case::ccorr_normed(3)]
fn agrees_with_imageproc_scores_and_matches(#[case] idx: usize) {
    let photo = gray_sample("chelsea.png");
    let (template, _) = oxi::cut_patch(&photo, oxi::SIZE);
    let search = oxi::relit(&photo, oxi::BRIGHTEN);
    let oxi_scores = oxi::match_scores(&search, &template, oxi::METHODS[idx]);
    let ip_scores = ip::match_scores(&search, &template, ip::METHODS[idx], false);
    assert_eq!(oxi_scores.dimensions(), ip_scores.dimensions());

    let scale = ip_scores
        .as_raw()
        .iter()
        .fold(1.0f32, |acc, v| acc.max(v.abs()));
    for (o, p) in oxi_scores.as_raw().iter().zip(ip_scores.as_raw()) {
        assert!(
            (o - p).abs() <= 5e-4 * scale,
            "method {idx}: oxipix {o} vs imageproc {p} (scale {scale})"
        );
    }

    let oxi_best = oxi::best_match_in(&oxi_scores, oxi::METHODS[idx]).0;
    let ip_best = ip::best_match_in(&ip_scores, ip::METHODS[idx]).0;
    assert_eq!(oxi_best, ip_best, "method {idx} best match differs");
}

#[test]
fn report_matches_expected_output() {
    assert_eq!(
        oxi::report(),
        "template = (205, 100)\nsse = (308, 109)\nsse_normed = (309, 109)\nccorr = (411, 235)\nccorr_normed = (204, 100)"
    );
    oxi::main();
}
