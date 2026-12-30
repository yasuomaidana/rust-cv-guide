//! Tests for `examples/features/brief_match.rs`; the page prints exactly what `report()` returns.

#[path = "../../examples/features/brief_match.rs"]
mod example;

use cvg_snippets::common::gray_sample;
use cvg_snippets::rotate::match_turned;
use cvg_snippets::vis::shifted_view;
use image::{GrayImage, Luma};
use rstest::rstest;

#[test]
fn prints_the_numbers_shown_on_the_page() {
    assert_eq!(
        example::report(),
        "building: shift=(12, 7) inliers=220/221\nastronaut: shift=(12, 7) inliers=248/248\nchelsea: shift=(12, 7) inliers=233/233\ncoins: shift=(12, 7) inliers=242/246"
    );
}

#[test]
fn main_prints_the_report() {
    example::main();
}

#[test]
fn small_or_border_only_images_return_no_descriptors() {
    let tiny = GrayImage::from_pixel(20, 20, Luma([128]));
    assert!(example::extract_brief(&tiny, 20, 50).is_empty());
    assert!(example::extract_orb(&tiny, 20, 50).is_empty());
    let flat = GrayImage::from_pixel(64, 64, Luma([128]));
    assert!(example::extract_brief(&flat, 20, 50).is_empty());
    assert!(example::extract_orb(&flat, 20, 50).is_empty());
}

#[rstest]
#[case("building.jpg")]
#[case("chelsea.png")]
fn orb_recovers_shift_and_beats_brief_on_turned_view(#[case] sample: &str) {
    let photo = gray_sample(sample);
    let shifted = shifted_view(&photo, 12, 7, 0);
    let (best, shift_pairs) = example::match_two_orb(
        &photo,
        &shifted,
        example::THRESHOLD,
        example::MAX,
        example::MAX_DIST,
    );
    let (shift, inliers) = best.expect("ORB should find shift consensus");
    eprintln!(
        "{sample}: orb shift={shift:?} inliers={inliers}/{}",
        shift_pairs.len()
    );
    assert_eq!(shift, (12, 7));
    assert!(inliers >= 50, "expected >= 50 shift inliers, got {inliers}");

    let settings = (example::THRESHOLD, example::MAX, example::MAX_DIST);
    let (orb_ok, orb_all) = match_turned(&photo, 30.0, example::match_two_orb, settings);
    let (brief_ok, brief_all) = match_turned(&photo, 30.0, example::match_two, settings);
    eprintln!(
        "{sample}: turned 30° orb={orb_ok}/{} brief={brief_ok}/{}",
        orb_all.len(),
        brief_all.len()
    );
    assert!(
        orb_ok > brief_ok,
        "expected rotated BRIEF ({orb_ok}) to beat plain FAST+BRIEF ({brief_ok}) on 30° turn"
    );
}
