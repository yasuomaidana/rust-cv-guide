---
title: Performance benchmarks
---

Incremental performance reference comparing native **OpenCV**, pure Rust (`image` + `imageproc`), and **`oxipix`** across every implemented tutorial.

- **Host / profile:** macos aarch64 (`cargo run --release`)
- **OpenCV:** 5.1.0
- **Crates:** `imageproc` 0.27.0
- **oxipix source:** 0.2.1 (crates.io) (imgproc + parallel)
- **Machine load:** highest load average 37 during the run. A load of 10 or more makes these numbers indicative only: confirm a gap or a fix on an idle machine before acting on it.
- **Divergence thresholds:** >= 3.0x (`oxipix` vs pure Rust) or >= 20.0x vs OpenCV triggers an automated warning callout.

| Tutorial | Operation | Input | OpenCV | Pure Rust | oxipix | oxipix / Rust | Notes |
|---|---|---|---|---|---|---|---|
| [Adding (blending) two images using OpenCV](opencv/core/tutorial_adding_images.mdx) | addWeighted (0.5 / 0.5) | 320x240 RGB | 0.044 ms | 0.288 ms | 0.068 ms | 0.24x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it loops over the raw buffers, while the snippet walks `Pixel` iterators with bounds checks and per-channel f32 arithmetic. |
| [Changing the contrast and brightness of an image!](opencv/core/tutorial_basic_linear_transform.mdx) | Contrast + brightness (a=1.3, b=40) | 600x400 RGB | 0.073 ms | 0.518 ms | 0.139 ms | 0.27x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it scales the raw buffer in one pass, while the snippet maps every `Pixel` with an f32 multiply, add and clamp. |
| [Video Input with OpenCV and similarity measurement](opencv/app/tutorial_video_input_psnr_ssim.mdx) | PSNR | 640x480 grey | 0.170 ms | 0.396 ms | 0.019 ms | 0.05x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it accumulates over two slices, while the snippet converts through `Pixel` iterators and accumulates in f64 with bounds checks. |
| [Video Input with OpenCV and similarity measurement](opencv/app/tutorial_video_input_psnr_ssim.mdx) | SSIM (11x11 Gaussian) | 640x480 grey | 3.602 ms | 6.721 ms | 6.016 ms | 0.90x | — |
| [Feature Detection](opencv/features/tutorial_feature_detection.mdx) | FAST-9 corners (t=30, 3x3 non-max suppression, uncapped) | 868x600 grey | 1.238 ms | 3.503 ms | 0.176 ms | 0.05x | `oxipix::imgproc::features::fast` is faster than the pure-Rust snippet here: since 0.2.0 it is `cv::FAST` (`TYPE_9_16`) with the compass early-out on SIMD lanes, while `imageproc::corners::corners_fast9` evaluates the full ring and a score for every pixel before the non-max suppression. |
| [Feature Detection](opencv/features/tutorial_feature_detection.mdx) | ORB detectAndCompute (250 features, 8 levels, scale 1.2, FAST t=20, 31x31 patch) | 868x600 grey | 9.055 ms | 2.522 ms | 3.514 ms | 1.39x | Different work on the pure-Rust side: `imageproc` has no ORB, so the image + imageproc column times `imageproc::corners::oriented_fast` (one level, FAST threshold 30, at most 250 keypoints, no pyramid, no Harris ranking, no descriptors). OpenCV and `oxipix::imgproc::orb::orb_detect_and_compute` both run full ORB (8-level pyramid, FAST threshold 20, Harris ranking, intensity-centroid angle, 256-bit rBRIEF descriptors), and `comparisons/opencv/src/parity.rs` checks that oxipix returns OpenCV's keypoints and descriptor bytes. Compare oxipix with OpenCV; the imageproc time is not the same work and is not a speed-up over either. |
| [Feature Description](opencv/features/tutorial_feature_description.mdx) | FAST + BRIEF matching (t=20, 250 kp, up to 32 bits) | 868x600 vs 856x593 grey | 2.538 ms | 12.815 ms | 1.545 ms | 0.12x | `oxipix::imgproc` is faster than the pure-Rust snippet here: its FAST detection is `cv::FAST` with the compass early-out (0.2.0) and its BRIEF and matcher work on packed words with `count_ones`, while the snippet runs `imageproc` FAST twice and matches through a scalar double loop. |
| [Basic concepts of the homography explained with code](opencv/features/tutorial_homography.mdx) | Perspective unwarp (4-point quad) | 640x480 RGB | 0.674 ms | 4.149 ms | 0.895 ms | 0.22x | `oxipix::imgproc` is faster than the pure-Rust snippet here: `warp_perspective` works on pixel slices, while `imageproc::warp_into` does a full projective division and an f32 bilinear sample per pixel through the `Pixel` API. |
| [Basic Thresholding Operations](opencv/imgproc/tutorial_threshold.mdx) | Otsu binary threshold | 384x303 grey | 0.035 ms | 0.049 ms | 0.037 ms | 0.76x | — |
| [Thresholding Operations using inRange](opencv/imgproc/tutorial_threshold_inRange.mdx) | HSV red range mask | 320x240 RGB | 0.145 ms | 0.243 ms | 0.350 ms | 1.44x | — |
| [Histogram Equalization](opencv/imgproc/tutorial_histogram_equalization.mdx) | Histogram equalisation | 640x480 grey | 0.305 ms | 0.404 ms | 1.142 ms | 2.83x | — |
| [Eroding and Dilating](opencv/imgproc/tutorial_erosion_dilatation.mdx) | Erode (5x5 square, r=2) | 384x303 grey | 0.014 ms | 0.318 ms | 0.075 ms | 0.24x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it uses separable row and column minima, while `imageproc::morphology::erode` computes a distance transform of the mask and thresholds it. |
| [More Morphology Transformations](opencv/imgproc/tutorial_opening_closing_hats.mdx) | Top-hat morphology (7x7, r=3) | 384x303 grey | 0.036 ms | 0.555 ms | 0.078 ms | 0.14x | `oxipix::imgproc` is faster than the pure-Rust snippet here: its grey morphology is separable, while the `imageproc` path visits every mask offset for every pixel and subtracts through a per-pixel closure. |
| [Image Segmentation with Distance Transform and Watershed Algorithm](opencv/imgproc/tutorial_distance_transform.mdx) | Distance transform (L2) | 384x303 mask | 0.291 ms | 0.991 ms | 1.154 ms | 1.16x | — |
| [Finding contours in your image](opencv/imgproc/tutorial_find_contours.mdx) | Find contours + approxPolyDP | 560x420 mask | 0.165 ms | 0.559 ms | 0.194 ms | 0.35x | — |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Box blur (5x5, r=2) | 451x300 RGB | 0.639 ms | 1.578 ms | 0.244 ms | 0.15x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it keeps running sums, while the snippet runs a box as f32 taps through `separable_filter_equal`, which costs O(window) per pixel. |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Gaussian blur (sigma=1.1) | 451x300 RGB | 0.238 ms | 2.016 ms | 0.285 ms | 0.14x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it runs a separable pass on u8 slices, while the snippet converts to f32 and runs two generic clamped passes. |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Median filter (5x5, r=2) | 451x300 RGB | 1.280 ms | 19.508 ms | 4.001 ms | 0.21x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it uses a selection network over lanes of pixels, while `imageproc::filter::median_filter` keeps a scalar histogram per channel (OXI-93). |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Bilateral filter (d=5, r=2, sc=30) | 451x300 RGB | 0.972 ms | 8.751 ms | 3.428 ms | 0.39x | — |
| [Making your own linear filters!](opencv/imgproc/tutorial_filter_2d.mdx) | 2D convolution (5x5 box kernel) | 451x300 RGB | 0.799 ms | 3.909 ms | 0.863 ms | 0.22x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it correlates padded rows, while the snippet clamps coordinates for every tap. |
| [Laplace Operator](opencv/imgproc/tutorial_laplace_operator.mdx) | Gaussian blur + Laplacian edge | 640x480 grey | 1.030 ms | 3.855 ms | 0.798 ms | 0.21x | `oxipix::imgproc` is faster than the pure-Rust snippet here: its Laplacian and normalisation work on slices, while the snippet uses the generic clamped 3x3 path and a per-pixel normalisation. |
| [Sobel Derivatives](opencv/imgproc/tutorial_sobel_derivatives.mdx) | Sobel X derivative | 640x480 grey | 0.171 ms | 4.530 ms | 0.103 ms | 0.02x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it filters slices directly, while `imageproc::gradients::horizontal_sobel` uses a generic clamped 3x3 filter and the snippet then normalises per pixel. |
| [Canny Edge Detector](opencv/imgproc/tutorial_canny_detector.mdx) | Gaussian blur + Canny (50/150) | 640x480 grey | 3.747 ms | 20.178 ms | 1.990 ms | 0.10x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it uses an integer Sobel and direction test, while `imageproc::edges::canny` computes `atan2` for every pixel on f32 images. |
| [Hough Line Transform](opencv/imgproc/tutorial_hough_lines.mdx) | Canny + standard Hough lines | 640x480 grey | 7.695 ms | 25.768 ms | 6.616 ms | 0.26x | `oxipix::imgproc` is faster than the pure-Rust snippet here: almost all of the snippet time is `imageproc` Canny (see the Canny row), not the transform. |
| [Hough Circle Transform](opencv/imgproc/tutorial_hough_circle.mdx) | Canny + circle Hough (r=15..40) | 384x303 grey | 4.472 ms | — | 0.929 ms | — | — |
| [Image Pyramids](opencv/imgproc/tutorial_pyramids.mdx) | 3-level pyrDown | 451x300 RGB | 0.048 ms | 2.233 ms | 0.040 ms | 0.02x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it only computes the kept rows and columns of a 5-tap blur, while the snippet blurs every pixel in f32 and discards three quarters. |
| [Affine Transformations](opencv/imgproc/tutorial_warp_affine.mdx) | Rotate 30 deg + scale 0.6 | 512x512 RGB | 0.295 ms | 2.817 ms | 0.643 ms | 0.23x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it warps pixel slices, while the snippet evaluates the transform and an f32 bilinear sample per pixel through generic accessors. |
| [Template Matching](opencv/imgproc/tutorial_template_matching.mdx) | Template match (TM_SQDIFF) | 451x300 vs 40x40 grey | 1.926 ms | 123.779 ms | 1.134 ms | 0.01x | imageproc template matching evaluates every window directly, O(W*H*w*h), while `oxipix::imgproc::template` and OpenCV correlate in the frequency domain (OXI-92). |

## Summary by crate

Every operation with each crate's median time and gap to OpenCV (fresh output buffer). `opt` is the fat-LTO, native-CPU build. The ranked work list is the [performance queue](perf-queue.md).

| Operation | OpenCV | image/imageproc | oxipix | Best gap |
|---|---|---|---|---|
| Distance transform (L2) | 0.285 ms | 1.0 ms, 3.5x (4.0x opt) | 1.2 ms, 4.0x (5.5x opt) | 3.5x |
| Bilateral filter (d=5, r=2, sc=30) | 0.972 ms | 8.8 ms, 9.0x (6.2x opt) | 3.4 ms, 3.5x (3.2x opt) | 3.2x |
| Erode (5x5 square, r=2) | 0.014 ms | 0.3 ms, 22.7x (24.7x opt) | 0.1 ms, 5.4x (2.9x opt) | 2.9x |
| Median filter (5x5, r=2) | 1.171 ms | 19.5 ms, 16.7x (16.5x opt) | 4.0 ms, 3.4x (2.8x opt) | 2.8x |
| Top-hat morphology (7x7, r=3) | 0.035 ms | 0.6 ms, 15.9x (39.1x opt) | 0.1 ms, 2.2x (2.3x opt) | 2.2x |
| Rotate 30 deg + scale 0.6 | 0.293 ms | 2.8 ms, 9.6x (29.5x opt) | 0.6 ms, 2.2x (4.5x opt) | 2.2x |
| Contrast + brightness (a=1.3, b=40) | 0.073 ms | 0.5 ms, 7.1x (5.6x opt) | 0.1 ms, 1.9x (1.6x opt) | 1.6x |
| SSIM (11x11 Gaussian) | 3.981 ms | 6.7 ms, 1.7x (1.9x opt) | 6.0 ms, 1.5x (1.7x opt) | 1.5x |
| Perspective unwarp (4-point quad) | 0.650 ms | 4.1 ms, 6.4x (7.7x opt) | 0.9 ms, 1.4x (1.5x opt) | 1.4x |
| addWeighted (0.5 / 0.5) | 0.045 ms | 0.3 ms, 6.4x (5.5x opt) | 0.1 ms, 1.5x (1.4x opt) | 1.4x |
| Gaussian blur (sigma=1.1) | 0.239 ms | 2.0 ms, 8.4x (15.7x opt) | 0.3 ms, 1.2x (1.4x opt) | 1.2x |
| Find contours + approxPolyDP | 0.169 ms | 0.6 ms, 3.3x (3.2x opt) | 0.2 ms, 1.1x (1.4x opt) | 1.1x |
| PSNR | 0.157 ms | 0.4 ms, 2.5x (2.6x opt) | 0.0 ms, 0.1x (2.0x opt) | 0.1x |
| FAST-9 corners (t=30, 3x3 non-max suppression, uncapped) | 0.691 ms | 3.5 ms, 5.1x (5.8x opt) | 0.2 ms, 0.2x (0.2x opt) | 0.2x |
| ORB detectAndCompute (250 features, 8 levels, scale 1.2, FAST t=20, 31x31 patch) | 7.673 ms | 2.5 ms, 0.3x (0.3x opt) | 3.5 ms, 0.5x (0.5x opt) | 0.3x |
| FAST + BRIEF matching (t=20, 250 kp, up to 32 bits) | 2.586 ms | 12.8 ms, 5.0x (5.4x opt) | 1.5 ms, 0.6x (0.7x opt) | 0.6x |
| Otsu binary threshold | 0.036 ms | 0.0 ms, 1.4x (1.4x opt) | 0.0 ms, 1.0x (1.0x opt) | 1.0x |
| HSV red range mask | 0.145 ms | 0.2 ms, 1.7x (1.4x opt) | 0.3 ms, 2.4x (1.2x opt) | 1.2x |
| Histogram equalisation | 0.300 ms | 0.4 ms, 1.4x (1.4x opt) | 1.1 ms, 3.8x (0.9x opt) | 0.9x |
| Box blur (5x5, r=2) | 0.345 ms | 1.6 ms, 4.6x (4.5x opt) | 0.2 ms, 0.7x (0.8x opt) | 0.7x |
| 2D convolution (5x5 box kernel) | 0.797 ms | 3.9 ms, 4.9x (4.0x opt) | 0.9 ms, 1.1x (1.1x opt) | 1.1x |
| Gaussian blur + Laplacian edge | 0.910 ms | 3.9 ms, 4.2x (2.3x opt) | 0.8 ms, 0.9x (0.8x opt) | 0.8x |
| Sobel X derivative | 0.164 ms | 4.5 ms, 27.6x (26.3x opt) | 0.1 ms, 0.6x (0.7x opt) | 0.6x |
| Gaussian blur + Canny (50/150) | 3.576 ms | 20.2 ms, 5.6x (5.1x opt) | 2.0 ms, 0.6x (0.5x opt) | 0.5x |
| Canny + standard Hough lines | 7.393 ms | 25.8 ms, 3.5x (3.2x opt) | 6.6 ms, 0.9x (0.9x opt) | 0.9x |
| Canny + circle Hough (r=15..40) | 4.778 ms | — | 0.9 ms, 0.2x (0.2x opt) | 0.2x |
| 3-level pyrDown | 0.054 ms | 2.2 ms, 41.4x (42.6x opt) | 0.0 ms, 0.7x (0.9x opt) | 0.7x |
| Template match (TM_SQDIFF) | 1.822 ms | 123.8 ms, 67.9x (69.0x opt) | 1.1 ms, 0.6x (0.6x opt) | 0.6x |
