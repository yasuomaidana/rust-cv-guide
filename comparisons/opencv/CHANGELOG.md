# Changelog

## Unreleased

- Initial OpenCV 5.1.0 vs Pure Rust (`image`/`imageproc`) vs `oxipix` release benchmark runner.
- [RUSTCVGUID-156] Fair-probe harness: `run.sh` measures a default and an optimised (fat LTO, one codegen unit, `target-cpu=native`) Rust build; OpenCV is timed with a reused and a freshly allocated output; adaptive iteration counts (>= 200 ms per series) with median, p10, p90 and MAD; calibration rows (empty closure, allocate-and-drop per input size); parity digests (size and mean, or element counts) flag rows where the backends do different work; OpenCV HAL, SIMD and threading build lines are recorded.
- [RUSTCVGUID-184] Parity digests: shift inliers (h = 2) beside element counts (h = 1); feature_description runs FAST + BRIEF on every side (OpenCV via xfeatures2d); canny uses the L2 gradient, laplace the same normalisation and Hough lines the same suppression as the Rust snippets.
- [RUSTCVGUID-187] `oxipix_next` backend: `Cargo.toml` depends on the oxipix `imgproc` branch, `src/next.rs` maps every row to the matching kernel with the tutorial's parameters, rows carry `oxipix_next_ms`, `oxipix_next_opt_ms`, `oxipix_next_stats`, `oxipix_next_digest`.
- [RUSTCVGUID-188] `opencv_mt_ms` on every row, `size_sweep` rows (`src/sweep.rs`, `run_sweep` in `bench.cpp`), `opencv_threads` and `opencv_opencl` in the environment.
- [RUSTCVGUID-188] `oxipix_next_mt_ms`: oxipix kernels on all threads, measured in a rayon pool; the dependency now enables oxipix `parallel` and points at the OXI-97 branch.
- [RUSTCVGUID-189] `opencv_crate_ms` and `opencv_crate_mt_ms` on rows and sweep rows (`src/ocv.rs`, the guide's `opencv` examples included by path); `run.sh` sets the clang and OpenCV library paths the crate needs.
- [RUSTCVGUID-191] `oxipix` is the second Rust backend (`src/oxi.rs`, one pinned `oxipix` dependency): row fields `oxipix_next_*` are now `oxipix_*`, the earlier second-backend fields are gone, and `find_contours` has an `oxipix` kernel. `feature_detection_orb` has no `oxipix` backend until ORB exists (OXI-143).
