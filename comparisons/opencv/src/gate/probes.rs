//! The `oxipix` side of every gate probe. The ids and parameters match `gate.cpp`.

use super::pictures::{Pictures, page_and_quad};
use crate::measure::{Digest, ImageDigest, Probe as Out};
use crate::oxi::rotation_map;
use image::GrayImage;
use oxipix::imgproc::{
    bilateral, blur, canny, clahe, components, contours, distance, features, filter2d, hash,
    median, morph, phase, pyramid, sharpen, template, undistort, warp,
};
use oxipix::mosaic::unwarp_quad_rgba;
use std::hint::black_box;

/// One call of a probe; `true` also returns the fingerprint of its output.
pub type Op<'a> = Box<dyn FnMut(bool) -> Option<Digest> + Send + 'a>;

/// A probe id shared with `gate.cpp` and the builder of its `oxipix` call.
pub struct Probe {
    pub id: &'static str,
    pub build: for<'a> fn(&'a Pictures) -> Op<'a>,
}

/// A call whose output is timed (allocation and drop included) and fingerprinted on request.
fn op<'a, T>(
    mut call: impl FnMut() -> T + Send + 'a,
    digest: impl Fn(&T) -> Digest + Send + 'a,
) -> Op<'a> {
    Box::new(move |want| {
        let out = black_box(call());
        want.then(|| digest(&out))
    })
}

fn image_op<'a, P: image::Pixel<Subpixel = u8> + 'a>(
    call: impl FnMut() -> image::ImageBuffer<P, Vec<u8>> + Send + 'a,
) -> Op<'a> {
    op(call, |out| Out(out).digest().expect("images have a digest"))
}

/// An element count (`h == 1`).
fn count(n: usize) -> Digest {
    Digest {
        w: n as u32,
        h: 1,
        mean: 0.0,
    }
}

fn floats(w: u32, h: u32, values: &[f32]) -> Digest {
    let sum: f64 = values.iter().map(|&v| f64::from(v)).sum();
    Digest {
        w,
        h,
        mean: sum / values.len().max(1) as f64,
    }
}

fn find(mask: &GrayImage, retrieval: contours::Retrieval) -> Op<'_> {
    op(
        move || contours::find_contours(mask, retrieval),
        |c| count(c.len()),
    )
}

/// approxPolyDP (epsilon 2, closed) on every external contour; the tracing is done once, outside the timing.
fn approx(p: &Pictures) -> Op<'_> {
    let found = contours::find_contours(&p.blobs, contours::Retrieval::External);
    op(
        move || {
            found
                .iter()
                .map(|c| contours::approx_poly_dp(&c.points, 2.0, true).len())
                .sum::<usize>()
        },
        |&n| count(n),
    )
}

fn warp_perspective(p: &Pictures) -> Op<'_> {
    let (page, quad) = page_and_quad(p.rgba.width(), p.rgba.height());
    let m = warp::homography(&page, &quad).expect("four corners in general position");
    image_op(move || warp::warp_perspective(&p.rgba, &m, p.rgba.dimensions()))
}

fn unwarp(p: &Pictures) -> Op<'_> {
    let (w, h) = p.rgba.dimensions();
    let quad = page_and_quad(w, h)
        .1
        .map(|(x, y)| (f64::from(x), f64::from(y)));
    image_op(move || unwarp_quad_rgba(&p.rgba, &quad, w, h).expect("a valid quadrilateral"))
}

fn warp_affine(p: &Pictures) -> Op<'_> {
    let m = rotation_map(p.rgba.dimensions(), 30.0, 0.6);
    image_op(move || warp::warp_affine(&p.rgba, &m, p.rgba.dimensions()))
}

/// The positions of the affine rotation as an explicit map.
fn remap(p: &Pictures) -> Op<'_> {
    let (w, h) = p.rgba.dimensions();
    let m = rotation_map((w, h), 30.0, 0.6);
    let map: Vec<(f32, f32)> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x as f32, y as f32)))
        .map(|(x, y)| (m[0] * x + m[1] * y + m[2], m[3] * x + m[4] * y + m[5]))
        .collect();
    image_op(move || warp::remap(&p.rgba, &map, (w, h)))
}

fn undistorted(p: &Pictures) -> Op<'_> {
    let (w, h) = p.rgba.dimensions();
    let k = undistort::Intrinsics {
        fx: w as f32,
        fy: w as f32,
        cx: w as f32 / 2.0,
        cy: h as f32 / 2.0,
    };
    image_op(move || undistort::undistort(&p.rgba, &k, &undistort::Distortion::barrel(0.15)))
}

fn phase_shift(p: &Pictures) -> Op<'_> {
    op(
        move || phase::phase_correlate(&p.gray, &p.shifted).expect("equal sizes"),
        |s| Digest {
            w: 0,
            h: 0,
            mean: 100.0 * s.dx.round() + s.dy.round(),
        },
    )
}

/// The 64 bits of the hash, which must be equal on both sides.
fn perceptual_hash(p: &Pictures) -> Op<'_> {
    op(
        move || hash::phash(&p.gray),
        |&bits| Digest {
            w: (bits >> 32) as u32,
            h: bits as u32,
            mean: 0.0,
        },
    )
}

fn connected(p: &Pictures) -> Op<'_> {
    op(
        move || {
            components::connected_components_with_stats(&p.blobs, components::Connectivity::Eight)
        },
        |(_, stats)| count(stats.len()),
    )
}

fn distances(p: &Pictures) -> Op<'_> {
    let (w, h) = p.blobs.dimensions();
    op(
        move || distance::euclidean(&p.blobs),
        move |d| floats(w, h, d),
    )
}

/// Sum of squared differences (`TM_SQDIFF`).
fn matched(p: &Pictures) -> Op<'_> {
    op(
        move || {
            template::match_template(&p.gray, &p.template, template::Method::Sse)
                .expect("the template fits")
        },
        |scores| floats(scores.width(), scores.height(), scores.as_raw()),
    )
}

/// `cv::FAST(t = 30, nonmaxSuppression = true)`, which `features::fast` reproduces exactly since oxipix 0.2.0.
fn fast(p: &Pictures) -> Op<'_> {
    op(
        move || features::fast(&p.gray, 30, true),
        |corners| count(corners.len()),
    )
}

macro_rules! probes {
    ($($id:literal => $build:expr,)*) => {
        &[ $( Probe { id: $id, build: $build }, )* ]
    };
}

pub const PROBES: &[Probe] = probes! {
    "clahe" => |p| image_op(move || clahe::clahe(&p.gray, 2.0, (8, 8))),
    "unsharp" => |p| image_op(move || sharpen::unsharp_mask(&p.gray, 1.5, 1.0, 0)),
    "laplacian_sharpen" => |p| image_op(move || sharpen::laplacian_sharpen(&p.gray, 1.0)),
    "contours_external" => |p| find(&p.blobs, contours::Retrieval::External),
    "contours_tree" => |p| find(&p.blobs, contours::Retrieval::Tree),
    "approx_poly" => approx,
    "warp_perspective_rgba" => warp_perspective,
    "unwarp_quad_rgba" => unwarp,
    "warp_affine_rgba" => warp_affine,
    "remap_rgba" => remap,
    "undistort_rgba" => undistorted,
    "phase_correlate" => phase_shift,
    "phash" => perceptual_hash,
    "components" => connected,
    "distance_transform" => distances,
    "template_match" => matched,
    "fast" => fast,
    "gaussian" => |p| image_op(move || blur::gaussian_blur_radius(&p.rgb, 1.1, 2)),
    "median" => |p| image_op(move || median::median_blur(&p.rgb, 2)),
    "erode" => |p| image_op(move || morph::erode(&p.gray, 2, 2)),
    "pyr_down" => |p| image_op(move || pyramid::pyr_down(&p.rgb)),
    "bilateral" => |p| image_op(move || bilateral::bilateral_filter(&p.rgb, 2, 30.0, 2.0)),
    "filter2d" => |p| image_op(move || filter2d::filter2d(&p.rgb, &[1.0 / 25.0; 25], 5)),
    "canny" => |p| image_op(move || canny::canny(&p.gray, 50.0, 150.0)),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::pictures::pictures;

    #[test]
    fn every_probe_runs_and_has_a_fingerprint() {
        let pics = pictures(96, 80);
        for probe in PROBES {
            let mut op = (probe.build)(&pics);
            assert!(op(false).is_none() && op(true).is_some(), "{}", probe.id);
        }
    }
}
