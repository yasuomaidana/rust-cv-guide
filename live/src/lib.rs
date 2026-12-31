//! Browser entry points for the guide's live examples.
//!
//! Each function runs the same code the page shows (`snippets/examples/<group>/<name>.rs`) on RGBA pixels from a canvas and
//! returns RGBA pixels to draw. Choices such as "which filter" arrive as small integers from the page's controls. The
//! modules mirror the groups under `snippets/examples/`.

use cvg_snippets::common::{
    FeatureAlgorithm, Outlines, draw_outlines, draw_points, ink_mask, invoice_quad,
};
use cvg_snippets::rotate::{match_turned, rotated_view};
use cvg_snippets::vis::{ConsensusResult, Matcher, TaggedMatch, draw_matches, shifted_view};
use image::{DynamicImage, GrayImage, RgbImage};
use std::cell::RefCell;

mod app;
mod basics;
mod color;
mod edges;
mod features;
mod filters;
mod geom;
mod morph;
mod oxipix;
mod template_track;

/// How different two levels may be and still mix in the bilateral filter, for both implementations.
const BILATERAL_SIGMA_COLOR: f32 = 30.0;

fn rgb(pixels: &[u8], width: u32, height: u32) -> RgbImage {
    let channels = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| [p[0], p[1], p[2]]);
    RgbImage::from_raw(width, height, channels.collect()).expect("width * height RGBA pixels")
}

fn gray(pixels: &[u8], width: u32, height: u32) -> GrayImage {
    DynamicImage::ImageRgb8(rgb(pixels, width, height)).to_luma8()
}

fn rgba(picture: impl Into<DynamicImage>) -> Vec<u8> {
    picture.into().to_rgba8().into_raw()
}

/// The grey input with the outlines `trace` finds in its brightness mask at `level` drawn on it.
fn outlined(
    pixels: &[u8],
    width: u32,
    height: u32,
    level: u32,
    trace: impl Fn(&GrayImage) -> Outlines,
) -> Vec<u8> {
    let grey = gray(pixels, width, height);
    let outlines = trace(&ink_mask(&grey, level.min(255) as u8));
    rgba(draw_outlines(&grey, &outlines))
}

type FeatureFinder = fn(&GrayImage, FeatureAlgorithm, u8, usize) -> Vec<(f32, f32)>;

/// The grey input with a cross on each keypoint `find(grey, algo, threshold, max)` returns.
fn marked(
    pixels: &[u8],
    width: u32,
    height: u32,
    algo: u32,
    threshold: u32,
    max: u32,
    find: FeatureFinder,
) -> Vec<u8> {
    let grey = gray(pixels, width, height);
    let points = find(
        &grey,
        FeatureAlgorithm::from_index(algo),
        threshold.min(255) as u8,
        max as usize,
    );
    rgba(draw_points(&grey, &points))
}

/// Runs erosion (`kind` 0) or dilation on an Otsu mask from `pixels`.
fn morph_op(
    pixels: &[u8],
    width: u32,
    height: u32,
    kind: u32,
    radius: u32,
    (mask_fn, shrink_fn, grow_fn): cvg_snippets::common::MorphOps,
) -> Vec<u8> {
    let mask = mask_fn(&gray(pixels, width, height));
    let radius = radius.min(255) as u8;
    rgba(match kind {
        0 => shrink_fn(&mask, radius),
        _ => grow_fn(&mask, radius),
    })
}

/// Runs Sobel x (`kind` 0), y (`kind` 1), or gradient magnitude on `pixels`.
fn sobel_op(
    pixels: &[u8],
    width: u32,
    height: u32,
    kind: u32,
    (gx, gy, mag): cvg_snippets::common::SobelOps,
) -> Vec<u8> {
    let image = gray(pixels, width, height);
    rgba(match kind {
        0 => gx(&image),
        1 => gy(&image),
        _ => mag(&image),
    })
}

/// The picture with the invoice quad (pulled `shrink` of the way to its centre) straightened by `unwarp`.
fn straightened(
    pixels: &[u8],
    width: u32,
    height: u32,
    shrink: f32,
    unwarp: impl Fn(&RgbImage, &[(f32, f32); 4]) -> RgbImage,
) -> Vec<u8> {
    let photo = rgb(pixels, width, height);
    rgba(unwarp(&photo, &invoice_quad(width, height, shrink)))
}

/// Single-entry cache keyed by equality so back-to-back image and readout exports share work.
pub(crate) struct LastCache<K, V>(RefCell<Option<(K, V)>>);

impl<K: PartialEq, V> LastCache<K, V> {
    pub(crate) const fn new() -> Self {
        Self(RefCell::new(None))
    }

    pub(crate) fn get_or_compute<R>(
        &self,
        key: K,
        compute: impl FnOnce() -> V,
        use_val: impl FnOnce(&V) -> R,
    ) -> R {
        let mut slot = self.0.borrow_mut();
        if let Some((cached_key, cached_val)) = slot.as_ref()
            && *cached_key == key
        {
            return use_val(cached_val);
        }
        let val = compute();
        let (_, stored) = slot.insert((key, val));
        use_val(stored)
    }
}

#[derive(PartialEq)]
struct ShiftedKey {
    label: &'static str,
    pixels: Vec<u8>,
    width: u32,
    height: u32,
    dx: u32,
    dy: u32,
    max_dist: u32,
}

struct ShiftedEntry {
    left: GrayImage,
    right: GrayImage,
    consensus: ConsensusResult,
}

#[derive(PartialEq)]
struct TurnedKey {
    label: &'static str,
    pixels: Vec<u8>,
    width: u32,
    height: u32,
    degrees_bits: u32,
    max_dist: u32,
}

struct TurnedEntry {
    left: GrayImage,
    correct: usize,
    pairs: Vec<TaggedMatch>,
}

thread_local! {
    static LAST_SHIFTED: LastCache<ShiftedKey, ShiftedEntry> = const { LastCache::new() };
    static LAST_TURNED: LastCache<TurnedKey, TurnedEntry> = const { LastCache::new() };
}

/// The grey picture and a cropped copy of it shifted by `(dx, dy)`.
fn shifted_pair(
    pixels: &[u8],
    width: u32,
    height: u32,
    dx: u32,
    dy: u32,
) -> (GrayImage, GrayImage) {
    let left = gray(pixels, width, height);
    let right = shifted_view(&left, dx, dy, 0);
    (left, right)
}

fn with_shifted<R>(
    pixels: &[u8],
    width: u32,
    height: u32,
    (dx, dy): (u32, u32),
    max_dist: u32,
    (label, matcher): NamedMatcher,
    use_val: impl FnOnce(&ShiftedEntry) -> R,
) -> R {
    let key = ShiftedKey {
        label,
        pixels: pixels.to_vec(),
        width,
        height,
        dx,
        dy,
        max_dist,
    };
    LAST_SHIFTED.with(|cache| {
        cache.get_or_compute(
            key,
            || {
                let (left, right) = shifted_pair(pixels, width, height, dx, dy);
                let consensus = matcher(&left, &right, 20, 250, max_dist);
                ShiftedEntry {
                    left,
                    right,
                    consensus,
                }
            },
            use_val,
        )
    })
}

fn with_turned<R>(
    pixels: &[u8],
    width: u32,
    height: u32,
    degrees: f32,
    max_dist: u32,
    (label, matcher): NamedMatcher,
    use_val: impl FnOnce(&TurnedEntry) -> R,
) -> R {
    let key = TurnedKey {
        label,
        pixels: pixels.to_vec(),
        width,
        height,
        degrees_bits: degrees.to_bits(),
        max_dist,
    };
    LAST_TURNED.with(|cache| {
        cache.get_or_compute(
            key,
            || {
                let left = gray(pixels, width, height);
                let (correct, pairs) = match_turned(&left, degrees, matcher, (20, 250, max_dist));
                TurnedEntry {
                    left,
                    correct,
                    pairs,
                }
            },
            use_val,
        )
    })
}

/// Side-by-side feature matches between `pixels` and a cropped copy shifted by `(dx, dy)`.
fn matched_shifted(
    pixels: &[u8],
    width: u32,
    height: u32,
    dx: u32,
    dy: u32,
    max_dist: u32,
    chosen: NamedMatcher,
) -> Vec<u8> {
    with_shifted(pixels, width, height, (dx, dy), max_dist, chosen, |entry| {
        rgba(draw_matches(
            &entry.left,
            &entry.right,
            &entry.consensus.1,
            (width, height),
        ))
    })
}

/// Generates the five `#[wasm_bindgen]` feature-matching entry points for a backend's `select_matcher`.
macro_rules! feature_match_exports {
    (
        select = $select:ident,
        shifted = $shifted:ident,
        pair = $pair:ident,
        readout = $readout:ident,
        turned = $turned:ident,
        turned_readout = $turned_readout:ident,
    ) => {
        /// Descriptor matches against a copy cropped by `(dx, dy)` (`algo`: 0 = FAST+BRIEF, 1 = ORB).
        #[wasm_bindgen]
        pub fn $shifted(p: &[u8], w: u32, h: u32, algo: u32, dx: u32, dy: u32, d: u32) -> Vec<u8> {
            crate::matched_shifted(p, w, h, dx, dy, d, $select(algo))
        }

        /// Descriptor matches between two separate images `a` and `b` (`algo`: 0 = FAST+BRIEF, 1 = ORB).
        #[wasm_bindgen]
        pub fn $pair(a: &[u8], b: &[u8], w: u32, h: u32, algo: u32, d: u32) -> Vec<u8> {
            let (_, matcher) = $select(algo);
            crate::matched_pair(a, b, w, h, d, matcher)
        }

        /// Text summary of matching on the shifted view (`algo`: 0 = FAST+BRIEF, 1 = ORB).
        #[wasm_bindgen]
        pub fn $readout(p: &[u8], w: u32, h: u32, algo: u32, dx: u32, dy: u32, d: u32) -> String {
            crate::readout_shifted_by(p, w, h, dx, dy, d, $select(algo))
        }

        /// Matches against a copy turned by `degrees` (`algo`: 0 = FAST+BRIEF, 1 = ORB).
        #[wasm_bindgen]
        pub fn $turned(p: &[u8], w: u32, h: u32, algo: u32, degrees: f32, d: u32) -> Vec<u8> {
            crate::matched_turned(p, w, h, degrees, d, $select(algo))
        }

        /// Text summary of matching on the turned view (`algo`: 0 = FAST+BRIEF, 1 = ORB).
        #[wasm_bindgen]
        pub fn $turned_readout(
            p: &[u8],
            w: u32,
            h: u32,
            algo: u32,
            degrees: f32,
            d: u32,
        ) -> String {
            crate::readout_turned_by(p, w, h, degrees, d, $select(algo))
        }
    };
}
pub(crate) use feature_match_exports;

type NamedMatcher = (&'static str, Matcher);

/// One line on the consensus shift of `chosen` on a shifted copy of `pixels`.
fn readout_shifted_by(
    p: &[u8],
    w: u32,
    h: u32,
    dx: u32,
    dy: u32,
    d: u32,
    chosen: NamedMatcher,
) -> String {
    let label = chosen.0;
    with_shifted(p, w, h, (dx, dy), d, chosen, |entry| {
        match entry.consensus {
            (Some((shift, inliers)), ref pairs) => {
                format!(
                    "{label}: shift {shift:?}, {inliers}/{} inliers",
                    pairs.len()
                )
            }
            (None, _) => format!("{label}: no matches"),
        }
    })
}

/// One line on how many matches of `chosen` land where turning `pixels` by `degrees` puts them.
fn readout_turned_by(
    p: &[u8],
    w: u32,
    h: u32,
    degrees: f32,
    d: u32,
    chosen: NamedMatcher,
) -> String {
    let label = chosen.0;
    with_turned(p, w, h, degrees, d, chosen, |entry| {
        format!(
            "{label}: {}/{} matches where the turn puts them",
            entry.correct,
            entry.pairs.len()
        )
    })
}

/// Side-by-side feature matches between two distinct images of the same canvas size.
fn matched_pair(
    first: &[u8],
    second: &[u8],
    width: u32,
    height: u32,
    max_dist: u32,
    matcher: Matcher,
) -> Vec<u8> {
    let left = gray(first, width, height);
    let right = gray(second, width, height);
    let (_, pairs) = matcher(&left, &right, 20, 250, max_dist);
    rgba(draw_matches(&left, &right, &pairs, (width, height)))
}

/// The picture and its copy turned by `degrees` side by side, with the matches `matcher` finds: green where the
/// turn sends their first point, red elsewhere.
fn matched_turned(
    pixels: &[u8],
    width: u32,
    height: u32,
    degrees: f32,
    max_dist: u32,
    chosen: NamedMatcher,
) -> Vec<u8> {
    with_turned(pixels, width, height, degrees, max_dist, chosen, |entry| {
        let right = rotated_view(&entry.left, degrees);
        rgba(draw_matches(
            &entry.left,
            &right,
            &entry.pairs,
            (width, height),
        ))
    })
}

#[cfg(test)]
mod testing {
    use super::rgba;
    use cvg_snippets::common::gradient;

    pub const SIDE: u32 = 24;

    pub fn pixels() -> Vec<u8> {
        rgba(gradient(SIDE, SIDE))
    }

    pub fn assert_picture(output: &[u8]) {
        assert_eq!(output.len(), (SIDE * SIDE * 4) as usize);
        assert!(output.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
    }

    type TurnedPicture = fn(&[u8], u32, u32, u32, f32, u32) -> Vec<u8>;
    type TurnedReadout = fn(&[u8], u32, u32, u32, f32, u32) -> String;

    /// A turned-view export and its readout run on the flat test picture, where nothing matches.
    pub fn assert_turned(picture: TurnedPicture, readout: TurnedReadout, algo: u32, label: &str) {
        assert_picture(&picture(&pixels(), SIDE, SIDE, algo, 30.0, 32));
        let text = readout(&pixels(), SIDE, SIDE, algo, 30.0, 32);
        assert_eq!(
            text,
            format!("{label}: 0/0 matches where the turn puts them")
        );
    }

    #[test]
    fn last_cache_reuses_matching_key_and_invalidates_on_change() {
        let cache: super::LastCache<u32, u32> = super::LastCache::new();
        let calls = std::cell::Cell::new(0);
        let fetch = |key: u32| {
            cache.get_or_compute(
                key,
                || {
                    calls.set(calls.get() + 1);
                    key * 10
                },
                |val| *val,
            )
        };
        assert_eq!(fetch(2), 20);
        assert_eq!(fetch(2), 20);
        assert_eq!(calls.get(), 1);
        assert_eq!(fetch(3), 30);
        assert_eq!(calls.get(), 2);
    }
}
