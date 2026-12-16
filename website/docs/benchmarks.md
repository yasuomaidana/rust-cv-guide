---
title: Performance benchmarks
---

Every implemented tutorial measured with native **OpenCV** (C++), the Rust **`opencv`** crate, **`oxipix`** and the pure-Rust snippet (`image` + `imageproc`).

OpenCV is the reference. The ratio is green when `oxipix` is at least 5% faster than OpenCV, amber when it is more than 5% slower and red from 3x. The `opencv` crate column calls the same OpenCV from Rust, including the copies between `image` buffers and `Mat`s.

- **Host / profile:** macos aarch64 (`cargo run --release`)
- **OpenCV:** 5.1.0
- **Crates:** `imageproc` 0.27.0
- **oxipix source:** 0.2.0 (crates.io) (imgproc + parallel)
- **Machine load:** highest load average 6.4 during the run.

| Tutorial | Operation | Input | OpenCV (C++) | `opencv` crate | oxipix | oxipix / OpenCV | Pure Rust | Notes |
|---|---|---|---|---|---|---|---|---|
| [Adding (blending) two images using OpenCV](opencv/core/tutorial_adding_images.mdx) | addWeighted (0.5 / 0.5) | 320x240 RGB | 0.038 ms | 0.048 ms | 0.064 ms | <span class="perf-slower">1.68x</span> | 0.248 ms | `oxipix` computes each value in `f32`, then clamps and rounds it, in a loop left to the auto-vectoriser; OpenCV uses a hand-written SIMD saturating loop. |
| [Changing the contrast and brightness of an image!](opencv/core/tutorial_basic_linear_transform.mdx) | Contrast + brightness (a=1.3, b=40) | 600x400 RGB | 0.064 ms | 0.085 ms | 0.136 ms | <span class="perf-slower">2.13x</span> | 0.448 ms | `oxipix` computes each value in `f32`, then clamps and rounds it, in a loop left to the auto-vectoriser; OpenCV uses a hand-written SIMD saturating loop. |
| [Video Input with OpenCV and similarity measurement](opencv/app/tutorial_video_input_psnr_ssim.mdx) | PSNR | 640x480 grey | 0.013 ms | 0.026 ms | 0.018 ms | <span class="perf-slower">1.38x</span> | 0.389 ms | `oxipix` sums the squared differences in a plain block loop left to the auto-vectoriser; `cv::PSNR` is hand-written SIMD. Both calls take under 0.02 ms here. |
| [Video Input with OpenCV and similarity measurement](opencv/app/tutorial_video_input_psnr_ssim.mdx) | SSIM (11x11 Gaussian) | 640x480 grey | 3.075 ms | 3.238 ms | 5.813 ms | <span class="perf-slower">1.89x</span> | 5.889 ms | `oxipix` blurs five `f32` planes tap by tap and then computes the map one window at a time in `f64`; OpenCV's blurs and element-wise operations are vectorised in `f32`. |
| [Feature Detection](opencv/features/tutorial_feature_detection.mdx) | FAST-9 corners (t=30, 3x3 non-max suppression, uncapped) | 868x600 grey | 0.571 ms | 0.628 ms | 0.170 ms | <span class="perf-faster">0.30x</span> | 3.238 ms | — |
| [Feature Detection](opencv/features/tutorial_feature_detection.mdx) | ORB detect, no descriptors (250 features, 8 levels, scale 1.2, FAST t=20, 31x31 patch) | 868x600 grey | 4.751 ms | 5.244 ms | — | — | 2.238 ms | Different work on the pure-Rust side: `imageproc` has no ORB, so the image + imageproc column times `imageproc::corners::oriented_fast` (one level, FAST threshold 30, at most 250 keypoints, no pyramid, no Harris ranking). OpenCV (`cv::ORB::create(250)->detect`) and `oxipix::imgproc::orb::orb_detect` both run ORB detection without descriptors (8-level pyramid, FAST threshold 20, Harris ranking, intensity-centroid angle), and `comparisons/opencv/src/parity.rs` checks that oxipix returns OpenCV's keypoints (and, with `detectAndCompute`, its descriptor bytes). Compare oxipix with OpenCV; the imageproc time is not the same work and is not a speed-up over either. |
| [Feature Description](opencv/features/tutorial_feature_description.mdx) | FAST + BRIEF matching (t=20, 250 kp, up to 32 bits) | 868x600 vs 856x593 grey | 2.372 ms | 2.419 ms | 1.368 ms | <span class="perf-faster">0.58x</span> | 12.211 ms | — |
| [Basic concepts of the homography explained with code](opencv/features/tutorial_homography.mdx) | Perspective unwarp (4-point quad) | 640x480 RGB | 0.588 ms | 0.614 ms | 0.883 ms | <span class="perf-slower">1.50x</span> | 3.828 ms | `oxipix` locates each source position in `f32` and gathers the four neighbours with scalar loads before blending on vectors; OpenCV's remap is hand-vectorised. |
| [Basic Thresholding Operations](opencv/imgproc/tutorial_threshold.mdx) | Otsu binary threshold | 384x303 grey | 0.030 ms | 0.035 ms | 0.036 ms | <span class="perf-slower">1.20x</span> | 0.045 ms | `oxipix` and OpenCV both build a histogram first; OpenCV then applies a SIMD compare (`thresh.cpp`). The gap is a few microseconds and has not been profiled. |
| [Thresholding Operations using inRange](opencv/imgproc/tutorial_threshold_inRange.mdx) | HSV red range mask | 320x240 RGB | 0.125 ms | 0.130 ms | 0.261 ms | <span class="perf-slower">2.09x</span> | 0.195 ms | `oxipix` converts and tests one pixel at a time; OpenCV runs `cvtColor` and `inRange` as SIMD passes. |
| [Histogram Equalization](opencv/imgproc/tutorial_histogram_equalization.mdx) | Histogram equalisation | 640x480 grey | 0.255 ms | 0.268 ms | 0.321 ms | <span class="perf-slower">1.26x</span> | 0.352 ms | `oxipix` builds the histogram and applies the lookup table in scalar loops. The gap to `equalizeHist` has not been profiled. |
| [Eroding and Dilating](opencv/imgproc/tutorial_erosion_dilatation.mdx) | Erode (5x5 square, r=2) | 384x303 grey | 0.010 ms | 0.014 ms | 0.037 ms | <span class="perf-gap">3.70x</span> | 0.294 ms | `oxipix` builds each window minimum or maximum from a doubling table of whole-row passes left to the auto-vectoriser, with its own work buffers; OpenCV uses hand-written SIMD running minima and maxima (`MorphRowVec` / `MorphColumnVec`). |
| [More Morphology Transformations](opencv/imgproc/tutorial_opening_closing_hats.mdx) | Top-hat morphology (7x7, r=3) | 384x303 grey | 0.028 ms | 0.033 ms | 0.070 ms | <span class="perf-slower">2.50x</span> | 0.412 ms | `oxipix` builds each window minimum or maximum from a doubling table of whole-row passes left to the auto-vectoriser, with its own work buffers; OpenCV uses hand-written SIMD running minima and maxima (`MorphRowVec` / `MorphColumnVec`). |
| [Image Segmentation with Distance Transform and Watershed Algorithm](opencv/imgproc/tutorial_distance_transform.mdx) | Distance transform (L2) | 384x303 mask | 0.248 ms | 0.257 ms | 1.043 ms | <span class="perf-gap">4.21x</span> | 0.845 ms | The two calls do different work: OpenCV `DIST_L2` with a 3x3 mask is a two-pass chamfer approximation, while `oxipix` computes the exact Euclidean transform (Felzenszwalb and Huttenlocher) in `f32`. |
| [Finding contours in your image](opencv/imgproc/tutorial_find_contours.mdx) | Find contours + approxPolyDP | 560x420 mask | 0.159 ms | 0.180 ms | 0.177 ms | <span class="perf-slower">1.11x</span> | 0.508 ms | `oxipix` follows borders with bounds-checked indexing and builds one vector per contour. |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Box blur (5x5, r=2) | 451x300 RGB | 0.240 ms | 0.251 ms | 0.230 ms | 0.96x | 1.345 ms | — |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Gaussian blur (sigma=1.1) | 451x300 RGB | 0.198 ms | 0.209 ms | 0.272 ms | <span class="perf-slower">1.37x</span> | 1.732 ms | `oxipix` sums weighted rows into `u16` accumulators, left to the auto-vectoriser; OpenCV's 8-bit 5x5 Gaussian is a hand-written fixed-point SIMD kernel. |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Median filter (5x5, r=2) | 451x300 RGB | 0.435 ms | 0.448 ms | 3.162 ms | <span class="perf-gap">7.27x</span> | 17.663 ms | Both use a sorting-network median, but `oxipix` runs bubble passes (234 compare-exchanges for a 5x5 window on 16 lanes) where OpenCV uses a much shorter network (`median_blur.simd.hpp`). |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Bilateral filter (d=5, r=2, sc=30) | 451x300 RGB | 0.809 ms | 0.836 ms | 2.989 ms | <span class="perf-gap">3.69x</span> | 8.222 ms | `oxipix` uses OpenCV's lookup tables but evaluates the taps one pixel at a time in a scalar `f32` loop, while OpenCV vectorises it. |
| [Making your own linear filters!](opencv/imgproc/tutorial_filter_2d.mdx) | 2D convolution (5x5 box kernel) | 451x300 RGB | 0.667 ms | 0.693 ms | 0.790 ms | <span class="perf-slower">1.18x</span> | 3.230 ms | `oxipix` accumulates `f32` taps in a loop left to the auto-vectoriser; `cv::filter2D` is a hand-written SIMD correlation. |
| [Laplace Operator](opencv/imgproc/tutorial_laplace_operator.mdx) | Gaussian blur + Laplacian edge | 640x480 grey | 0.737 ms | 0.763 ms | 0.746 ms | 1.01x | 3.465 ms | — |
| [Sobel Derivatives](opencv/imgproc/tutorial_sobel_derivatives.mdx) | Sobel X derivative | 640x480 grey | 0.143 ms | 0.156 ms | 0.097 ms | <span class="perf-faster">0.68x</span> | 3.923 ms | — |
| [Canny Edge Detector](opencv/imgproc/tutorial_canny_detector.mdx) | Gaussian blur + Canny (50/150) | 640x480 grey | 2.278 ms | 2.252 ms | 1.787 ms | <span class="perf-faster">0.78x</span> | 17.670 ms | — |
| [Hough Line Transform](opencv/imgproc/tutorial_hough_lines.mdx) | Canny + standard Hough lines | 640x480 grey | 6.874 ms | 6.655 ms | 5.976 ms | <span class="perf-faster">0.87x</span> | 23.298 ms | — |
| [Hough Circle Transform](opencv/imgproc/tutorial_hough_circle.mdx) | Canny + circle Hough (r=15..40) | 384x303 grey | 3.969 ms | 3.983 ms | 0.906 ms | <span class="perf-faster">0.23x</span> | — | — |
| [Image Pyramids](opencv/imgproc/tutorial_pyramids.mdx) | 3-level pyrDown | 451x300 RGB | 0.045 ms | 0.051 ms | 0.039 ms | <span class="perf-faster">0.87x</span> | 1.827 ms | — |
| [Affine Transformations](opencv/imgproc/tutorial_warp_affine.mdx) | Rotate 30 deg + scale 0.6 | 512x512 RGB | 0.264 ms | 0.291 ms | 0.637 ms | <span class="perf-slower">2.41x</span> | 2.546 ms | `oxipix` locates each source position in `f32` and gathers the four neighbours with scalar loads before blending on vectors; OpenCV's remap is hand-vectorised. |
| [Template Matching](opencv/imgproc/tutorial_template_matching.mdx) | Template match (TM_SQDIFF) | 451x300 vs 40x40 grey | 1.628 ms | 1.649 ms | 1.067 ms | <span class="perf-faster">0.66x</span> | 121.218 ms | — |

## Summary by crate

Every operation with each crate's median time and gap to OpenCV (fresh output buffer). `opt` is the fat-LTO, native-CPU build. The ranked work list is the [performance queue](perf-queue.md).

| Operation | OpenCV (C++) | `opencv` crate | image/imageproc | oxipix | Best gap |
|---|---|---|---|---|---|
| Median filter (5x5, r=2) | 0.436 ms | 0.448 ms | 17.7 ms, 40.5x (41.8x opt) | 3.2 ms, 7.2x (7.1x opt) | 7.1x |
| Erode (5x5 square, r=2) | 0.010 ms | 0.014 ms | 0.3 ms, 29.4x (29.5x opt) | 0.0 ms, 3.7x (5.9x opt) | 3.7x |
| Bilateral filter (d=5, r=2, sc=30) | 0.809 ms | 0.836 ms | 8.2 ms, 10.2x (7.2x opt) | 3.0 ms, 3.7x (3.5x opt) | 3.5x |
| Distance transform (L2) | 0.248 ms | 0.257 ms | 0.8 ms, 3.4x (3.3x opt) | 1.0 ms, 4.2x (4.2x opt) | 3.3x |
| Top-hat morphology (7x7, r=3) | 0.028 ms | 0.033 ms | 0.4 ms, 14.7x (41.1x opt) | 0.1 ms, 2.5x (2.5x opt) | 2.5x |
| Rotate 30 deg + scale 0.6 | 0.264 ms | 0.291 ms | 2.5 ms, 9.6x (9.8x opt) | 0.6 ms, 2.4x (2.4x opt) | 2.4x |
| SSIM (11x11 Gaussian) | 3.095 ms | 3.238 ms | 5.9 ms, 1.9x (1.9x opt) | 5.8 ms, 1.9x (1.8x opt) | 1.8x |
| Contrast + brightness (a=1.3, b=40) | 0.064 ms | 0.085 ms | 0.4 ms, 7.0x (5.3x opt) | 0.1 ms, 2.1x (1.8x opt) | 1.8x |
| addWeighted (0.5 / 0.5) | 0.038 ms | 0.048 ms | 0.2 ms, 6.5x (5.7x opt) | 0.1 ms, 1.7x (1.7x opt) | 1.7x |
| Perspective unwarp (4-point quad) | 0.587 ms | 0.614 ms | 3.8 ms, 6.5x (7.0x opt) | 0.9 ms, 1.5x (1.5x opt) | 1.5x |
| PSNR | 0.013 ms | 0.026 ms | 0.4 ms, 29.9x (30.5x opt) | 0.0 ms, 1.4x (12.2x opt) | 1.4x |
| Gaussian blur (sigma=1.1) | 0.198 ms | 0.209 ms | 1.7 ms, 8.8x (8.7x opt) | 0.3 ms, 1.4x (1.4x opt) | 1.4x |
| HSV red range mask | 0.125 ms | 0.130 ms | 0.2 ms, 1.6x (1.4x opt) | 0.3 ms, 2.1x (1.2x opt) | 1.2x |
| Otsu binary threshold | 0.030 ms | 0.035 ms | 0.0 ms, 1.5x (1.5x opt) | 0.0 ms, 1.2x (1.2x opt) | 1.2x |
| 2D convolution (5x5 box kernel) | 0.664 ms | 0.693 ms | 3.2 ms, 4.9x (4.0x opt) | 0.8 ms, 1.2x (1.2x opt) | 1.2x |
| Find contours + approxPolyDP | 0.159 ms | 0.180 ms | 0.5 ms, 3.2x (3.0x opt) | 0.2 ms, 1.1x (1.1x opt) | 1.1x |
| FAST-9 corners (t=30, 3x3 non-max suppression, uncapped) | 0.568 ms | 0.628 ms | 3.2 ms, 5.7x (5.7x opt) | 0.2 ms, 0.3x (0.3x opt) | 0.3x |
| ORB detect, no descriptors (250 features, 8 levels, scale 1.2, FAST t=20, 31x31 patch) | 4.747 ms | 5.244 ms | 2.2 ms, 0.5x (0.5x opt) | — | 0.5x |
| FAST + BRIEF matching (t=20, 250 kp, up to 32 bits) | 2.396 ms | 2.419 ms | 12.2 ms, 5.1x (4.8x opt) | 1.4 ms, 0.6x (0.6x opt) | 0.6x |
| Histogram equalisation | 0.254 ms | 0.268 ms | 0.4 ms, 1.4x (1.4x opt) | 0.3 ms, 1.3x (1.0x opt) | 1.0x |
| Box blur (5x5, r=2) | 0.240 ms | 0.251 ms | 1.3 ms, 5.6x (5.6x opt) | 0.2 ms, 1.0x (1.0x opt) | 1.0x |
| Gaussian blur + Laplacian edge | 0.737 ms | 0.763 ms | 3.5 ms, 4.7x (2.6x opt) | 0.7 ms, 1.0x (1.0x opt) | 1.0x |
| Sobel X derivative | 0.143 ms | 0.156 ms | 3.9 ms, 27.4x (26.7x opt) | 0.1 ms, 0.7x (0.7x opt) | 0.7x |
| Gaussian blur + Canny (50/150) | 2.269 ms | 2.252 ms | 17.7 ms, 7.8x (7.0x opt) | 1.8 ms, 0.8x (0.8x opt) | 0.8x |
| Canny + standard Hough lines | 6.593 ms | 6.655 ms | 23.3 ms, 3.5x (3.2x opt) | 6.0 ms, 0.9x (0.9x opt) | 0.9x |
| Canny + circle Hough (r=15..40) | 4.784 ms | 3.983 ms | — | 0.9 ms, 0.2x (0.2x opt) | 0.2x |
| 3-level pyrDown | 0.045 ms | 0.051 ms | 1.8 ms, 40.6x (40.2x opt) | 0.0 ms, 0.9x (0.8x opt) | 0.8x |
| Template match (TM_SQDIFF) | 1.639 ms | 1.649 ms | 121.2 ms, 74.0x (73.6x opt) | 1.1 ms, 0.7x (0.7x opt) | 0.7x |
