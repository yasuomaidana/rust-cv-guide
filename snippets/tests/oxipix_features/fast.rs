//! Tests for `examples/oxipix_features/fast.rs`; the page prints exactly what `report()` returns.

#[path = "../../examples/oxipix_features/fast.rs"]
mod example;

use cvg_snippets::common::gray_sample;
use image::GrayImage;
use rstest::rstest;

#[test]
fn prints_the_numbers_shown_on_the_page() {
    assert_eq!(
        example::report(),
        "raw = 19164\ncorners = 3928\nkept = 300\ndescriptor_ready = 300"
    );
    example::main();
}

#[rstest]
#[case(0)]
#[case(1)]
fn both_algorithms_respect_the_cap_and_handle_flat_images(#[case] algo: u32) {
    let algo = example::Algorithm::from_index(algo);
    assert!(example::detect(&GrayImage::new(16, 16), algo, 20, 50).is_empty());
    let photo = gray_sample("building.jpg");
    assert_eq!(example::detect(&photo, algo, 20, 10).len(), 10);
}

#[test]
fn descriptor_ready_keypoints_leave_room_for_the_patch() {
    let photo = gray_sample("building.jpg");
    let (w, h) = (photo.width() as f32, photo.height() as f32);
    let ready = example::descriptor_ready(&photo, 20, usize::MAX);
    assert!(!ready.is_empty());
    assert!(
        ready
            .iter()
            .all(|&(x, y)| x >= 17.0 && y >= 17.0 && x + 17.0 <= w && y + 17.0 <= h)
    );
}
