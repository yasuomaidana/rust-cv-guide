//! Tests for `examples/oxipix_features/orb_match.rs`; the page prints exactly what `report()` returns.

#[allow(dead_code)]
#[path = "../../examples/oxipix_features/brief_match.rs"]
mod brief_match;
#[path = "../../examples/oxipix_features/orb_match.rs"]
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
        "building: shift=(12, 7) inliers=132/210\nastronaut: shift=(12, 7) inliers=142/211\nchelsea: shift=(12, 7) inliers=133/190\ncoins: shift=(12, 7) inliers=105/190\nbuilding: turned 30 degrees, correct=106/140\nastronaut: turned 30 degrees, correct=122/132\nchelsea: turned 30 degrees, correct=102/103\ncoins: turned 30 degrees, correct=112/117"
    );
    example::main();
}

#[rstest]
fn small_or_flat_images_give_nothing_to_match(#[values(20, 64)] side: u32) {
    let flat = GrayImage::from_pixel(side, side, Luma([128]));
    assert_eq!(example::extract_orb(&flat, 20, 50).1.len(), 0);
    assert_eq!(
        example::match_two(&flat, &flat, 20, 50, 32),
        (None, Vec::new())
    );
}

#[test]
fn a_shifted_view_matches_with_its_shift() {
    let photo = gray_sample("chelsea.png");
    let (best, _) = example::match_two(&photo, &shifted_view(&photo, 5, 3, 0), 20, 250, 32);
    assert_eq!(best.map(|(shift, _)| shift), Some((5, 3)));
}

/// ORB keeps most of its matches where the turn sends them; FAST + BRIEF, whose tests do not turn with the
/// picture, has none left from 30 degrees on.
#[rstest]
fn orb_matches_survive_a_turn_and_fast_brief_does_not(
    #[values("building.jpg", "chelsea.png", "coins.png")] file: &str,
    #[values(30.0, 90.0)] degrees: f32,
) {
    let photo = gray_sample(file);
    let settings = (20, 250, 32);
    let (correct, matches) = match_turned(&photo, degrees, example::match_two, settings);
    assert!(
        correct >= 85 && correct * 4 >= matches.len() * 3,
        "ORB {correct}/{}",
        matches.len()
    );
    let (lost, _) = match_turned(&photo, degrees, brief_match::match_two, settings);
    assert_eq!(lost, 0, "FAST + BRIEF");
}

#[test]
fn descriptors_go_with_their_keypoints() {
    let (keypoints, descriptors) = example::extract_orb(&gray_sample("building.jpg"), 20, 250);
    assert_eq!(keypoints.len(), descriptors.len());
    assert!(descriptors.windows(2).any(|w| w[0] != w[1]));
}
