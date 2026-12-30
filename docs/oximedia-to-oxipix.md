# From oximedia to oxipix (0.2.0, now 0.2.1)

Ticket RUSTCVGUID-191 (pull request #76). Until this change the guide showed `oximedia-cv` 0.2.1 as the second Rust
solution beside `image`/`imageproc`. Now `oxipix` 0.2.0 from crates.io is the second solution everywhere: the
snippets, the live WebAssembly demos and the benchmark harness (`comparisons/opencv`). No git dependency is left
(the branch had pinned oxipix main `95f1727` until 0.2.0 was published). `snippets` and `live` use
`default-features = false, features = ["imgproc", "vectorize"]` (no `mosaic` any more); the harness adds `mosaic`
and `parallel`.

Timing ratios below are `oxipix_ms / opencv_ms` (or `oximedia_ms / opencv_ms`), one thread, default release build,
320x240 or the tutorial's own picture; below 1.0 is faster than OpenCV 5.1.0. The old figures come from the catalog
on `main` before this change (2026-12-05 run, oximedia-cv 0.2.1; three rows that oximedia did not cover were
measured on oxipix 0.1.0). Contrast + brightness, distance transform and template matching had no second solution
before; on 0.2.0 they measure 2.11x, 3.89x and 0.53x in the harness, without a snippet yet. The new figures come from the 2026-12-14 run on
oxipix 0.2.0 and are **indicative**: the machine was busy (highest load average 36 during the benchmark run, 89
during the adoption gate run). They must be confirmed on an idle machine before any perf-gap issue is closed.

## oxipix 0.2.1

Ticket RUSTCVGUID-198. `snippets`, `live`, `snippets-opencv` and the harness now use `oxipix` 0.2.1 (crates.io,
2026-12-15). It adds three things:

- `imgproc::orb`: ORB detection and description equal to `cv::ORB` keypoint for keypoint and byte for byte (scale
  pyramid, Harris ranking, orientation, rotated BRIEF). The parity tests are in
  `comparisons/opencv/src/parity.rs`. This satisfies [yasuomaidana/oxipix#47](https://github.com/yasuomaidana/oxipix/issues/47)
  (Plane OXI-143). The issue and the ticket are still open: closing them is left to the maintainer.
- `ResizeCompat::Exact`, an OpenCV-compatible resize mode.
- A GPU ORB (the guide does not use it).

No other kernel changed between 0.2.0 and 0.2.1 (only plumbing), so the 0.2.0 tables below still describe the
kernels the guide calls. The guide uses the new ORB as a second `oxipix` alternative (tab label "oxipix ORB") in
`tutorial_feature_detection` (`snippets/examples/oxipix_features/orb.rs`) and `tutorial_feature_description`
(`snippets/examples/oxipix_features/orb_match.rs`), with live demos.

**Benchmark data note (pre-RUSTCVGUID-205):** `catalog/perf_gate.json` still holds the 2026-12-14 measurements on
oxipix 0.2.0; `catalog/benchmarks.json` was superseded by the preliminary `af9ca68` run below (see next section). A
0.2.1/`af9ca68` run of `comparisons/opencv/run.sh` and `run.sh gate` on an idle machine is still pending.

## Preliminary benchmark run on oxipix HEAD `af9ca68` (2026-12-30)

Ticket RUSTCVGUID-205. `comparisons/opencv/run.sh` was run against `oxipix` pinned at git commit `af9ca68`
(`RUSTCVGUID-204`, with the `fft` feature enabled). All 54 unit and same-pixel parity tests in
`comparisons/opencv` passed before the run (`find_contours`, `pyramids`, `fast`, `orb` keypoint-for-keypoint and
byte-for-byte, and the ORB row count/position/label checks).

**Heavy load caveat:** the run was deliberately taken without waiting for an idle machine, and
`environment.max_load_average` reached **267.42** (vs 6.36 on the previous `benchmarks.json` baseline). Because
`bench_cpp` and the two Rust runners experienced different transient CPU contention (OpenCV single-thread times
inflated 2x–88x on several rows, and relative MAD reached 28–67% on noisier series), **ratios vs OpenCV are
preliminary/indicative only**. No GitHub perf-gap issue has been closed and no `status` in `catalog/perf_queue.yaml`
was changed. `catalog/perf_gate.json` was not re-run.

### ORB (`feature_detection_orb`) — first measured `oxipix` time

- Parity: `ok` (250 keypoints matching `cv::ORB::create(250)->detect`).
- One thread, default release: **33.957 ms** (`p10=8.374`, `p90=74.775`, `mad=22.643` / 66.7%, 18 iters) vs OpenCV
  **80.632 ms** (0.42x).
- One thread, optimised (`fat-lto+cgu1+native`): **5.741 ms** (0.07x vs the loaded 80.632 ms OpenCV; for rough
  context, the earlier idle-ish OpenCV time was 4.751 ms).
- All threads: **20.250 ms** vs OpenCV MT **56.829 ms** (0.36x).

### Absolute `oxipix` time changes vs 0.2.0 baseline (even under load 267.42)

Even with far higher machine load, several `oxipix` kernels ran strictly faster in absolute wall time than the
previous `benchmarks.json` (`0.2.0`, load 6.36):

| Benchmark | Previous `oxipix_ms` | `af9ca68` `oxipix_ms` | Speedup | Notes |
|---|---:|---:|---:|---|
| `smoothing_median` (5x5 RGB) | 3.162 ms | 0.501 ms | **6.31x** | Confirmed across size sweep: small 7.185→1.061 ms (6.77x), medium 48.281→6.677 ms (7.23x), big 196.010→31.207 ms (6.28x) |
| `filter_2d` (5x5 RGB) | 0.790 ms | 0.391 ms | **2.02x** | |
| `erosion` (5x5 grey) | 0.037 ms | 0.022 ms | **1.68x** | 0.0% MAD (4752 iters); sweep also faster across all 3 sizes |
| `adding_images` (320x240 RGB) | 0.064 ms | 0.039 ms | **1.64x** | |
| `basic_linear_transform` (600x400 RGB) | 0.136 ms | 0.102 ms | **1.33x** | |
| `laplace` (640x480 grey) | 0.746 ms | 0.666 ms | **1.12x** | |
| `smoothing_bilateral` (d=5 RGB) | 2.989 ms | 2.704 ms | **1.11x** | Noisy (29.7% MAD); sweep small & big also faster |
| `opening_closing_hats` (7x7 grey) | 0.070 ms | 0.068 ms | **1.03x** | |

Notable noise/anomalies to re-check on an idle machine:

- `psnr`: default release 0.044 ms vs 0.031 ms (1.42x), MT 0.039 ms vs 0.030 ms (1.30x), but `oxipix_opt_ms`
  (`fat-lto+cgu1+native`) measured **0.391 ms** (12.61x; the 0.2.0 baseline also showed `oxipix_opt_ms` slower than
  default release, 0.159 ms vs 0.018 ms).
- `homography` (1.08x default / 1.15x opt / 0.65x MT), `distance_transform` (1.65x / 1.71x / 1.89x), and
  `hough_lines` (0.81x / 0.32x / 1.65x MT) remain above 1.05x on at least one mode.
- No benchmark or size-sweep row had `parity: "mismatch"`, and no row had `oxipix_vs_opencv >= 3.0` or
  `oxipix_vs_rust >= 3.0` in this loaded run.

## Per tutorial

| Tutorial | oximedia API (old) | oxipix 0.2.0 API (new) | Behaviour change | Old ratio | New ratio |
|---|---|---|---|---|---|
| `tutorial_gausian_median_blur_bilateral_filter` (box) | `image::BoxBlur` | `imgproc::blur::box_blur` | none | 6.64x | 0.94x |
| same (Gaussian) | `image::GaussianBlur` | `imgproc::blur::gaussian_blur` (any sigma, window from sigma) | none | 23.68x | 1.36x |
| same (median) | `image::MedianFilter` | `imgproc::median::median_blur` | none | 88.54x | 7.46x |
| same (bilateral) | `image::BilateralFilter` | `imgproc::bilateral::bilateral_filter` | none | 42.27x | 3.94x |
| `tutorial_laplace_operator` | `image::{GaussianBlur, LaplacianEdge}` | `imgproc::blur::gaussian_blur` + `imgproc::gradient::{laplacian, normalize_abs}` | none | 8.88x | 0.93x |
| `tutorial_canny_detector` | `image::CannyEdge` | `imgproc::canny::canny` | none | 9.91x | 0.69x |
| `tutorial_hough_lines` | `hough_transform::HoughAccumulator` + own peak suppression | `imgproc::canny::canny` + `imgproc::hough::hough_lines` | 21 lines on the sample (was 11): a different accumulator and peak rule | 6.40x | 0.59x |
| `tutorial_hough_circle` | `hough_transform::hough_circles` | `imgproc::hough::{CircleParams, hough_circles}` (does its own edge detection) | 24 circles (was 23) | 15.91x | 0.23x |
| `tutorial_erosion_dilatation` | `image::morph::{erode, dilate}` | `imgproc::morph::{erode, dilate}` + `imgproc::threshold::{otsu_level, threshold_binary}` | none | 327.40x | 3.45x |
| `tutorial_opening_closing_hats` | `image::morph::{open, close, gradient, top_hat, black_hat}` | `imgproc::morph::{open, close, gradient, top_hat, black_hat}` | none | 483.79x | 2.30x |
| `tutorial_histogram_equalization` | `image::histogram_ext::equalize_histogram` | `imgproc::equalize::equalize_hist` | none | 1.21x | 1.23x |
| `tutorial_filter_2d` | `image::filter::ConvolutionKernel` | `imgproc::filter2d::filter2d` | none | 13.18x | 1.24x |
| `tutorial_sobel_derivatives` | `image::SobelEdge` (with normalisation) | `imgproc::gradient::{sobel_x, sobel_y, scale_abs}` + `imgproc::arith::add_weighted` | the third picture is `addWeighted(\|gx\|, \|gy\|)` as in the OpenCV tutorial, not the gradient magnitude | 6.24x | 0.74x |
| `tutorial_threshold_inRange` | `image::convert::rgb_to_hsv` + own range test | `imgproc::threshold::{HsvRange, in_range_hsv}` (fused) | hue is 0..255 (full range), not OpenCV's 0..180 | 3.59x | 1.96x |
| `tutorial_pyramids` | `image::resize::{ImagePyramid, resize_image}` | `imgproc::pyramid::{pyr_down, pyr_up}` | goes down and back up (the "still working on it" note for OXI-142 is gone); `pyr_down` uses `BORDER_REFLECT_101` and is bit-exact with OpenCV | 19.27x | 0.74x |
| `tutorial_warp_affine` | `transform::affine::{AffineTransform, warp_affine_image}` | `imgproc::warp::warp_affine` | none | 7.00x | 2.07x |
| `tutorial_adding_images` | `interpolate` blender | `imgproc::arith::add_weighted` (with `gamma`) | none | 13.63x | 1.68x |
| `tutorial_video_input_psnr_ssim` (PSNR) | `quality::psnr::calculate_buffer_psnr` | `imgproc::quality::psnr` | none | 2.96x | 0.12x |
| same (SSIM) | `quality::ssim::calculate_ssim` | `imgproc::quality::ssim` | none | 35.80x | 1.58x |
| `tutorial_feature_detection` (FAST) | `detect::corner::FastDetector` | `imgproc::features::{fast, fast9, suppress_non_max, strongest}` | `fast(image, t, true)` is exact `cv::FAST` (score and 3x3 suppression) | 13.10x | 0.17x |
| `tutorial_feature_detection` (ORB) | `feature_extract::OrbExtractor` | 0.2.0: missing, alternative removed. 0.2.1: `imgproc::orb` | ORB alternative back, now equal to `cv::ORB` (detection only in the benchmark row, as `bench.cpp`) | 1.11x | not measured yet |
| `tutorial_feature_description` | `FastDetector` + `feature_extract::{BriefDescriptor, match_descriptors}` | `imgproc::features::{fast, brief, match_nearest, strongest}` with the shared `brief::pairs` | plain BRIEF, no orientation | 6.96x | 1.30x |
| `tutorial_homography` | none (old figure: oxipix 0.1.0 `mosaic::unwarp_quad_rgba`) | `imgproc::warp::{homography, warp_perspective}` | the page is `w` x `h` (was `(w-1)` x `(h-1)`); mean difference to imageproc 0.0895 grey levels (was 3.5175), test bound tightened from 4.0 to 0.1 | 11.46x | 1.51x |
| `tutorial_threshold` | none (old figure: oxipix 0.1.0) | `vectorize::otsu_threshold` | none | 5.53x | 1.09x |
| `tutorial_find_contours` | none (old figure: oxipix 0.1.0 vectorize) | `vectorize::{trace_moore_neighbor_contours, simplify_rdp}`; the harness times `imgproc` contours with a parity digest | parity `ok` (was `n/a`) | 1.66x | 2.99x |

The new snippets are `snippets/examples/oxipix_features/fast.rs` and `snippets/examples/oxipix_features/brief_match.rs`,
with rstest tests in `snippets/tests/oxipix_features/`. The live demos have the matching `features_detect_oxipix`,
`match_features_oxipix` and `match_pair_oxipix` exports.

## Missing in oxipix

None for oximedia parity. The only feature that 0.2.0 lacked was ORB:

| Feature | Needed by | Tracking |
|---|---|---|
| ORB (oriented FAST, rotated BRIEF, scale pyramid, Harris ranking) | `tutorial_feature_detection`, `tutorial_feature_description` | [yasuomaidana/oxipix#47](https://github.com/yasuomaidana/oxipix/issues/47), Plane OXI-143: implemented in 0.2.1 (`imgproc::orb`) and used by the guide since RUSTCVGUID-198; both still open for the maintainer to close. `catalog/coverage/features.yaml` no longer carries an `oxipix_ticket`. |

Checked and present, so not filed: `add_weighted` with a `gamma` term (Plane OXI-87 can be closed), a Gaussian with
any sigma and window, Hough circles, top-hat and black-hat, histogram equalisation.

Differences of convention or scope, not filed as missing features:

- No whole-picture `RGB2HSV`: oxipix has a per-pixel `rgb_to_hsv_full` and the fused `in_range_hsv`; hue runs 0..255.
- `laplacian` has no `ksize > 1`.
- Morphology takes rectangular windows only (no cross or ellipse structuring elements).
- PSNR and SSIM work on grey pictures (no colour variant).

ORB is not on this list: the 0.2.1 `imgproc::orb` follows `cv::ORB` exactly. The difference in the
`feature_detection_orb` benchmark row is on the pure-Rust side (`imageproc` has no ORB, so its column times the lighter
single-level `oriented_fast`); the row's `warning_note` says so.

## Performance gaps

Status in `catalog/perf_queue.yaml` after the indicative 0.2.0 run (not yet re-measured on 0.2.1) (ratios of the best build, one thread / all threads).
The adoption rule is oxipix at most 1.05x OpenCV. **No perf-gap issue has been closed or commented on**: every
`fixed` entry waits for an idle-machine re-run.

Solved candidates (status `fixed`, pending confirmation):

| Item | Issue | One thread | All threads |
|---|---|---|---|
| FAST detection | [#56](https://github.com/yasuomaidana/rust-cv-guide/issues/56) | 0.26x | 0.08x |
| Pyramids | [#42](https://github.com/yasuomaidana/rust-cv-guide/issues/42) | 0.73x | 0.67x |
| Feature description | [#66](https://github.com/yasuomaidana/rust-cv-guide/issues/66) | 0.61x | 0.73x (noisy series, default build 1.31x) |
| PSNR | [#58](https://github.com/yasuomaidana/rust-cv-guide/issues/58) | 0.12x | 0.19x |
| Box blur | [#51](https://github.com/yasuomaidana/rust-cv-guide/issues/51) | 0.93x | 0.51x |
| Sobel | [#52](https://github.com/yasuomaidana/rust-cv-guide/issues/52) | 0.63x | 0.67x |
| Hough lines | [#60](https://github.com/yasuomaidana/rust-cv-guide/issues/60) | 0.58x | 0.99x |

At parity on one thread, still open because of the all-threads gap: Canny
([#47](https://github.com/yasuomaidana/rust-cv-guide/issues/47), 0.72x / 2.15x), Laplacian
([#54](https://github.com/yasuomaidana/rust-cv-guide/issues/54), 0.98x / 1.30x), template matching
([#39](https://github.com/yasuomaidana/rust-cv-guide/issues/39), 0.58x / 1.15x).

Undecided: find contours ([#61](https://github.com/yasuomaidana/rust-cv-guide/issues/61), 1.05x optimised build, but the
default build is 2.98x with a relative MAD above 50 %; 2.59x on all threads).

Still above 1.05x (open):

| Item | Issue | One thread | All threads |
|---|---|---|---|
| Median filter | [#40](https://github.com/yasuomaidana/rust-cv-guide/issues/40) | 7.42x | 34.66x |
| Distance transform | [#57](https://github.com/yasuomaidana/rust-cv-guide/issues/57) | 3.91x | 3.76x |
| Bilateral filter | [#45](https://github.com/yasuomaidana/rust-cv-guide/issues/45) | 3.89x | 1.93x |
| Erode | [#41](https://github.com/yasuomaidana/rust-cv-guide/issues/41) | 3.36x | 3.45x |
| Top-hat | [#44](https://github.com/yasuomaidana/rust-cv-guide/issues/44) | 2.23x | 2.15x |
| Rotate + scale | [#49](https://github.com/yasuomaidana/rust-cv-guide/issues/49) | 2.07x | 1.25x |
| Contrast + brightness | [#53](https://github.com/yasuomaidana/rust-cv-guide/issues/53) | 1.77x | 5.75x |
| addWeighted | [#50](https://github.com/yasuomaidana/rust-cv-guide/issues/50) | 1.68x | 3.05x |
| SSIM | [#59](https://github.com/yasuomaidana/rust-cv-guide/issues/59) | 1.55x | 1.67x |
| Perspective unwarp | [#48](https://github.com/yasuomaidana/rust-cv-guide/issues/48) | 1.48x | 2.03x |
| Gaussian blur | [#46](https://github.com/yasuomaidana/rust-cv-guide/issues/46) | 1.34x | 1.62x |
| HSV range mask | [#63](https://github.com/yasuomaidana/rust-cv-guide/issues/63) | 1.29x | 2.04x |
| 2D convolution | [#55](https://github.com/yasuomaidana/rust-cv-guide/issues/55) | 1.23x | 0.42x |
| Histogram equalisation | [#64](https://github.com/yasuomaidana/rust-cv-guide/issues/64) | 1.16x | 0.57x |
| Otsu threshold | [#62](https://github.com/yasuomaidana/rust-cv-guide/issues/62) | 1.06x | 1.12x |

`catalog/perf_gate.json` holds the indicative adoption gate run; `cvg-tools perf-gate` fails on it because of the
open gaps above. CI does not run `perf-gate`, so this does not block the pull request; it is the measurement to
repeat on an idle machine.

## Next

1. Re-run `comparisons/opencv/run.sh` and `run.sh gate` on oxipix 0.2.1 on an idle machine (load below 10); this also
   fills the `oxipix` time of the `feature_detection_orb` row.
2. Close each perf-gap issue whose item stays at or below 1.05x, with the commit, the command and the three times.
3. Close Plane OXI-87 (`add_weighted` with `gamma` exists).
4. Close oxipix#47 and Plane OXI-143 (ORB released in 0.2.1 and used by the guide); the maintainer decides.
