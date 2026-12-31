//! Browser entry points for the guide's live examples.
//!
//! Each function runs the same code the page shows (`snippets/examples/<group>/<name>.rs`) on RGBA pixels from a canvas and
//! returns RGBA pixels to draw. Choices such as "which filter" arrive as small integers from the page's controls. The
//! modules mirror the groups under `snippets/examples/`.

use cvg_snippets::common::{
    FeatureAlgorithm, Outlines, draw_outlines, draw_points, ink_mask, invoice_quad,
};
use cvg_snippets::rotate::{match_turned, match_turned_view, rotated_view};
use cvg_snippets::vis::{Matcher, draw_matches, shifted_view};
use image::{DynamicImage, GrayImage, RgbImage};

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

/// Runs Sobel x (`kind` 0), y (`kind` 1), Euclidean magnitude (`kind` 2), or OpenCV 50/50 blend on `pixels`.
fn sobel_op(
    pixels: &[u8],
    width: u32,
    height: u32,
    kind: u32,
    (gx, gy, mag, blend): cvg_snippets::common::SobelOps,
) -> Vec<u8> {
    let image = gray(pixels, width, height);
    rgba(match kind {
        0 => gx(&image),
        1 => gy(&image),
        2 => mag(&image),
        _ => blend(&image),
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

/// Side-by-side feature matches between `pixels` and a cropped copy shifted by `(dx, dy)`.
fn matched_shifted(
    pixels: &[u8],
    width: u32,
    height: u32,
    dx: u32,
    dy: u32,
    max_dist: u32,
    matcher: Matcher,
) -> Vec<u8> {
    let (left, right) = shifted_pair(pixels, width, height, dx, dy);
    let (_, pairs) = matcher(&left, &right, 20, 250, max_dist);
    rgba(draw_matches(&left, &right, &pairs, (width, height)))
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
            let (_, matcher) = $select(algo);
            crate::matched_shifted(p, w, h, dx, dy, d, matcher)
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
            let (_, matcher) = $select(algo);
            crate::matched_turned(p, w, h, degrees, d, matcher)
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
    (label, matcher): NamedMatcher,
) -> String {
    match_readout(label, shifted_pair(p, w, h, dx, dy), d, matcher)
}

/// One line on how many matches of `chosen` land where turning `pixels` by `degrees` puts them.
fn readout_turned_by(
    p: &[u8],
    w: u32,
    h: u32,
    degrees: f32,
    d: u32,
    (label, matcher): NamedMatcher,
) -> String {
    turn_readout(label, &gray(p, w, h), degrees, d, matcher)
}

/// One line on the shift most matches agree on, prefixed by `label`.
fn match_readout(
    label: &str,
    (left, right): (GrayImage, GrayImage),
    max_dist: u32,
    matcher: Matcher,
) -> String {
    match matcher(&left, &right, 20, 250, max_dist) {
        (Some((shift, inliers)), pairs) => {
            format!(
                "{label}: shift {shift:?}, {inliers}/{} inliers",
                pairs.len()
            )
        }
        (None, _) => format!("{label}: no matches"),
    }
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
    matcher: Matcher,
) -> Vec<u8> {
    let left = gray(pixels, width, height);
    let right = rotated_view(&left, degrees);
    let (_, pairs) = match_turned_view(&left, &right, degrees, matcher, (20, 250, max_dist));
    rgba(draw_matches(&left, &right, &pairs, (width, height)))
}

/// One line on how many matches against the copy turned by `degrees` land where the turn puts them.
fn turn_readout(
    label: &str,
    grey: &GrayImage,
    degrees: f32,
    max_dist: u32,
    matcher: Matcher,
) -> String {
    let (correct, pairs) = match_turned(grey, degrees, matcher, (20, 250, max_dist));
    format!(
        "{label}: {correct}/{} matches where the turn puts them",
        pairs.len()
    )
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
}
