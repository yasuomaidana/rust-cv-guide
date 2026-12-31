---
title: Performance benchmarks
---

Every implemented tutorial measured with native **OpenCV** (C++), the Rust **`opencv`** crate, **`oxipix`** and the pure-Rust snippet (`image` + `imageproc`).

OpenCV is the reference. The ratio is green when `oxipix` is at least 5% faster than OpenCV, amber when it is more than 5% slower and red from 3x. The `opencv` crate column calls the same OpenCV from Rust, including the copies between `image` buffers and `Mat`s.

- **Host / profile:** macos aarch64 (`cargo run --release`)
- **OpenCV:** 5.1.0
- **Crates:** `imageproc` 0.27.0
- **oxipix source:** 0.2.1 (git+https://github.com/yasuomaidana/oxipix?rev=af9ca68f203fda48ea94b9b2607c8fecb9cc5920#af9ca68f203fda48ea94b9b2607c8fecb9cc5920) (imgproc + parallel)
- **Machine load:** highest load average 267 during the run. A load of 10 or more makes these numbers indicative only: confirm a gap or a fix on an idle machine before acting on it.

| Tutorial | Operation | Input | OpenCV (C++) | `opencv` crate | oxipix | oxipix / OpenCV | Pure Rust | Notes |
|---|---|---|---|---|---|---|---|---|
| [Adding (blending) two images using OpenCV](opencv/core/tutorial_adding_images.mdx) | addWeighted (0.5 / 0.5) | 320x240 RGB | 0.106 ms | 0.134 ms | 0.039 ms | <span class="perf-faster">0.37x</span> | 0.817 ms | `oxipix` computes each value in `f32`, then clamps and rounds it, in a loop left to the auto-vectoriser; OpenCV uses a hand-written SIMD saturating loop. |
| [Changing the contrast and brightness of an image!](opencv/core/tutorial_basic_linear_transform.mdx) | Contrast + brightness (a=1.3, b=40) | 600x400 RGB | 0.179 ms | 0.243 ms | 0.102 ms | <span class="perf-faster">0.57x</span> | 2.127 ms | `oxipix` computes each value in `f32`, then clamps and rounds it, in a loop left to the auto-vectoriser; OpenCV uses a hand-written SIMD saturating loop. |
| [Video Input with OpenCV and similarity measurement](opencv/app/tutorial_video_input_psnr_ssim.mdx) | PSNR | 640x480 grey | 0.031 ms | 0.073 ms | 0.044 ms | <span class="perf-slower">1.42x</span> | 1.173 ms | `oxipix` sums the squared differences in a plain block loop left to the auto-vectoriser; `cv::PSNR` is hand-written SIMD. Both calls take under 0.02 ms here. |
| [Video Input with OpenCV and similarity measurement](opencv/app/tutorial_video_input_psnr_ssim.mdx) | SSIM (11x11 Gaussian) | 640x480 grey | 51.816 ms | 106.839 ms | 63.103 ms | <span class="perf-slower">1.22x</span> | 163.792 ms | `oxipix` blurs five `f32` planes tap by tap and then computes the map one window at a time in `f64`; OpenCV's blurs and element-wise operations are vectorised in `f32`. |
| [Feature Detection](opencv/features/tutorial_feature_detection.mdx) | FAST-9 corners (t=30, 3x3 non-max suppression, uncapped) | 868x600 grey | 1.835 ms | 2.549 ms | 0.993 ms | <span class="perf-faster">0.54x</span> | 114.633 ms | — |
| [Feature Detection](opencv/features/tutorial_feature_detection.mdx) | ORB detect, no descriptors (250 features, 8 levels, scale 1.2, FAST t=20, 31x31 patch) | 868x600 grey | 80.632 ms | 65.975 ms | 33.957 ms | <span class="perf-faster">0.42x</span> | 74.595 ms | Different work on the pure-Rust side: `imageproc` has no ORB, so the image + imageproc column times `imageproc::corners::oriented_fast` (one level, FAST threshold 30, at most 250 keypoints, no pyramid, no Harris ranking). OpenCV (`cv::ORB::create(250)->detect`) and `oxipix::imgproc::orb::orb_detect` both run ORB detection without descriptors (8-level pyramid, FAST threshold 20, Harris ranking, intensity-centroid angle), and `comparisons/opencv/src/parity.rs` checks that oxipix returns OpenCV's keypoints (and, with `detectAndCompute`, its descriptor bytes). Compare oxipix with OpenCV; the imageproc time is not the same work and is not a speed-up over either. |
| [Feature Description](opencv/features/tutorial_feature_description.mdx) | FAST + BRIEF matching (t=20, 250 kp, up to 32 bits) | 868x600 vs 856x593 grey | 25.249 ms | 17.687 ms | 9.232 ms | <span class="perf-faster">0.37x</span> | 187.597 ms | — |
| [Basic concepts of the homography explained with code](opencv/features/tutorial_homography.mdx) | Perspective unwarp (4-point quad) | 640x480 RGB | 1.739 ms | 1.845 ms | 1.874 ms | <span class="perf-slower">1.08x</span> | 105.094 ms | `oxipix` locates each source position in `f32` and gathers the four neighbours with scalar loads before blending on vectors; OpenCV's remap is hand-vectorised. |
| [Basic Thresholding Operations](opencv/imgproc/tutorial_threshold.mdx) | Otsu binary threshold | 384x303 grey | 0.086 ms | 0.097 ms | 0.077 ms | <span class="perf-faster">0.90x</span> | 0.128 ms | `oxipix` and OpenCV both build a histogram first; OpenCV then applies a SIMD compare (`thresh.cpp`). The gap is a few microseconds and has not been profiled. |
| [Thresholding Operations using inRange](opencv/imgproc/tutorial_threshold_inRange.mdx) | HSV red range mask | 320x240 RGB | 0.347 ms | 0.430 ms | 0.275 ms | <span class="perf-faster">0.79x</span> | 0.748 ms | `oxipix` converts and tests one pixel at a time; OpenCV runs `cvtColor` and `inRange` as SIMD passes. |
| [Histogram Equalization](opencv/imgproc/tutorial_histogram_equalization.mdx) | Histogram equalisation | 640x480 grey | 0.740 ms | 0.800 ms | 0.484 ms | <span class="perf-faster">0.65x</span> | 1.054 ms | `oxipix` builds the histogram and applies the lookup table in scalar loops. The gap to `equalizeHist` has not been profiled. |
| [Eroding and Dilating](opencv/imgproc/tutorial_erosion_dilatation.mdx) | Erode (5x5 square, r=2) | 384x303 grey | 0.031 ms | 0.039 ms | 0.022 ms | <span class="perf-faster">0.71x</span> | 0.781 ms | `oxipix` builds each window minimum or maximum from a doubling table of whole-row passes left to the auto-vectoriser, with its own work buffers; OpenCV uses hand-written SIMD running minima and maxima (`MorphRowVec` / `MorphColumnVec`). |
| [More Morphology Transformations](opencv/imgproc/tutorial_opening_closing_hats.mdx) | Top-hat morphology (7x7, r=3) | 384x303 grey | 0.079 ms | 0.098 ms | 0.068 ms | <span class="perf-faster">0.86x</span> | 1.292 ms | `oxipix` builds each window minimum or maximum from a doubling table of whole-row passes left to the auto-vectoriser, with its own work buffers; OpenCV uses hand-written SIMD running minima and maxima (`MorphRowVec` / `MorphColumnVec`). |
| [Image Segmentation with Distance Transform and Watershed Algorithm](opencv/imgproc/tutorial_distance_transform.mdx) | Distance transform (L2) | 384x303 mask | 0.726 ms | 0.714 ms | 1.196 ms | <span class="perf-slower">1.65x</span> | 3.042 ms | The two calls do different work: OpenCV `DIST_L2` with a 3x3 mask is a two-pass chamfer approximation, while `oxipix` computes the exact Euclidean transform (Felzenszwalb and Huttenlocher) in `f32`. |
| [Finding contours in your image](opencv/imgproc/tutorial_find_contours.mdx) | Find contours + approxPolyDP | 560x420 mask | 0.391 ms | 0.509 ms | 0.311 ms | <span class="perf-faster">0.80x</span> | 1.482 ms | `oxipix` follows borders with bounds-checked indexing and builds one vector per contour. |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Box blur (5x5, r=2) | 451x300 RGB | 0.670 ms | 0.765 ms | 0.229 ms | <span class="perf-faster">0.34x</span> | 7.550 ms | — |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Gaussian blur (sigma=1.1) | 451x300 RGB | 0.661 ms | 0.770 ms | 0.287 ms | <span class="perf-faster">0.43x</span> | 6.153 ms | `oxipix` sums weighted rows into `u16` accumulators, left to the auto-vectoriser; OpenCV's 8-bit 5x5 Gaussian is a hand-written fixed-point SIMD kernel. |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Median filter (5x5, r=2) | 451x300 RGB | 1.228 ms | 1.587 ms | 0.501 ms | <span class="perf-faster">0.41x</span> | 77.454 ms | Both use a sorting-network median, but `oxipix` runs bubble passes (234 compare-exchanges for a 5x5 window on 16 lanes) where OpenCV uses a much shorter network (`median_blur.simd.hpp`). |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Bilateral filter (d=5, r=2, sc=30) | 451x300 RGB | 3.134 ms | 3.529 ms | 2.704 ms | <span class="perf-faster">0.86x</span> | 50.538 ms | `oxipix` uses OpenCV's lookup tables but evaluates the taps one pixel at a time in a scalar `f32` loop, while OpenCV vectorises it. |
| [Making your own linear filters!](opencv/imgproc/tutorial_filter_2d.mdx) | 2D convolution (5x5 box kernel) | 451x300 RGB | 1.854 ms | 1.924 ms | 0.391 ms | <span class="perf-faster">0.21x</span> | 14.337 ms | `oxipix` accumulates `f32` taps in a loop left to the auto-vectoriser; `cv::filter2D` is a hand-written SIMD correlation. |
| [Laplace Operator](opencv/imgproc/tutorial_laplace_operator.mdx) | Gaussian blur + Laplacian edge | 640x480 grey | 5.646 ms | 3.143 ms | 0.666 ms | <span class="perf-faster">0.12x</span> | 12.560 ms | — |
| [Sobel Derivatives](opencv/imgproc/tutorial_sobel_derivatives.mdx) | Sobel X derivative | 640x480 grey | 0.502 ms | 1.133 ms | 0.153 ms | <span class="perf-faster">0.30x</span> | 13.913 ms | — |
| [Canny Edge Detector](opencv/imgproc/tutorial_canny_detector.mdx) | Gaussian blur + Canny (50/150) | 640x480 grey | 45.265 ms | 8.620 ms | 2.639 ms | <span class="perf-faster">0.06x</span> | 58.756 ms | — |
| [Hough Line Transform](opencv/imgproc/tutorial_hough_lines.mdx) | Canny + standard Hough lines | 640x480 grey | 45.148 ms | 50.354 ms | 36.454 ms | <span class="perf-faster">0.81x</span> | 204.516 ms | — |
| [Hough Circle Transform](opencv/imgproc/tutorial_hough_circle.mdx) | Canny + circle Hough (r=15..40) | 384x303 grey | 349.873 ms | 20.205 ms | 2.075 ms | <span class="perf-faster">0.01x</span> | — | — |
| [Image Pyramids](opencv/imgproc/tutorial_pyramids.mdx) | 3-level pyrDown | 451x300 RGB | 0.157 ms | 0.161 ms | 0.094 ms | <span class="perf-faster">0.60x</span> | 14.763 ms | — |
| [Affine Transformations](opencv/imgproc/tutorial_warp_affine.mdx) | Rotate 30 deg + scale 0.6 | 512x512 RGB | 0.786 ms | 0.805 ms | 0.753 ms | 0.96x | 14.804 ms | `oxipix` locates each source position in `f32` and gathers the four neighbours with scalar loads before blending on vectors; OpenCV's remap is hand-vectorised. |
| [Template Matching](opencv/imgproc/tutorial_template_matching.mdx) | Template match (TM_SQDIFF) | 451x300 vs 40x40 grey | 6.614 ms | 7.096 ms | 2.723 ms | <span class="perf-faster">0.41x</span> | 369.066 ms | — |

## Summary by crate

Every operation with each crate's median time and gap to OpenCV (fresh output buffer). `opt` is the fat-LTO, native-CPU build. The ranked work list is the [performance queue](perf-queue.md).

| Operation | OpenCV (C++) | `opencv` crate | image/imageproc | oxipix | Best gap |
|---|---|---|---|---|---|
| Distance transform (L2) | 0.694 ms | 0.714 ms | 3.0 ms, 4.4x (4.1x opt) | 1.2 ms, 1.7x (1.8x opt) | 1.7x |
| PSNR | 0.032 ms | 0.073 ms | 1.2 ms, 36.7x (22.1x opt) | 0.0 ms, 1.4x (12.2x opt) | 1.4x |
| addWeighted (0.5 / 0.5) | 0.145 ms | 0.134 ms | 0.8 ms, 5.6x (5.1x opt) | 0.0 ms, 0.3x (0.3x opt) | 0.3x |
| Contrast + brightness (a=1.3, b=40) | 0.182 ms | 0.243 ms | 2.1 ms, 11.7x (10.7x opt) | 0.1 ms, 0.6x (0.6x opt) | 0.6x |
| SSIM (11x11 Gaussian) | 54.040 ms | 106.839 ms | 163.8 ms, 3.0x (0.4x opt) | 63.1 ms, 1.2x (0.2x opt) | 0.2x |
| FAST-9 corners (t=30, 3x3 non-max suppression, uncapped) | 1.845 ms | 2.549 ms | 114.6 ms, 62.1x (5.0x opt) | 1.0 ms, 0.5x (0.4x opt) | 0.4x |
| ORB detect, no descriptors (250 features, 8 levels, scale 1.2, FAST t=20, 31x31 patch) | 56.086 ms | 65.975 ms | 74.6 ms, 1.3x (0.2x opt) | 34.0 ms, 0.6x (0.1x opt) | 0.1x |
| FAST + BRIEF matching (t=20, 250 kp, up to 32 bits) | 41.486 ms | 17.687 ms | 187.6 ms, 4.5x (0.9x opt) | 9.2 ms, 0.2x (0.1x opt) | 0.1x |
| Perspective unwarp (4-point quad) | 2.257 ms | 1.845 ms | 105.1 ms, 46.6x (6.8x opt) | 1.9 ms, 0.8x (0.9x opt) | 0.8x |
| Otsu binary threshold | 0.105 ms | 0.097 ms | 0.1 ms, 1.2x (1.2x opt) | 0.1 ms, 0.7x (0.8x opt) | 0.7x |
| HSV red range mask | 0.408 ms | 0.430 ms | 0.7 ms, 1.8x (1.9x opt) | 0.3 ms, 0.7x (0.7x opt) | 0.7x |
| Histogram equalisation | 0.728 ms | 0.800 ms | 1.1 ms, 1.4x (1.7x opt) | 0.5 ms, 0.7x (0.7x opt) | 0.7x |
| Erode (5x5 square, r=2) | 0.029 ms | 0.039 ms | 0.8 ms, 26.9x (24.9x opt) | 0.0 ms, 0.8x (0.8x opt) | 0.8x |
| Top-hat morphology (7x7, r=3) | 0.080 ms | 0.098 ms | 1.3 ms, 16.1x (38.4x opt) | 0.1 ms, 0.8x (0.8x opt) | 0.8x |
| Find contours + approxPolyDP | 0.533 ms | 0.509 ms | 1.5 ms, 2.8x (3.1x opt) | 0.3 ms, 0.6x (0.7x opt) | 0.6x |
| Box blur (5x5, r=2) | 0.755 ms | 0.765 ms | 7.5 ms, 10.0x (10.8x opt) | 0.2 ms, 0.3x (0.4x opt) | 0.3x |
| Gaussian blur (sigma=1.1) | 0.659 ms | 0.770 ms | 6.2 ms, 9.3x (11.0x opt) | 0.3 ms, 0.4x (0.7x opt) | 0.4x |
| Median filter (5x5, r=2) | 1.352 ms | 1.587 ms | 77.5 ms, 57.3x (51.2x opt) | 0.5 ms, 0.4x (0.4x opt) | 0.4x |
| Bilateral filter (d=5, r=2, sc=30) | 2.253 ms | 3.529 ms | 50.5 ms, 22.4x (13.1x opt) | 2.7 ms, 1.2x (1.4x opt) | 1.2x |
| 2D convolution (5x5 box kernel) | 1.849 ms | 1.924 ms | 14.3 ms, 7.8x (7.1x opt) | 0.4 ms, 0.2x (0.2x opt) | 0.2x |
| Gaussian blur + Laplacian edge | 4.078 ms | 3.143 ms | 12.6 ms, 3.1x (1.9x opt) | 0.7 ms, 0.2x (0.2x opt) | 0.2x |
| Sobel X derivative | 0.481 ms | 1.133 ms | 13.9 ms, 28.9x (24.3x opt) | 0.2 ms, 0.3x (0.3x opt) | 0.3x |
| Gaussian blur + Canny (50/150) | 16.668 ms | 8.620 ms | 58.8 ms, 3.5x (3.6x opt) | 2.6 ms, 0.2x (0.2x opt) | 0.2x |
| Canny + standard Hough lines | 81.177 ms | 50.354 ms | 204.5 ms, 2.5x (0.8x opt) | 36.5 ms, 0.5x (0.2x opt) | 0.2x |
| Canny + circle Hough (r=15..40) | 30.071 ms | 20.205 ms | — | 2.1 ms, 0.1x (0.1x opt) | 0.1x |
| 3-level pyrDown | 0.150 ms | 0.161 ms | 14.8 ms, 98.4x (71.8x opt) | 0.1 ms, 0.6x (0.8x opt) | 0.6x |
| Rotate 30 deg + scale 0.6 | 1.470 ms | 0.805 ms | 14.8 ms, 10.1x (10.8x opt) | 0.8 ms, 0.5x (0.6x opt) | 0.5x |
| Template match (TM_SQDIFF) | 26.473 ms | 7.096 ms | 369.1 ms, 13.9x (104.2x opt) | 2.7 ms, 0.1x (0.1x opt) | 0.1x |
