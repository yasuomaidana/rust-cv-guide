//! A turned copy of a picture, and the check that a match lands where the turn sends its first point: the
//! test that tells a rotation-invariant matcher (ORB) from one that is not (FAST + BRIEF).

use crate::vis::{MATCH_SAMPLES, Matcher, Point2, TaggedMatch};
use image::{GrayImage, Luma};

/// How far, in pixels, a matched point may lie from where the turn sends it and still count as correct.
pub const TURN_TOLERANCE: f32 = 4.0;

/// Where turning by `degrees` (clockwise on screen) about the centre of a `size` picture sends `p`.
pub fn rotate_point((x, y): Point2, (w, h): (u32, u32), degrees: f32) -> Point2 {
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
    let (s, c) = degrees.to_radians().sin_cos();
    let (dx, dy) = (x - cx, y - cy);
    (cx + c * dx - s * dy, cy + s * dx + c * dy)
}

/// `grey` turned by `degrees` about its centre, with the same size: each pixel takes the nearest source pixel,
/// and what comes from outside the picture is black.
pub fn rotated_view(grey: &GrayImage, degrees: f32) -> GrayImage {
    let size = grey.dimensions();
    GrayImage::from_fn(size.0, size.1, |x, y| {
        let (sx, sy) = rotate_point((x as f32, y as f32), size, -degrees);
        let (sx, sy) = (sx.round(), sy.round());
        let inside = sx >= 0.0 && sy >= 0.0;
        let source = inside.then(|| grey.get_pixel_checked(sx as u32, sy as u32));
        source.flatten().copied().unwrap_or(Luma([0]))
    })
}

/// Matches `grey` with a pre-rotated copy `turned` turned by `degrees`, then tags each match with whether its second
/// point lies within [`TURN_TOLERANCE`] of where the turn sends its first point; returns the count of those and the matches.
pub fn match_turned_view(
    grey: &GrayImage,
    turned: &GrayImage,
    degrees: f32,
    matcher: Matcher,
    (threshold, max, max_dist): (u8, usize, u32),
) -> (usize, Vec<TaggedMatch>) {
    let (_, matches) = matcher(grey, turned, threshold, max, max_dist);
    let tagged: Vec<TaggedMatch> = matches
        .into_iter()
        .map(|(a, b, _)| {
            let (ex, ey) = rotate_point(a, grey.dimensions(), degrees);
            (a, b, (ex - b.0).hypot(ey - b.1) <= TURN_TOLERANCE)
        })
        .collect();
    (tagged.iter().filter(|m| m.2).count(), tagged)
}

/// Matches `grey` with its copy turned by `degrees`, then tags each match with whether its second point lies
/// within [`TURN_TOLERANCE`] of where the turn sends its first point; returns the count of those and the matches.
pub fn match_turned(
    grey: &GrayImage,
    degrees: f32,
    matcher: Matcher,
    settings: (u8, usize, u32),
) -> (usize, Vec<TaggedMatch>) {
    let turned = rotated_view(grey, degrees);
    match_turned_view(grey, &turned, degrees, matcher, settings)
}

/// One line per sample photograph: the correct matches out of all against its copy turned by `degrees`.
pub fn turn_report(matcher: Matcher, settings: (u8, usize, u32), degrees: f32) -> String {
    let lines: Vec<String> = MATCH_SAMPLES
        .iter()
        .map(|(label, file)| {
            let grey = crate::common::gray_sample(file);
            let (correct, matches) = match_turned(&grey, degrees, matcher, settings);
            format!(
                "{label}: turned {degrees} degrees, correct={correct}/{}",
                matches.len()
            )
        })
        .collect();
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vis::consensus_matches;
    use rstest::rstest;

    #[rstest]
    #[case((30.0, 10.0), 0.0, (30.0, 10.0))]
    #[case((30.0, 10.0), 90.0, (30.0, 30.0))]
    #[case((30.0, 10.0), 180.0, (10.0, 30.0))]
    fn points_turn_about_the_centre(#[case] p: Point2, #[case] degrees: f32, #[case] want: Point2) {
        let (x, y) = rotate_point(p, (40, 40), degrees);
        assert!(
            (x - want.0).abs() < 1e-4 && (y - want.1).abs() < 1e-4,
            "{x}, {y}"
        );
    }

    #[test]
    fn a_quarter_turn_moves_pixels_and_blacks_out_the_rest() {
        let mut grey = GrayImage::from_pixel(41, 21, Luma([50]));
        grey.put_pixel(30, 10, Luma([255]));
        let turned = rotated_view(&grey, 90.0);
        let (x, y) = rotate_point((30.0, 10.0), (41, 21), 90.0);
        assert_eq!(
            turned.get_pixel(x.round() as u32, y.round() as u32).0,
            [255]
        );
        assert_eq!(turned.get_pixel(0, 0).0, [0]);
        assert_eq!(turned.get_pixel(20, 10).0, [50]);
    }

    /// Pretends to match by sending every point of a grid where a quarter turn puts it, and one wrong match.
    fn turning_matcher(
        a: &GrayImage,
        _: &GrayImage,
        _: u8,
        _: usize,
        _: u32,
    ) -> crate::vis::ConsensusResult {
        let mut pairs: Vec<_> = (1..4)
            .map(|i| (i as f32 * 5.0, 6.0))
            .map(|p| (p, rotate_point(p, a.dimensions(), 90.0)))
            .collect();
        pairs.push(((1.0, 1.0), (1.0, 1.0)));
        consensus_matches(&pairs, 1.0)
    }

    #[test]
    fn matches_are_checked_against_the_turn() {
        let grey = GrayImage::new(24, 24);
        let (correct, tagged) = match_turned(&grey, 90.0, turning_matcher, (20, 10, 32));
        assert_eq!((correct, tagged.len()), (3, 4));
        assert!(!tagged[3].2);
        let report = turn_report(turning_matcher, (20, 10, 32), 90.0);
        assert!(report.starts_with("building: turned 90 degrees, correct=3/4"));
        assert_eq!(report.lines().count(), 4);
    }
}
