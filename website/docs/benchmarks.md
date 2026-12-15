---
title: Performance benchmarks
---

Incremental performance reference comparing native **OpenCV**, pure Rust (`image` + `imageproc`), and **`oxipix`** across every implemented tutorial.

- **Host / profile:** macos aarch64 (`cargo run --release`)
- **OpenCV:** 5.1.0
- **Crates:** `imageproc` 0.27.0
- **oxipix source:** 0.2.0 (crates.io) (imgproc + parallel)
- **Machine load:** highest load average 36 during the run. A load of 10 or more makes these numbers indicative only: confirm a gap or a fix on an idle machine before acting on it.
- **Divergence thresholds:** >= 3.0x (`oxipix` vs pure Rust) or >= 20.0x vs OpenCV triggers an automated warning callout.

| Tutorial | Operation | Input | OpenCV | Pure Rust | oxipix | oxipix / Rust | Notes |
|---|---|---|---|---|---|---|---|
| [Adding (blending) two images using OpenCV](opencv/core/tutorial_adding_images.mdx) | addWeighted (0.5 / 0.5) | 320x240 RGB | 0.038 ms | 0.263 ms | 0.064 ms | 0.24x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it loops over the raw buffers, while the snippet walks `Pixel` iterators with bounds checks and per-channel f32 arithmetic. |
| [Changing the contrast and brightness of an image!](opencv/core/tutorial_basic_linear_transform.mdx) | Contrast + brightness (a=1.3, b=40) | 600x400 RGB | 0.065 ms | 0.456 ms | 0.137 ms | 0.30x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it scales the raw buffer in one pass, while the snippet maps every `Pixel` with an f32 multiply, add and clamp. |
| [Video Input with OpenCV and similarity measurement](opencv/app/tutorial_video_input_psnr_ssim.mdx) | PSNR | 640x480 grey | 0.149 ms | 0.392 ms | 0.018 ms | 0.05x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it accumulates over two slices, while the snippet converts through `Pixel` iterators and accumulates in f64 with bounds checks. |
| [Video Input with OpenCV and similarity measurement](opencv/app/tutorial_video_input_psnr_ssim.mdx) | SSIM (11x11 Gaussian) | 640x480 grey | 3.547 ms | 7.106 ms | 5.617 ms | 0.79x | — |
| [Feature Detection](opencv/features/tutorial_feature_detection.mdx) | FAST-9 corners (t=30, 3x3 non-max suppression, uncapped) | 868x600 grey | 0.981 ms | 3.347 ms | 0.165 ms | 0.05x | `oxipix::imgproc::features::fast` is faster than the pure-Rust snippet here: since 0.2.0 it is `cv::FAST` (`TYPE_9_16`) with the compass early-out on SIMD lanes, while `imageproc::corners::corners_fast9` evaluates the full ring and a score for every pixel before the non-max suppression. |
| [Feature Detection](opencv/features/tutorial_feature_detection.mdx) | Oriented keypoints (t=30, max=250) | 868x600 grey | 6.907 ms | 2.278 ms | — (OXI-143) | — | — |
| [Feature Description](opencv/features/tutorial_feature_description.mdx) | FAST + BRIEF matching (t=20, 250 kp, up to 32 bits) | 868x600 vs 856x593 grey | 2.465 ms | 24.795 ms | 3.195 ms | 0.13x | `oxipix::imgproc` is faster than the pure-Rust snippet here: its FAST detection is `cv::FAST` with the compass early-out (0.2.0) and its BRIEF and matcher work on packed words with `count_ones`, while the snippet runs `imageproc` FAST twice and matches through a scalar double loop. |
| [Basic concepts of the homography explained with code](opencv/features/tutorial_homography.mdx) | Perspective unwarp (4-point quad) | 640x480 RGB | 0.596 ms | 4.223 ms | 0.899 ms | 0.21x | `oxipix::imgproc` is faster than the pure-Rust snippet here: `warp_perspective` works on pixel slices, while `imageproc::warp_into` does a full projective division and an f32 bilinear sample per pixel through the `Pixel` API. |
| [Basic Thresholding Operations](opencv/imgproc/tutorial_threshold.mdx) | Otsu binary threshold | 384x303 grey | 0.033 ms | 0.048 ms | 0.036 ms | 0.75x | — |
| [Thresholding Operations using inRange](opencv/imgproc/tutorial_threshold_inRange.mdx) | HSV red range mask | 320x240 RGB | 0.134 ms | 0.197 ms | 0.262 ms | 1.33x | — |
| [Histogram Equalization](opencv/imgproc/tutorial_histogram_equalization.mdx) | Histogram equalisation | 640x480 grey | 0.266 ms | 0.359 ms | 0.327 ms | 0.91x | — |
| [Eroding and Dilating](opencv/imgproc/tutorial_erosion_dilatation.mdx) | Erode (5x5 square, r=2) | 384x303 grey | 0.011 ms | 0.282 ms | 0.038 ms | 0.13x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it uses separable row and column minima, while `imageproc::morphology::erode` computes a distance transform of the mask and thresholds it. |
| [More Morphology Transformations](opencv/imgproc/tutorial_opening_closing_hats.mdx) | Top-hat morphology (7x7, r=3) | 384x303 grey | 0.030 ms | 0.426 ms | 0.069 ms | 0.16x | `oxipix::imgproc` is faster than the pure-Rust snippet here: its grey morphology is separable, while the `imageproc` path visits every mask offset for every pixel and subtracts through a per-pixel closure. |
| [Image Segmentation with Distance Transform and Watershed Algorithm](opencv/imgproc/tutorial_distance_transform.mdx) | Distance transform (L2) | 384x303 mask | 0.258 ms | 0.864 ms | 1.004 ms | 1.16x | — |
| [Finding contours in your image](opencv/imgproc/tutorial_find_contours.mdx) | Find contours + approxPolyDP | 560x420 mask | 0.160 ms | 0.565 ms | 0.479 ms | 0.85x | — |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Box blur (5x5, r=2) | 451x300 RGB | 0.249 ms | 1.612 ms | 0.235 ms | 0.15x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it keeps running sums, while the snippet runs a box as f32 taps through `separable_filter_equal`, which costs O(window) per pixel. |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Gaussian blur (sigma=1.1) | 451x300 RGB | 0.204 ms | 1.872 ms | 0.277 ms | 0.15x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it runs a separable pass on u8 slices, while the snippet converts to f32 and runs two generic clamped passes. |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Median filter (5x5, r=2) | 451x300 RGB | 0.440 ms | 18.942 ms | 3.281 ms | 0.17x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it uses a selection network over lanes of pixels, while `imageproc::filter::median_filter` keeps a scalar histogram per channel (OXI-93). |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Bilateral filter (d=5, r=2, sc=30) | 451x300 RGB | 0.820 ms | 8.494 ms | 3.230 ms | 0.38x | — |
| [Making your own linear filters!](opencv/imgproc/tutorial_filter_2d.mdx) | 2D convolution (5x5 box kernel) | 451x300 RGB | 0.672 ms | 3.978 ms | 0.836 ms | 0.21x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it correlates padded rows, while the snippet clamps coordinates for every tap. |
| [Laplace Operator](opencv/imgproc/tutorial_laplace_operator.mdx) | Gaussian blur + Laplacian edge | 640x480 grey | 0.815 ms | 3.897 ms | 0.759 ms | 0.19x | `oxipix::imgproc` is faster than the pure-Rust snippet here: its Laplacian and normalisation work on slices, while the snippet uses the generic clamped 3x3 path and a per-pixel normalisation. |
| [Sobel Derivatives](opencv/imgproc/tutorial_sobel_derivatives.mdx) | Sobel X derivative | 640x480 grey | 0.163 ms | 5.901 ms | 0.120 ms | 0.02x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it filters slices directly, while `imageproc::gradients::horizontal_sobel` uses a generic clamped 3x3 filter and the snippet then normalises per pixel. |
| [Canny Edge Detector](opencv/imgproc/tutorial_canny_detector.mdx) | Gaussian blur + Canny (50/150) | 640x480 grey | 2.593 ms | 18.880 ms | 1.792 ms | 0.09x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it uses an integer Sobel and direction test, while `imageproc::edges::canny` computes `atan2` for every pixel on f32 images. |
| [Hough Line Transform](opencv/imgproc/tutorial_hough_lines.mdx) | Canny + standard Hough lines | 640x480 grey | 10.672 ms | 24.269 ms | 6.325 ms | 0.26x | `oxipix::imgproc` is faster than the pure-Rust snippet here: almost all of the snippet time is `imageproc` Canny (see the Canny row), not the transform. |
| [Hough Circle Transform](opencv/imgproc/tutorial_hough_circle.mdx) | Canny + circle Hough (r=15..40) | 384x303 grey | 4.034 ms | — | 0.943 ms | — | — |
| [Image Pyramids](opencv/imgproc/tutorial_pyramids.mdx) | 3-level pyrDown | 451x300 RGB | 0.053 ms | 1.916 ms | 0.039 ms | 0.02x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it only computes the kept rows and columns of a 5-tap blur, while the snippet blurs every pixel in f32 and discards three quarters. |
| [Affine Transformations](opencv/imgproc/tutorial_warp_affine.mdx) | Rotate 30 deg + scale 0.6 | 512x512 RGB | 0.308 ms | 2.611 ms | 0.637 ms | 0.24x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it warps pixel slices, while the snippet evaluates the transform and an f32 bilinear sample per pixel through generic accessors. |
| [Template Matching](opencv/imgproc/tutorial_template_matching.mdx) | Template match (TM_SQDIFF) | 451x300 vs 40x40 grey | 2.037 ms | 152.160 ms | 1.086 ms | 0.01x | imageproc template matching evaluates every window directly, O(W*H*w*h), while `oxipix::imgproc::template` and OpenCV correlate in the frequency domain (OXI-92). |

## Summary by crate

Every operation with each crate's median time and gap to OpenCV (fresh output buffer). `opt` is the fat-LTO, native-CPU build. The ranked work list is the [performance queue](perf-queue.md).

| Operation | OpenCV | image/imageproc | oxipix | Best gap |
|---|---|---|---|---|
| Median filter (5x5, r=2) | 0.442 ms | 18.9 ms, 42.9x (65.3x opt) | 3.3 ms, 7.4x (9.8x opt) | 7.4x |
| Bilateral filter (d=5, r=2, sc=30) | 0.830 ms | 8.5 ms, 10.2x (8.2x opt) | 3.2 ms, 3.9x (4.6x opt) | 3.9x |
| Erode (5x5 square, r=2) | 0.011 ms | 0.3 ms, 25.6x (26.2x opt) | 0.0 ms, 3.5x (3.4x opt) | 3.4x |
| Distance transform (L2) | 0.257 ms | 0.9 ms, 3.4x (3.3x opt) | 1.0 ms, 3.9x (4.1x opt) | 3.3x |
| Top-hat morphology (7x7, r=3) | 0.031 ms | 0.4 ms, 13.7x (37.5x opt) | 0.1 ms, 2.2x (2.3x opt) | 2.2x |
| Rotate 30 deg + scale 0.6 | 0.308 ms | 2.6 ms, 8.5x (10.6x opt) | 0.6 ms, 2.1x (2.1x opt) | 2.1x |
| Contrast + brightness (a=1.3, b=40) | 0.064 ms | 0.5 ms, 7.1x (5.8x opt) | 0.1 ms, 2.1x (1.8x opt) | 1.8x |
| addWeighted (0.5 / 0.5) | 0.038 ms | 0.3 ms, 6.9x (5.8x opt) | 0.1 ms, 1.7x (1.7x opt) | 1.7x |
| SSIM (11x11 Gaussian) | 3.613 ms | 7.1 ms, 2.0x (1.9x opt) | 5.6 ms, 1.6x (1.6x opt) | 1.6x |
| Perspective unwarp (4-point quad) | 0.600 ms | 4.2 ms, 7.0x (7.0x opt) | 0.9 ms, 1.5x (1.5x opt) | 1.5x |
| Gaussian blur (sigma=1.1) | 0.206 ms | 1.9 ms, 9.1x (13.6x opt) | 0.3 ms, 1.3x (1.8x opt) | 1.3x |
| HSV red range mask | 0.130 ms | 0.2 ms, 1.5x (1.4x opt) | 0.3 ms, 2.0x (1.3x opt) | 1.3x |
| 2D convolution (5x5 box kernel) | 0.680 ms | 4.0 ms, 5.8x (7.5x opt) | 0.8 ms, 1.2x (3.3x opt) | 1.2x |
| Histogram equalisation | 0.264 ms | 0.4 ms, 1.4x (1.5x opt) | 0.3 ms, 1.2x (1.2x opt) | 1.2x |
| Otsu binary threshold | 0.034 ms | 0.0 ms, 1.4x (1.3x opt) | 0.0 ms, 1.1x (1.1x opt) | 1.1x |
| PSNR | 0.147 ms | 0.4 ms, 2.7x (2.6x opt) | 0.0 ms, 0.1x (1.1x opt) | 0.1x |
| FAST-9 corners (t=30, 3x3 non-max suppression, uncapped) | 0.582 ms | 3.3 ms, 5.8x (5.9x opt) | 0.2 ms, 0.3x (0.3x opt) | 0.3x |
| Oriented keypoints (t=30, max=250) | 6.725 ms | 2.3 ms, 0.3x (0.3x opt) | — | 0.3x |
| FAST + BRIEF matching (t=20, 250 kp, up to 32 bits) | 2.433 ms | 24.8 ms, 10.2x (5.0x opt) | 3.2 ms, 1.3x (0.6x opt) | 0.6x |
| Find contours + approxPolyDP | 0.161 ms | 0.6 ms, 3.5x (3.0x opt) | 0.5 ms, 3.0x (1.1x opt) | 1.1x |
| Box blur (5x5, r=2) | 0.248 ms | 1.6 ms, 6.5x (5.5x opt) | 0.2 ms, 0.9x (0.9x opt) | 0.9x |
| Gaussian blur + Laplacian edge | 0.776 ms | 3.9 ms, 5.0x (4.7x opt) | 0.8 ms, 1.0x (1.4x opt) | 1.0x |
| Sobel X derivative | 0.163 ms | 5.9 ms, 36.2x (30.6x opt) | 0.1 ms, 0.7x (0.6x opt) | 0.6x |
| Gaussian blur + Canny (50/150) | 2.494 ms | 18.9 ms, 7.6x (6.8x opt) | 1.8 ms, 0.7x (0.7x opt) | 0.7x |
| Canny + standard Hough lines | 10.772 ms | 24.3 ms, 2.2x (2.1x opt) | 6.3 ms, 0.6x (0.6x opt) | 0.6x |
| Canny + circle Hough (r=15..40) | 4.282 ms | — | 0.9 ms, 0.2x (0.2x opt) | 0.2x |
| 3-level pyrDown | 0.052 ms | 1.9 ms, 36.9x (40.8x opt) | 0.0 ms, 0.8x (0.7x opt) | 0.7x |
| Template match (TM_SQDIFF) | 1.845 ms | 152.2 ms, 82.5x (66.5x opt) | 1.1 ms, 0.6x (0.6x opt) | 0.6x |
