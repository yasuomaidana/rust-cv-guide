---
title: Performance priority queue
---

Operations where the best Rust backend is still slower than OpenCV 5.1.0, biggest gap first. Gaps compare each crate against OpenCV timed with a freshly allocated output, and `opt` is the fat-LTO, native-CPU build. `probe-mismatch` means the backends do different work, so fix the benchmark before trusting the ratio.

**Pick an item:** open its issue, say you are taking it, and set `owner` for it in `catalog/perf_queue.yaml` in your pull request. See `CONTRIBUTING.md` for how to run the benchmarks. The preferred place for a fix is `oxipix`, then a pull request to `imageproc`.

- **Machine load:** highest load average 267 during the run. A load of 10 or more makes these numbers indicative only: confirm a gap or a fix on an idle machine before acting on it.

| Rank | Operation | Best gap | Per-crate gap vs OpenCV | Parity | Status | Issue | Owner |
|---|---|---|---|---|---|---|---|
| 1 | Distance transform (L2) | 1.7x | image/imageproc 4.4x (4.1x opt)<br>oxipix 1.7x (1.8x opt) | n/a | fix-proposed | [#57](https://github.com/yasuomaidana/rust-cv-guide/issues/57) | unclaimed |
| 2 | PSNR | 1.4x | image/imageproc 36.7x (22.1x opt)<br>oxipix 1.4x (12.2x opt) | n/a | researched | [#58](https://github.com/yasuomaidana/rust-cv-guide/issues/58) | unclaimed |

## Why it is slower, and the fix

- **Distance transform (L2)** (fix-proposed): OpenCV's `distanceTransform(DIST_L2, 3)` is a two-pass 3x3 chamfer approximation (distransform.cpp, forward and backward mask), i.e. it does less work than an exact Euclidean transform. `imageproc::distance_transform` is exact (Felzenszwalb and Huttenlocher style) and uses wider intermediate types, so part of the gap is different work, not slowness. *Fix:* oxipix wave 3: 3x3 chamfer variant with an exact-Euclidean option, and mark the row's semantic difference. Implemented and benchmarked in https://github.com/yasuomaidana/oxipix/pull/7 (released in oxipix 0.2.0). oxipix 0.2.0 (crates.io), indicative run of 2026-12-14 (highest load average 36): 3.91x of OpenCV on one thread, 3.76x on all threads. Preliminary oxipix `af9ca68` run of 2026-12-30 (loaded machine, highest load average 267.42, indicative only): 1.65x of OpenCV on one thread (opt 1.71x), 1.89x on all threads (1.196 ms vs 0.726 ms OpenCV).
- **PSNR** (researched): `cv::PSNR` computes the squared error in one hand-written SIMD pass. `oxipix` sums the squared differences in a plain block loop and leaves vectorisation to the compiler. *Fix:* Explicit SIMD accumulation in `oxipix` `color::quality::mse`. The fused single pass of https://github.com/yasuomaidana/oxipix/pull/7 (released in oxipix 0.2.0, unchanged in 0.2.1) beat the earlier hand-written `absdiff` / `sum` chain (0.12x), but that chain is not `cv::PSNR`; measured 2026-12-15 against `cv::PSNR`: 1.38x of OpenCV on one thread (0.018 ms against 0.013 ms). Preliminary oxipix `af9ca68` run of 2026-12-30 (loaded machine, highest load average 267.42, indicative only): 1.42x of OpenCV on one thread (opt 12.61x at 0.391 ms vs 0.031 ms), 1.30x on all threads.

## At parity

| Operation | OpenCV | Best crate | Per-crate gap |
|---|---|---|---|
| addWeighted (0.5 / 0.5) | 0.14 ms | oxipix | image/imageproc 5.6x (5.1x opt)<br>oxipix 0.3x (0.3x opt) |
| Contrast + brightness (a=1.3, b=40) | 0.18 ms | oxipix | image/imageproc 11.7x (10.7x opt)<br>oxipix 0.6x (0.6x opt) |
| SSIM (11x11 Gaussian) | 54.04 ms | oxipix | image/imageproc 3.0x (0.4x opt)<br>oxipix 1.2x (0.2x opt) |
| FAST-9 corners (t=30, 3x3 non-max suppression, uncapped) | 1.84 ms | oxipix | image/imageproc 62.1x (5.0x opt)<br>oxipix 0.5x (0.4x opt) |
| ORB detect, no descriptors (250 features, 8 levels, scale 1.2, FAST t=20, 31x31 patch) | 56.09 ms | oxipix | image/imageproc 1.3x (0.2x opt)<br>oxipix 0.6x (0.1x opt) |
| FAST + BRIEF matching (t=20, 250 kp, up to 32 bits) | 41.49 ms | oxipix | image/imageproc 4.5x (0.9x opt)<br>oxipix 0.2x (0.1x opt) |
| Perspective unwarp (4-point quad) | 2.26 ms | oxipix | image/imageproc 46.6x (6.8x opt)<br>oxipix 0.8x (0.9x opt) |
| Otsu binary threshold | 0.10 ms | oxipix | image/imageproc 1.2x (1.2x opt)<br>oxipix 0.7x (0.8x opt) |
| HSV red range mask | 0.41 ms | oxipix | image/imageproc 1.8x (1.9x opt)<br>oxipix 0.7x (0.7x opt) |
| Histogram equalisation | 0.73 ms | oxipix | image/imageproc 1.4x (1.7x opt)<br>oxipix 0.7x (0.7x opt) |
| Erode (5x5 square, r=2) | 0.03 ms | oxipix | image/imageproc 26.9x (24.9x opt)<br>oxipix 0.8x (0.8x opt) |
| Top-hat morphology (7x7, r=3) | 0.08 ms | oxipix | image/imageproc 16.1x (38.4x opt)<br>oxipix 0.8x (0.8x opt) |
| Find contours + approxPolyDP | 0.53 ms | oxipix | image/imageproc 2.8x (3.1x opt)<br>oxipix 0.6x (0.7x opt) |
| Box blur (5x5, r=2) | 0.76 ms | oxipix | image/imageproc 10.0x (10.8x opt)<br>oxipix 0.3x (0.4x opt) |
| Gaussian blur (sigma=1.1) | 0.66 ms | oxipix | image/imageproc 9.3x (11.0x opt)<br>oxipix 0.4x (0.7x opt) |
| Median filter (5x5, r=2) | 1.35 ms | oxipix | image/imageproc 57.3x (51.2x opt)<br>oxipix 0.4x (0.4x opt) |
| Bilateral filter (d=5, r=2, sc=30) | 2.25 ms | oxipix | image/imageproc 22.4x (13.1x opt)<br>oxipix 1.2x (1.4x opt) |
| 2D convolution (5x5 box kernel) | 1.85 ms | oxipix | image/imageproc 7.8x (7.1x opt)<br>oxipix 0.2x (0.2x opt) |
| Gaussian blur + Laplacian edge | 4.08 ms | oxipix | image/imageproc 3.1x (1.9x opt)<br>oxipix 0.2x (0.2x opt) |
| Sobel X derivative | 0.48 ms | oxipix | image/imageproc 28.9x (24.3x opt)<br>oxipix 0.3x (0.3x opt) |
| Gaussian blur + Canny (50/150) | 16.67 ms | oxipix | image/imageproc 3.5x (3.6x opt)<br>oxipix 0.2x (0.2x opt) |
| Canny + standard Hough lines | 81.18 ms | oxipix | image/imageproc 2.5x (0.8x opt)<br>oxipix 0.5x (0.2x opt) |
| Canny + circle Hough (r=15..40) | 30.07 ms | oxipix | oxipix 0.1x (0.1x opt) |
| 3-level pyrDown | 0.15 ms | oxipix | image/imageproc 98.4x (71.8x opt)<br>oxipix 0.6x (0.8x opt) |
| Rotate 30 deg + scale 0.6 | 1.47 ms | oxipix | image/imageproc 10.1x (10.8x opt)<br>oxipix 0.5x (0.6x opt) |
| Template match (TM_SQDIFF) | 26.47 ms | oxipix | image/imageproc 13.9x (104.2x opt)<br>oxipix 0.1x (0.1x opt) |
