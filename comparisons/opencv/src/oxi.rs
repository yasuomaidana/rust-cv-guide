//! The `oxipix` backend of the benchmark rows: one function per row that runs the kernel on the same
//! input and with the same parameters as the tutorial snippet.

use crate::op_closures;
use crate::spec::{Assets, Ops};
use cvg_snippets::vis::{ConsensusResult, consensus_matches};
use oxipix::imgproc::{
    arith, bilateral, blur, canny, contours, distance, equalize, features, filter2d, gradient,
    hough, median, morph, orb, pyramid, quality, template, threshold, warp,
};
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::sync::OnceLock;

/// A row's backend: builds the timed closure and the digest closure from the shared inputs.
type Entry = (&'static str, for<'a> fn(&'a Assets) -> Ops<'a>);

/// Defines one function per row (`name`), so every adapter is small, and the table that finds them by row id.
macro_rules! backends {
    ($($name:ident, $id:literal, |$a:ident| $e:expr;)*) => {
        $( fn $name<'a>($a: &'a Assets) -> Ops<'a> { op_closures!($e) } )*
        const TABLE: &[Entry] = &[ $( ($id, $name), )* ];
    };
}

/// Destination-to-source map of "turn clockwise by `degrees` about the centre of a `size` picture and scale".
pub(crate) fn rotation_map(size: (u32, u32), degrees: f32, scale: f32) -> [f32; 6] {
    let (cx, cy) = (size.0 as f32 / 2.0, size.1 as f32 / 2.0);
    let (s, c) = (-degrees.to_radians()).sin_cos();
    let k = 1.0 / scale;
    [
        c * k,
        -s * k,
        cx - (c * cx - s * cy) * k,
        s * k,
        c * k,
        cy - (s * cx + c * cy) * k,
    ]
}

/// Non-max-suppressed FAST-9 corners: `cv::FAST(image, threshold, true)` exactly, with OpenCV's response as
/// `score`.
fn fast_corners(image: &image::GrayImage, threshold: u8) -> Vec<features::Corner> {
    features::fast(image, threshold, true)
}

/// `cv::ORB::create(250)` of `bench.cpp`: OpenCV's defaults (scale 1.2, 8 levels, edge 31, Harris ranking,
/// 31x31 patch, FAST threshold 20) with 250 features.
pub(crate) fn orb_params() -> orb::OrbParams {
    orb::OrbParams {
        n_features: 250,
        ..orb::OrbParams::default()
    }
}

/// `detectAndCompute` with [`orb_params`]: the keypoints, after computing their descriptors as OpenCV's timed
/// call does (kept from being optimised away).
fn orb_keypoints(image: &image::GrayImage) -> Vec<orb::KeyPoint> {
    let (keypoints, descriptors) =
        orb::orb_detect_and_compute(image, &orb_params()).expect("OpenCV's ORB parameters");
    std::hint::black_box(descriptors);
    keypoints
}

/// Descriptors of the `max` strongest corners that leave room for the BRIEF patch, with their positions.
fn describe(image: &image::GrayImage, max: usize) -> (Vec<(f32, f32)>, Vec<features::Descriptor>) {
    let (w, h) = image.dimensions();
    let usable: Vec<_> = fast_corners(image, 20)
        .into_iter()
        .filter(|c| {
            c.x >= features::MARGIN
                && c.y >= features::MARGIN
                && c.x + features::MARGIN <= w
                && c.y + features::MARGIN <= h
        })
        .collect();
    let points: Vec<(u32, u32)> = features::strongest(usable, max)
        .iter()
        .map(|c| (c.x, c.y))
        .collect();
    let descriptors = features::brief(image, &points, &cvg_snippets::brief::pairs());
    (
        points.iter().map(|&(x, y)| (x as f32, y as f32)).collect(),
        descriptors,
    )
}

/// FAST + BRIEF + Hamming matching between the photo and its shifted copy, then the consensus shift.
fn match_shifted(a: &Assets) -> ConsensusResult {
    let ((ka, da), (kb, db)) = (describe(&a.building, 250), describe(&a.building_shift, 250));
    let pairs: Vec<_> = features::match_nearest(&da, &db, 32)
        .into_iter()
        .map(|(i, j, _)| (ka[i], kb[j]))
        .collect();
    consensus_matches(&pairs, 2.0)
}

/// Every boundary of `mask` (outer borders and holes, as `RETR_LIST`), each simplified with approxPolyDP
/// (epsilon 2, closed); fragments that shrink below three vertices are dropped, as the tutorial and `bench.cpp` do.
pub(crate) fn outlines(mask: &image::GrayImage) -> Vec<usize> {
    contours::find_contours(mask, contours::Retrieval::Tree)
        .iter()
        .map(|c| contours::approx_poly_dp(&c.points, 2.0, true).len())
        .filter(|&vertices| vertices >= 3)
        .collect()
}

fn red_ranges() -> [threshold::HsvRange; 2] {
    let range = |hue_low, hue_high| threshold::HsvRange {
        hue_low,
        hue_high,
        saturation: 128,
        value: 102,
    };
    [range(244, 255), range(0, 11)]
}

backends! {
    template_matching, "template_matching", |a| template::match_template(&a.chelsea_blur, &a.tmpl, template::Method::Sse);
    median_blur, "smoothing_median", |a| median::median_blur(&a.chelsea, 2);
    erode, "erosion", |a| morph::erode(&a.coins_mask, 2, 2);
    top_hat, "opening_closing_hats", |a| morph::top_hat(&a.coins, 3, 3);
    pyr_down, "pyramids", |a| pyramid::pyr_down(&pyramid::pyr_down(&pyramid::pyr_down(&a.chelsea)));
    gaussian, "smoothing_gaussian", |a| blur::gaussian_blur(&a.chelsea, 1.1);
    box_blur, "smoothing_box", |a| blur::box_blur(&a.chelsea, 2);
    bilateral_filter, "smoothing_bilateral", |a| bilateral::bilateral_filter(&a.chelsea, 2, 30.0, 2.0);
    filter_2d, "filter_2d", |a| filter2d::filter2d(&a.chelsea, &[1.0 / 25.0; 25], 5);
    laplace, "laplace", |a| gradient::normalize_abs(&gradient::laplacian(&blur::gaussian_blur(&a.building, 1.0)));
    sobel, "sobel", |a| gradient::scale_abs(&gradient::sobel_x(&a.building));
    canny_edges, "canny", |a| canny::canny(&a.building, 50.0, 150.0);
    hough_lines, "hough_lines", |a| hough::hough_lines(&canny::canny(&a.building, 50.0, 150.0), 150);
    hough_circles, "hough_circle", |a| hough::hough_circles(
        &a.coins,
        &hough::CircleParams { min_radius: 15, max_radius: 40, min_distance: 20.0, canny_high: 150.0, votes: 25 },
    );
    add_weighted, "adding_images", |a| arith::add_weighted(&a.linux_logo, &a.win_logo, (0.5, 0.5, 0.0));
    linear_transform, "basic_linear_transform", |a| arith::convert_scale(&a.coffee, 1.3, 40.0);
    otsu, "threshold", |a| threshold::threshold_binary(&a.coins, threshold::otsu_level(&a.coins));
    in_range, "threshold_inRange", |a| threshold::in_range_hsv(&a.win_logo, &red_ranges());
    equalize_hist, "equalize", |a| equalize::equalize_hist(&a.building);
    psnr, "psnr", |a| quality::psnr(&a.building, &a.building_blur);
    ssim, "ssim", |a| quality::ssim(&a.building, &a.building_blur);
    warp_affine, "warp_affine", |a| warp::warp_affine(&a.astronaut, &rotation_map(a.astronaut.dimensions(), 30.0, 0.6), a.astronaut.dimensions());
    unwarp, "homography", |a| crate::oxi_homography::unwarp(&a.invoice_photo, &a.quad);
    fast, "feature_detection_fast", |a| fast_corners(&a.building, 30);
    orb_detect, "feature_detection_orb", |a| orb_keypoints(&a.building);
    description, "feature_description", |a| match_shifted(a);
    outline, "find_contours", |a| outlines(&a.invoice_mask);
    euclidean, "distance_transform", |a| distance::euclidean(&a.coins_mask);
}

/// The `oxipix` backend of the row `id`, or none when `oxipix` has no kernel for it yet.
pub fn lookup<'a>(id: &str, assets: &'a Assets) -> Ops<'a> {
    TABLE
        .iter()
        .find(|(name, _)| *name == id)
        .map_or((None, None), |(_, build)| build(assets))
}

/// How many threads the `oxipix` call may use.
#[derive(Clone, Copy)]
pub enum Threads {
    One,
    All,
}

/// A rayon pool of one thread, or of one thread per core.
pub fn pool(threads: Threads) -> &'static ThreadPool {
    static ONE: OnceLock<ThreadPool> = OnceLock::new();
    static ALL: OnceLock<ThreadPool> = OnceLock::new();
    let (cell, count) = match threads {
        Threads::One => (&ONE, 1),
        Threads::All => (&ALL, 0),
    };
    cell.get_or_init(|| {
        ThreadPoolBuilder::new()
            .num_threads(count)
            .build()
            .expect("a rayon pool")
    })
}

/// Moves a value into a pool job. The job runs synchronously while the caller waits, so the value is only used
/// from one thread at a time.
struct Handoff<T>(T);
unsafe impl<T> Send for Handoff<T> {}

/// The timed closure run inside a pool, so the `parallel` kernels use that pool's threads.
pub fn on_threads<'a>(
    threads: Threads,
    op: Option<Box<dyn FnMut() + 'a>>,
) -> Option<Box<dyn FnMut() + 'a>> {
    op.map(|mut f| {
        Box::new(move || {
            let job = Handoff(&mut f);
            pool(threads).install(move || {
                let job = job;
                (job.0)();
            });
        }) as Box<dyn FnMut() + 'a>
    })
}
