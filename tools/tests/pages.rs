//! Hand-written pages that show a compiled file must show it as it is.

use rstest::rstest;
use std::path::Path;

#[rstest]
#[case(
    "website/docs/gpu-one-vs-chain.md",
    "comparisons/opencv/src/chain/example.rs"
)]
fn the_page_shows_the_compiled_file(#[case] page: &str, #[case] source: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let read = |path: &str| std::fs::read_to_string(root.join(path)).unwrap();
    assert!(
        read(page).contains(&read(source)),
        "{page} differs from {source}"
    );
}
