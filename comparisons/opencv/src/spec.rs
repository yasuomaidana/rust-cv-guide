//! Benchmark specification, assets fixture, timing loop, and JSON output schema.

use crate::measure::{Digest, Stats, combine_parity, parity, round3, time_ms, time_stats};
use crate::oxi::{Threads, in_pool};
use cvg_snippets::common::{gray_sample, ink_mask, invoice_quad, sample};
use image::{GrayImage, RgbImage, imageops};
use serde::Serialize;
use std::collections::BTreeMap;

/// Environment metadata recorded alongside benchmark measurements.
#[derive(Debug, Serialize)]
pub struct Environment {
    pub os: String,
    pub arch: String,
    pub opencv_version: String,
    pub rust_profile: String,
    pub imageproc_version: String,
    /// Where the `oxipix` backend comes from.
    pub oxipix_source: String,
    /// Rust builds measured, e.g. `release`, `release+lto+native`.
    pub builds: Vec<String>,
    /// HAL / SIMD / threading lines from `cv::getBuildInformation()`.
    pub opencv_build: Vec<String>,
    /// Threads OpenCV uses by default on this machine (the single-thread rows pin it to 1).
    pub opencv_threads: usize,
    /// Whether OpenCV found an OpenCL device it could use.
    pub opencv_opencl: bool,
    /// Highest one-minute load average seen during the run; 10 or more makes the run indicative only.
    pub max_load_average: f64,
}

/// One measured comparison row across OpenCV, pure Rust, and `oxipix`.
#[derive(Debug, Serialize)]
pub struct BenchRow {
    pub id: String,
    pub tutorial: String,
    pub section: String,
    pub operation: String,
    pub input: String,
    pub opencv_ms: Option<f64>,
    pub rust_ms: Option<f64>,
    pub oxipix_ms: Option<f64>,
    pub oxipix_vs_rust: Option<f64>,
    pub rust_vs_opencv: Option<f64>,
    pub oxipix_vs_opencv: Option<f64>,
    pub oxipix_ticket: Option<String>,
    pub warning_note: Option<String>,
    pub opencv_fresh_ms: Option<f64>,
    /// OpenCV with its default number of threads (the single-thread `opencv_ms` is the algorithm comparison).
    pub opencv_mt_ms: Option<f64>,
    pub rust_opt_ms: Option<f64>,
    pub oxipix_opt_ms: Option<f64>,
    pub rust_stats: Option<Stats>,
    pub oxipix_stats: Option<Stats>,
    pub opencv_digest: Option<Digest>,
    pub rust_digest: Option<Digest>,
    pub oxipix_digest: Option<Digest>,
    /// The `oxipix` kernels on all threads (`parallel` feature above its size threshold).
    pub oxipix_mt_ms: Option<f64>,
    /// The `opencv` crate example (with the `image` <-> `Mat` copies) on one thread and on all threads.
    pub opencv_crate_ms: Option<f64>,
    pub opencv_crate_mt_ms: Option<f64>,
    /// `ok`, `mismatch`, or `n/a` when a side has no comparable image output.
    pub parity: String,
}

/// Complete serialized benchmark catalog written to `catalog/benchmarks.json`.
#[derive(Debug, Serialize)]
pub struct BenchmarkCatalog {
    pub faster_tier: f64,
    pub slower_tier: f64,
    pub gap_tier: f64,
    pub environment: Environment,
    /// Probe-overhead floor: empty closure and allocate-and-drop per input size, in milliseconds.
    pub calibration: BTreeMap<String, f64>,
    pub benchmarks: Vec<BenchRow>,
    /// Small, medium and big pictures for the kernels where size and threads matter.
    pub size_sweep: Vec<BenchRow>,
}

/// Pre-decoded inputs shared across benchmark runs so decode cost is excluded.
pub struct Assets {
    pub linux_logo: RgbImage,
    pub win_logo: RgbImage,
    pub coffee: RgbImage,
    pub chelsea: RgbImage,
    pub chelsea_blur: GrayImage,
    pub tmpl: GrayImage,
    pub coins: GrayImage,
    pub coins_mask: GrayImage,
    pub building: GrayImage,
    pub building_blur: GrayImage,
    /// The building photo cropped by (12, 7): the second view of the feature-matching benchmark.
    pub building_shift: GrayImage,
    pub astronaut: RgbImage,
    pub invoice_mask: GrayImage,
    pub invoice_photo: RgbImage,
    pub quad: [(f32, f32); 4],
}

impl Assets {
    /// Loads and prepares every sample asset once before timing begins.
    pub fn load() -> Self {
        let chelsea = sample("chelsea.png");
        let chelsea_gray = gray_sample("chelsea.png");
        let coins = gray_sample("coins.png");
        let coins_mask = imageproc::contrast::threshold(
            &coins,
            imageproc::contrast::otsu_level(&coins),
            imageproc::contrast::ThresholdType::Binary,
        );
        let building = gray_sample("building.jpg");
        let building_blur = imageops::blur(&building, 2.0);
        let chelsea_blur = imageops::brighten(&imageops::blur(&chelsea_gray, 1.5), 25);
        let tmpl = imageops::crop_imm(
            &chelsea_gray,
            (chelsea_gray.width() - 40) / 2,
            (chelsea_gray.height() * 2 / 5).saturating_sub(20),
            40,
            40,
        )
        .to_image();
        let invoice_photo = sample("invoice_photo.png");
        let quad = invoice_quad(invoice_photo.width(), invoice_photo.height(), 0.0);
        Self {
            linux_logo: sample("LinuxLogo.jpg"),
            win_logo: sample("WindowsLogo.jpg"),
            coffee: sample("coffee.png"),
            chelsea,
            chelsea_blur,
            tmpl,
            coins,
            coins_mask,
            building_shift: cvg_snippets::vis::shifted_view(&building, 12, 7, 0),
            building,
            building_blur,
            astronaut: sample("astronaut.png"),
            invoice_mask: ink_mask(&gray_sample("invoice.png"), 128),
            invoice_photo,
            quad,
        }
    }
}

/// Closure + metadata describing one comparable tutorial operation.
pub struct BenchSpec<'a> {
    pub id: &'static str,
    pub tutorial: &'static str,
    pub section: &'static str,
    pub operation: &'static str,
    pub input: &'static str,
    pub iters: usize,
    pub oxipix_ticket: Option<&'static str>,
    pub rust_op: TimedOp<'a>,
    pub rust_digest: Option<Box<dyn FnMut() -> Option<Digest> + 'a>>,
    pub oxipix_op: TimedOp<'a>,
    pub oxipix_digest: Option<Box<dyn FnMut() -> Option<Digest> + 'a>>,
    /// The same `oxipix` call timed on all threads (the plain `oxipix_op` runs on one).
    pub oxipix_mt_op: TimedOp<'a>,
    /// The guide's `opencv` crate example (includes the `image` <-> `Mat` copies), on one thread and on all threads.
    pub ocv_op: Option<Box<dyn FnMut() + 'a>>,
    pub ocv_mt_op: Option<Box<dyn FnMut() + 'a>>,
}

/// A timed closure, if the backend has one.
pub type TimedOp<'a> = Option<Box<dyn FnMut() + 'a>>;

/// The timed closure and the one-off digest closure of a backend.
pub type Ops<'a> = (
    Option<Box<dyn FnMut() + 'a>>,
    Option<Box<dyn FnMut() -> Option<Digest> + 'a>>,
);

impl<'a> BenchSpec<'a> {
    /// Adds the `opencv` crate backend: one-thread and all-threads timed closures.
    pub fn with_ocv(
        mut self,
        one: Option<Box<dyn FnMut() + 'a>>,
        all: Option<Box<dyn FnMut() + 'a>>,
    ) -> Self {
        self.ocv_op = one;
        self.ocv_mt_op = all;
        self
    }

    /// Adds the all-threads timing of the `oxipix` backend.
    pub fn with_oxipix_mt(mut self, op: TimedOp<'a>) -> Self {
        self.oxipix_mt_op = op;
        self
    }

    /// Adds the `oxipix` backend.
    pub fn with_oxipix(mut self, (op, digest): Ops<'a>) -> Self {
        self.oxipix_op = op;
        self.oxipix_digest = digest;
        self
    }
}

/// Assembles a `BenchSpec` from metadata and the pure-Rust `(timed, digest)` closure pair; the `oxipix`
/// and `opencv` crate backends are attached by row id.
#[macro_export]
macro_rules! bench_spec {
    ($id:expr, $tut:expr, $sec:expr, $op:expr, $inp:expr, $n:expr, $tk:expr, $rust:expr) => {{
        let (rust_op, rust_digest) = $rust;
        $crate::spec::BenchSpec {
            id: $id,
            tutorial: $tut,
            section: $sec,
            operation: $op,
            input: $inp,
            iters: $n,
            oxipix_ticket: $tk,
            rust_op,
            rust_digest,
            oxipix_op: None,
            oxipix_digest: None,
            oxipix_mt_op: None,
            ocv_op: None,
            ocv_mt_op: None,
        }
    }};
}

/// Computes `num / den` rounded to 2 decimal places when both are positive.
pub fn ratio(num: Option<f64>, den: Option<f64>) -> Option<f64> {
    match (num, den) {
        (Some(n), Some(d)) if d > 0.0 => Some((n / d * 100.0).round() / 100.0),
        _ => None,
    }
}

/// OpenCV side of a benchmark JSON: timings, fresh-allocation timings, digests and build information.
pub struct OpenCvData<'a> {
    pub results: &'a BTreeMap<String, f64>,
    pub digests: &'a BTreeMap<String, Digest>,
}

/// Runs a `BenchSpec` once for digests, times every backend, and joins the OpenCV timings and digest.
pub fn evaluate(spec: BenchSpec<'_>, ocv: &OpenCvData<'_>) -> BenchRow {
    let opencv_ms = ocv.results.get(spec.id).copied().map(round3);
    let opencv_fresh_ms = ocv
        .results
        .get(&format!("{}__fresh", spec.id))
        .copied()
        .map(round3);
    let opencv_mt_ms = ocv
        .results
        .get(&format!("{}__mt", spec.id))
        .copied()
        .map(round3);
    let opencv_digest = ocv.digests.get(spec.id).copied();
    let rust_digest = spec.rust_digest.and_then(|mut d| d());
    let oxipix_digest = spec.oxipix_digest.and_then(|mut d| d());
    let rust_stats = spec.rust_op.map(|op| time_stats(spec.iters, op));
    let oxipix_stats = spec
        .oxipix_op
        .map(|op| in_pool(Threads::One, || time_stats(spec.iters, op)));
    let oxipix_mt_ms = spec
        .oxipix_mt_op
        .map(|op| in_pool(Threads::All, || time_ms(spec.iters, op)));
    let crate_ms = spec.ocv_op.map(|op| time_ms(spec.iters, op));
    let crate_mt_ms = spec.ocv_mt_op.map(|op| time_ms(spec.iters, op));
    let rust_ms = rust_stats.map(|s| s.median);
    let oxipix_ms = oxipix_stats.map(|s| s.median);
    let parity = combine_parity([
        parity(opencv_digest, rust_digest),
        parity(opencv_digest, oxipix_digest),
    ]);
    BenchRow {
        id: spec.id.into(),
        tutorial: spec.tutorial.into(),
        section: spec.section.into(),
        operation: spec.operation.into(),
        input: spec.input.into(),
        opencv_ms,
        rust_ms,
        oxipix_ms,
        oxipix_vs_rust: ratio(oxipix_ms, rust_ms),
        rust_vs_opencv: ratio(rust_ms, opencv_ms),
        oxipix_vs_opencv: ratio(oxipix_ms, opencv_ms),
        oxipix_ticket: spec.oxipix_ticket.map(str::to_string),
        warning_note: None,
        opencv_fresh_ms,
        opencv_mt_ms,
        rust_opt_ms: None,
        oxipix_opt_ms: None,
        rust_stats,
        oxipix_stats,
        opencv_digest,
        rust_digest,
        oxipix_digest,
        oxipix_mt_ms,
        opencv_crate_ms: crate_ms,
        opencv_crate_mt_ms: crate_mt_ms,
        parity: parity.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oxi::pool;
    use std::collections::BTreeSet;

    /// The pool sizes the calls of a timed closure saw; `0` stands for a call outside any pool.
    fn probe(seen: &mut BTreeSet<usize>) -> TimedOp<'_> {
        Some(Box::new(move || {
            seen.insert(rayon::current_thread_index().map_or(0, |_| rayon::current_num_threads()));
        }))
    }

    #[test]
    fn oxipix_is_timed_on_one_thread_and_on_all_threads() {
        let (mut one, mut all) = (BTreeSet::new(), BTreeSet::new());
        let spec = crate::bench_spec!("probe", "t", "s", "o", "i", 1, None, crate::op_closures!())
            .with_oxipix((probe(&mut one), None))
            .with_oxipix_mt(probe(&mut all));
        let (results, digests) = (BTreeMap::new(), BTreeMap::new());
        evaluate(
            spec,
            &OpenCvData {
                results: &results,
                digests: &digests,
            },
        );
        assert_eq!(one, BTreeSet::from([1]));
        assert_eq!(
            all,
            BTreeSet::from([pool(Threads::All).current_num_threads()])
        );
    }
}
