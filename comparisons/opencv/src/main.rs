//! Release benchmark runner merging OpenCV 5.1.0, pure Rust, and `oxipix` timings.

mod cases_basic;
mod cases_imgproc;
mod chain;
mod gate;
mod measure;
mod ocv;
mod oxi;
#[cfg(test)]
mod parity;
mod source;
mod spec;
mod sweep;

#[allow(dead_code)]
#[path = "../../../snippets/examples/core/adding_images.rs"]
pub mod adding_images;
#[allow(dead_code)]
#[path = "../../../snippets/examples/core/basic_linear_transform.rs"]
pub mod basic_linear_transform;
#[allow(dead_code)]
#[path = "../../../snippets/examples/features/brief_match.rs"]
pub mod brief_match;
#[allow(dead_code)]
#[path = "../../../snippets/examples/imgproc_edges/canny.rs"]
pub mod canny;
#[allow(dead_code)]
#[path = "../../../snippets/examples/imgproc_edges/contours.rs"]
pub mod contours;
#[allow(dead_code)]
#[path = "../../../snippets/examples/imgproc_morph/distance.rs"]
pub mod distance;
#[allow(dead_code)]
#[path = "../../../snippets/examples/imgproc_color/equalize.rs"]
pub mod equalize;
#[allow(dead_code)]
#[path = "../../../snippets/examples/imgproc_morph/erosion.rs"]
pub mod erosion;
#[allow(dead_code)]
#[path = "../../../snippets/examples/features/fast.rs"]
pub mod fast;
#[allow(dead_code)]
#[path = "../../../snippets/examples/imgproc_filters/filter2d.rs"]
pub mod filter2d;
#[allow(dead_code)]
#[path = "../../../snippets/examples/imgproc_morph/hats.rs"]
pub mod hats;
#[allow(dead_code)]
#[path = "../../../snippets/examples/features/homography.rs"]
pub mod homography;
#[allow(dead_code)]
#[path = "../../../snippets/examples/imgproc_edges/hough_lines.rs"]
pub mod hough_lines;
#[allow(dead_code)]
#[path = "../../../snippets/examples/imgproc_color/in_range.rs"]
pub mod in_range;
#[allow(dead_code)]
#[path = "../../../snippets/examples/imgproc_filters/laplace.rs"]
pub mod laplace;
#[allow(dead_code)]
#[path = "../../../snippets/examples/app/psnr.rs"]
pub mod psnr;
#[allow(dead_code)]
#[path = "../../../snippets/examples/imgproc_geom/pyramids.rs"]
pub mod pyramids;
#[allow(dead_code)]
#[path = "../../../snippets/examples/imgproc_filters/smoothing.rs"]
pub mod smoothing;
#[allow(dead_code)]
#[path = "../../../snippets/examples/imgproc_filters/sobel.rs"]
pub mod sobel;
#[allow(dead_code)]
#[path = "../../../snippets/examples/imgproc_geom/template_matching.rs"]
pub mod template_matching;
#[allow(dead_code)]
#[path = "../../../snippets/examples/imgproc_color/threshold.rs"]
pub mod threshold;
#[allow(dead_code)]
#[path = "../../../snippets/examples/imgproc_geom/warp_affine.rs"]
pub mod warp_affine;

use measure::{Digest, calibration};
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_core/adding_images.rs"]
pub mod ocv_adding;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_features/brief_match.rs"]
pub mod ocv_brief;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_filters/canny.rs"]
pub mod ocv_canny;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_edges/contours.rs"]
pub mod ocv_contours;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_morph/distance.rs"]
pub mod ocv_distance;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_color/equalize.rs"]
pub mod ocv_equalize;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_morph/erosion.rs"]
pub mod ocv_erosion;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_features/fast.rs"]
pub mod ocv_fast;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_filters/filter2d.rs"]
pub mod ocv_filter2d;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_morph/hats.rs"]
pub mod ocv_hats;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_geom/homography.rs"]
pub mod ocv_homography;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_edges/hough_circle.rs"]
pub mod ocv_hough_circle;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_edges/hough_lines.rs"]
pub mod ocv_hough_lines;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_color/in_range.rs"]
pub mod ocv_in_range;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_filters/laplace.rs"]
pub mod ocv_laplace;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_core/basic_linear_transform.rs"]
pub mod ocv_linear;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_geom/pyramids.rs"]
pub mod ocv_pyramids;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_app/quality.rs"]
pub mod ocv_quality;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_filters/smoothing.rs"]
pub mod ocv_smoothing;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_filters/sobel.rs"]
pub mod ocv_sobel;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_geom/template_matching.rs"]
pub mod ocv_template;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_color/threshold.rs"]
pub mod ocv_threshold;
#[allow(dead_code)]
#[path = "../../../snippets/examples/opencv_geom/warp_affine.rs"]
pub mod ocv_warp;
#[allow(dead_code)]
#[path = "../../../snippets/examples/oxipix/homography.rs"]
pub mod oxi_homography;

use serde::Deserialize;
use spec::{Assets, BenchRow, BenchmarkCatalog, Environment, OpenCvData, evaluate};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Deserialize)]
struct OpenCvOutput {
    opencv_version: String,
    #[serde(default)]
    build_info: Vec<String>,
    #[serde(default)]
    threads: usize,
    #[serde(default)]
    opencl: bool,
    results: BTreeMap<String, f64>,
    #[serde(default)]
    digests: BTreeMap<String, Digest>,
}

/// Timings of an optimised-build run, merged into the default run as `*_opt_ms`.
#[derive(Deserialize)]
struct OptRow {
    id: String,
    rust_ms: Option<f64>,
    oxipix_ms: Option<f64>,
}

#[derive(Deserialize)]
struct OptCatalog {
    benchmarks: Vec<OptRow>,
}

fn load_opt(path: Option<&String>) -> BTreeMap<String, OptRow> {
    let Some(text) = path.and_then(|p| fs::read_to_string(p).ok()) else {
        return BTreeMap::new();
    };
    let parsed: OptCatalog = serde_json::from_str(&text).expect("parse optimised-build JSON");
    parsed
        .benchmarks
        .into_iter()
        .map(|r| (r.id.clone(), r))
        .collect()
}

#[derive(Deserialize)]
struct ExistingCatalog {
    #[serde(default)]
    benchmarks: Vec<ExistingRow>,
}

#[derive(Deserialize)]
struct ExistingRow {
    id: String,
    warning_note: Option<String>,
}

fn load_notes(path: &Path) -> BTreeMap<String, String> {
    let Ok(text) = fs::read_to_string(path) else {
        return BTreeMap::new();
    };
    let Ok(parsed) = serde_json::from_str::<ExistingCatalog>(&text) else {
        return BTreeMap::new();
    };
    parsed
        .benchmarks
        .into_iter()
        .filter_map(|r| r.warning_note.map(|n| (r.id, n)))
        .collect()
}

fn load_opencv(path: &Path) -> OpenCvOutput {
    let text = fs::read_to_string(path).expect("read OpenCV JSON output");
    serde_json::from_str(&text).expect("parse OpenCV JSON output")
}

/// Measures every case, joining the OpenCV data, optimised-build timings and the notes kept from the old catalog.
fn measure_rows(
    assets: &Assets,
    data: &OpenCvData<'_>,
    opt: &BTreeMap<String, OptRow>,
    notes: &BTreeMap<String, String>,
) -> Vec<BenchRow> {
    let specs = cases_basic::collect(assets)
        .into_iter()
        .chain(cases_imgproc::collect(assets));
    specs
        .map(|spec| {
            eprintln!("Running {}", spec.id);
            let (op, digest) = oxi::lookup(spec.id, assets);
            let multi = oxi::on_threads(oxi::Threads::All, oxi::lookup(spec.id, assets).0);
            let spec = spec
                .with_oxipix((oxi::on_threads(oxi::Threads::One, op), digest))
                .with_oxipix_mt(multi);
            let (one, all) = ocv_closures(spec.id, assets);
            let spec = spec.with_ocv(one, all);
            let mut row = evaluate(spec, data);
            let optimised = opt.get(&row.id);
            row.rust_opt_ms = optimised.and_then(|o| o.rust_ms);
            row.oxipix_opt_ms = optimised.and_then(|o| o.oxipix_ms);
            row.warning_note = notes.get(&row.id).cloned();
            row
        })
        .collect()
}

/// The `opencv` crate closures of a row on one thread and on all threads.
fn ocv_closures<'a>(id: &str, assets: &'a Assets) -> (spec::TimedOp<'a>, spec::TimedOp<'a>) {
    let wrap = |threads| ocv::lookup(id, assets).map(|op| ocv::on_threads(threads, op));
    (wrap(Some(1)), wrap(None))
}

/// Measures the small, medium and big pictures.
fn measure_sweep(data: &OpenCvData<'_>, pictures: &[sweep::Picture]) -> Vec<BenchRow> {
    sweep::collect(pictures)
        .into_iter()
        .map(|spec| {
            eprintln!("Running {}", spec.id);
            evaluate(spec, data)
        })
        .collect()
}

/// Environment block: host, crate versions, builds measured and the OpenCV HAL/SIMD lines.
fn environment(ocv: OpenCvOutput, optimised: bool, max_load_average: f64) -> Environment {
    let mut builds = vec!["release".to_string()];
    if optimised {
        builds.push("release+fat-lto+cgu1+native".into());
    }
    Environment {
        os: std::env::consts::OS.into(),
        arch: std::env::consts::ARCH.into(),
        opencv_version: ocv.opencv_version,
        rust_profile: "release".into(),
        imageproc_version: "0.27.0".into(),
        oxipix_source: format!("{} (imgproc + parallel)", source::oxipix()),
        builds,
        opencv_build: ocv.build_info,
        opencv_threads: ocv.threads,
        opencv_opencl: ocv.opencl,
        max_load_average,
    }
}

/// One-minute load average from `sysctl -n vm.loadavg` (`{ 1.23 4.56 7.89 }`), 0 when unavailable.
fn load_average() -> f64 {
    std::process::Command::new("sysctl")
        .args(["-n", "vm.loadavg"])
        .output()
        .ok()
        .and_then(|o| parse_load(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or(0.0)
}

fn parse_load(text: &str) -> Option<f64> {
    text.split_whitespace().find_map(|w| w.parse().ok())
}

/// Highest load seen: now, and by `run.sh` before this process started (`CVG_MAX_LOAD`).
fn max_load(seen: f64) -> f64 {
    let earlier: Option<f64> = std::env::var("CVG_MAX_LOAD")
        .ok()
        .and_then(|v| v.parse().ok());
    earlier.unwrap_or(0.0).max(seen).max(load_average())
}

/// The n-th command-line argument, or `default`.
fn arg_or(args: &[String], n: usize, default: &str) -> String {
    args.get(n).map_or(default, String::as_str).to_string()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("gate") {
        // `cvg-bench gate <gate_cpp binary> [out.json]`: the adoption gate, see `gate/mod.rs`.
        gate::run(
            Path::new(&arg_or(&args, 2, "./gate_cpp")),
            &arg_or(&args, 3, "../../catalog/perf_gate.json"),
        );
        return;
    }
    if args.get(1).map(String::as_str) == Some("chain") {
        chain::run();
        return;
    }
    let out_path = arg_or(&args, 2, "../../catalog/benchmarks.json");
    let load_at_start = load_average();
    let opt = load_opt(args.get(3));
    let ocv = load_opencv(Path::new(&arg_or(&args, 1, "/tmp/opencv_bench.json")));
    let data = OpenCvData {
        results: &ocv.results,
        digests: &ocv.digests,
    };
    let assets = Assets::load();
    let benchmarks = measure_rows(&assets, &data, &opt, &load_notes(Path::new(&out_path)));
    let pictures = sweep::pictures(&assets);
    let size_sweep = measure_sweep(&data, &pictures);
    let rows = benchmarks.len();
    let catalog = BenchmarkCatalog {
        faster_tier: 0.95,
        slower_tier: 1.05,
        gap_tier: 3.0,
        environment: environment(ocv, !opt.is_empty(), max_load(load_at_start)),
        calibration: calibration(),
        benchmarks,
        size_sweep,
    };
    let json = serde_json::to_string_pretty(&catalog).expect("serialize benchmarks");
    fs::write(&out_path, format!("{json}\n")).expect("write catalog/benchmarks.json");
    eprintln!("Wrote {rows} benchmark rows to {out_path}");
}

#[cfg(test)]
mod tests {
    use crate::measure::{
        Digest, calibration, combine_parity, parity, round3, time_ms, time_stats,
    };
    use crate::spec::ratio;
    use rstest::rstest;

    #[rstest]
    #[case("{ 66.14 109.96 119.42 }", Some(66.14))]
    #[case("0.52 0.40 0.31", Some(0.52))]
    #[case("", None)]
    fn the_one_minute_load_is_read(#[case] text: &str, #[case] want: Option<f64>) {
        assert_eq!(super::parse_load(text), want);
    }

    #[rstest]
    #[case(Some(10.0), Some(2.0), Some(5.0))]
    #[case(Some(1.0), Some(0.0), None)]
    #[case(None, Some(2.0), None)]
    fn ratios_handle_zero_and_missing(
        #[case] a: Option<f64>,
        #[case] b: Option<f64>,
        #[case] expected: Option<f64>,
    ) {
        assert_eq!(ratio(a, b), expected);
    }

    fn digest(w: u32, h: u32, mean: f64) -> Option<Digest> {
        Some(Digest { w, h, mean })
    }

    #[rstest]
    #[case(digest(10, 10, 100.0), digest(10, 10, 101.5), "ok")]
    #[case(digest(10, 10, 100.0), digest(10, 10, 120.0), "mismatch")]
    #[case(digest(10, 10, 100.0), digest(10, 11, 100.0), "mismatch")]
    #[case(digest(250, 1, 0.0), digest(200, 1, 0.0), "ok")]
    #[case(digest(250, 1, 0.0), digest(100, 1, 0.0), "mismatch")]
    #[case(digest(164, 2, 0.0), digest(220, 2, 0.0), "ok")]
    #[case(digest(100, 2, 0.0), digest(220, 2, 0.0), "mismatch")]
    #[case(digest(100, 2, 0.0), digest(100, 1, 0.0), "mismatch")]
    #[case(None, digest(10, 10, 1.0), "n/a")]
    fn parity_compares_size_mean_and_counts(
        #[case] a: Option<Digest>,
        #[case] b: Option<Digest>,
        #[case] expected: &str,
    ) {
        assert_eq!(parity(a, b), expected);
    }

    #[rstest]
    #[case(["ok", "mismatch"], "mismatch")]
    #[case(["n/a", "ok"], "ok")]
    #[case(["n/a", "n/a"], "n/a")]
    fn parity_verdicts_fold_worst_first(#[case] checks: [&'static str; 2], #[case] expected: &str) {
        assert_eq!(combine_parity(checks), expected);
    }

    #[test]
    fn stats_are_ordered_and_adaptive() {
        let stats = time_stats(5, || {
            std::hint::black_box(2u64.pow(3));
        });
        assert!(stats.p10 <= stats.median && stats.median <= stats.p90);
        assert!(stats.iters >= 5 && stats.noise() >= 0.0);
    }

    #[test]
    fn calibration_has_floor_rows() {
        let floor = calibration();
        assert!(floor.contains_key("empty_closure") && floor["alloc_640x480x3"] >= 0.0);
    }

    #[test]
    fn rounding_and_timing_produce_non_negative_values() {
        assert_eq!(round3(1.23456), 1.235);
        assert!(
            time_ms(3, || {
                std::hint::black_box(1u64.wrapping_add(1));
            }) >= 0.0
        );
    }
}
