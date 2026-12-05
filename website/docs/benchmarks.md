---
title: Performance benchmarks
---

Incremental performance reference comparing native **OpenCV**, pure Rust (`image` + `imageproc`), and **`oxipix`** across every implemented tutorial.

- **Host / profile:** macos aarch64 (`cargo run --release`)
- **OpenCV:** 5.1.0
- **Crates:** `imageproc` 0.27.0
- **oxipix source:** https://github.com/yasuomaidana/oxipix?rev=fdb620e85a8722e2b91d571ffeb3ec2348f3459f#fdb620e85a8722e2b91d571ffeb3ec2348f3459f (imgproc + parallel)
- **Divergence thresholds:** >= 3.0x (`oxipix` vs pure Rust) or >= 20.0x vs OpenCV triggers an automated warning callout.

| Tutorial | Operation | Input | OpenCV | Pure Rust | oxipix | oxipix / Rust | Notes |
|---|---|---|---|---|---|---|---|
| [Adding (blending) two images using OpenCV](opencv/core/tutorial_adding_images.mdx) | addWeighted (0.5 / 0.5) | 320x240 RGB | 0.038 ms | 0.274 ms | 0.064 ms | 0.23x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it loops over the raw buffers, while the snippet walks `Pixel` iterators with bounds checks and per-channel f32 arithmetic. |
| [Changing the contrast and brightness of an image!](opencv/core/tutorial_basic_linear_transform.mdx) | Contrast + brightness (a=1.3, b=40) | 600x400 RGB | 0.063 ms | 0.496 ms | 0.137 ms | 0.28x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it scales the raw buffer in one pass, while the snippet maps every `Pixel` with an f32 multiply, add and clamp. |
| [Video Input with OpenCV and similarity measurement](opencv/app/tutorial_video_input_psnr_ssim.mdx) | PSNR | 640x480 grey | 0.146 ms | 0.405 ms | 0.022 ms | 0.05x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it accumulates over two slices, while the snippet converts through `Pixel` iterators and accumulates in f64 with bounds checks. |
| [Video Input with OpenCV and similarity measurement](opencv/app/tutorial_video_input_psnr_ssim.mdx) | SSIM (11x11 Gaussian) | 640x480 grey | 3.121 ms | 8.806 ms | 5.763 ms | 0.65x | — |
| [Feature Detection](opencv/features/tutorial_feature_detection.mdx) | FAST-9 corners (t=30, 3x3 non-max suppression, uncapped) | 868x600 grey | 0.575 ms | 3.433 ms | 2.691 ms | 0.78x | — |
| [Feature Detection](opencv/features/tutorial_feature_detection.mdx) | Oriented keypoints (t=30, max=250) | 868x600 grey | 6.629 ms | 2.376 ms | — (OXI-143) | — | — |
| [Feature Description](opencv/features/tutorial_feature_description.mdx) | FAST + BRIEF matching (t=20, 250 kp, up to 32 bits) | 868x600 vs 856x593 grey | 2.363 ms | 12.390 ms | 7.433 ms | 0.60x | — |
| [Basic concepts of the homography explained with code](opencv/features/tutorial_homography.mdx) | Perspective unwarp (4-point quad) | 640x480 RGB | 0.586 ms | 4.135 ms | 0.884 ms | 0.21x | `oxipix::imgproc` is faster than the pure-Rust snippet here: `warp_perspective` works on pixel slices, while `imageproc::warp_into` does a full projective division and an f32 bilinear sample per pixel through the `Pixel` API. |
| [Basic Thresholding Operations](opencv/imgproc/tutorial_threshold.mdx) | Otsu binary threshold | 384x303 grey | 0.030 ms | 0.045 ms | 0.036 ms | 0.80x | — |
| [Thresholding Operations using inRange](opencv/imgproc/tutorial_threshold_inRange.mdx) | HSV red range mask | 320x240 RGB | 0.124 ms | 0.201 ms | 0.260 ms | 1.29x | — |
| [Histogram Equalization](opencv/imgproc/tutorial_histogram_equalization.mdx) | Histogram equalisation | 640x480 grey | 0.253 ms | 0.353 ms | 0.319 ms | 0.90x | — |
| [Eroding and Dilating](opencv/imgproc/tutorial_erosion_dilatation.mdx) | Erode (5x5 square, r=2) | 384x303 grey | 0.010 ms | 0.280 ms | 0.038 ms | 0.14x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it uses separable row and column minima, while `imageproc::morphology::erode` computes a distance transform of the mask and thresholds it. |
| [More Morphology Transformations](opencv/imgproc/tutorial_opening_closing_hats.mdx) | Top-hat morphology (7x7, r=3) | 384x303 grey | 0.029 ms | 0.447 ms | 0.070 ms | 0.16x | `oxipix::imgproc` is faster than the pure-Rust snippet here: its grey morphology is separable, while the `imageproc` path visits every mask offset for every pixel and subtracts through a per-pixel closure. |
| [Image Segmentation with Distance Transform and Watershed Algorithm](opencv/imgproc/tutorial_distance_transform.mdx) | Distance transform (L2) | 384x303 mask | 0.249 ms | 0.867 ms | 0.995 ms | 1.15x | — |
| [Finding contours in your image](opencv/imgproc/tutorial_find_contours.mdx) | Find contours + approxPolyDP | 560x420 mask | 0.158 ms | 0.510 ms | — | — | — |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Box blur (5x5, r=2) | 451x300 RGB | 0.239 ms | 1.487 ms | 0.229 ms | 0.15x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it keeps running sums, while the snippet runs a box as f32 taps through `separable_filter_equal`, which costs O(window) per pixel. |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Gaussian blur (sigma=1.1) | 451x300 RGB | 0.198 ms | 1.947 ms | 0.271 ms | 0.14x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it runs a separable pass on u8 slices, while the snippet converts to f32 and runs two generic clamped passes. |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Median filter (5x5, r=2) | 451x300 RGB | 0.435 ms | 18.186 ms | 3.221 ms | 0.18x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it uses a selection network over lanes of pixels, while `imageproc::filter::median_filter` keeps a scalar histogram per channel (OXI-93). |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Bilateral filter (d=5, r=2, sc=30) | 451x300 RGB | 0.808 ms | 9.165 ms | 3.416 ms | 0.37x | — |
| [Making your own linear filters!](opencv/imgproc/tutorial_filter_2d.mdx) | 2D convolution (5x5 box kernel) | 451x300 RGB | 0.662 ms | 3.963 ms | 0.862 ms | 0.22x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it correlates padded rows, while the snippet clamps coordinates for every tap. |
| [Laplace Operator](opencv/imgproc/tutorial_laplace_operator.mdx) | Gaussian blur + Laplacian edge | 640x480 grey | 0.733 ms | 3.961 ms | 0.896 ms | 0.23x | `oxipix::imgproc` is faster than the pure-Rust snippet here: its Laplacian and normalisation work on slices, while the snippet uses the generic clamped 3x3 path and a per-pixel normalisation. |
| [Sobel Derivatives](opencv/imgproc/tutorial_sobel_derivatives.mdx) | Sobel X derivative | 640x480 grey | 0.144 ms | 4.423 ms | 0.098 ms | 0.02x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it filters slices directly, while `imageproc::gradients::horizontal_sobel` uses a generic clamped 3x3 filter and the snippet then normalises per pixel. |
| [Canny Edge Detector](opencv/imgproc/tutorial_canny_detector.mdx) | Gaussian blur + Canny (50/150) | 640x480 grey | 2.237 ms | 18.343 ms | 1.752 ms | 0.10x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it uses an integer Sobel and direction test, while `imageproc::edges::canny` computes `atan2` for every pixel on f32 images. |
| [Hough Line Transform](opencv/imgproc/tutorial_hough_lines.mdx) | Canny + standard Hough lines | 640x480 grey | 6.582 ms | 22.751 ms | 5.944 ms | 0.26x | `oxipix::imgproc` is faster than the pure-Rust snippet here: almost all of the snippet time is `imageproc` Canny (see the Canny row), not the transform. |
| [Hough Circle Transform](opencv/imgproc/tutorial_hough_circle.mdx) | Canny + circle Hough (r=15..40) | 384x303 grey | 3.974 ms | — | 0.899 ms | — | — |
| [Image Pyramids](opencv/imgproc/tutorial_pyramids.mdx) | 3-level pyrDown | 451x300 RGB | 0.045 ms | 1.954 ms | 0.136 ms | 0.07x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it only computes the kept rows and columns of a 5-tap blur, while the snippet blurs every pixel in f32 and discards three quarters. |
| [Affine Transformations](opencv/imgproc/tutorial_warp_affine.mdx) | Rotate 30 deg + scale 0.6 | 512x512 RGB | 0.264 ms | 2.758 ms | 0.632 ms | 0.23x | `oxipix::imgproc` is faster than the pure-Rust snippet here: it warps pixel slices, while the snippet evaluates the transform and an f32 bilinear sample per pixel through generic accessors. |
| [Template Matching](opencv/imgproc/tutorial_template_matching.mdx) | Template match (TM_SQDIFF) | 451x300 vs 40x40 grey | 1.636 ms | 119.941 ms | 1.061 ms | 0.01x | imageproc template matching evaluates every window directly, O(W*H*w*h), while `oxipix::imgproc::template` and OpenCV correlate in the frequency domain (OXI-92). |

## Summary by crate

Every operation with each crate's median time and gap to OpenCV (fresh output buffer). `opt` is the fat-LTO, native-CPU build. The ranked work list is the [performance queue](perf-queue.md).

| Operation | OpenCV | image/imageproc | oxipix | Best gap |
|---|---|---|---|---|
| Median filter (5x5, r=2) | 0.435 ms | 18.2 ms, 41.8x (42.5x opt) | 3.2 ms, 7.4x (7.1x opt) | 7.1x |
| FAST-9 corners (t=30, 3x3 non-max suppression, uncapped) | 0.564 ms | 3.4 ms, 6.1x (5.5x opt) | 2.7 ms, 4.8x (4.3x opt) | 4.3x |
| Erode (5x5 square, r=2) | 0.010 ms | 0.3 ms, 28.0x (29.6x opt) | 0.0 ms, 3.8x (3.7x opt) | 3.7x |
| Bilateral filter (d=5, r=2, sc=30) | 0.806 ms | 9.2 ms, 11.4x (7.2x opt) | 3.4 ms, 4.2x (3.5x opt) | 3.5x |
| Distance transform (L2) | 0.249 ms | 0.9 ms, 3.5x (3.4x opt) | 1.0 ms, 4.0x (4.1x opt) | 3.4x |
| 3-level pyrDown | 0.045 ms | 2.0 ms, 43.4x (41.0x opt) | 0.1 ms, 3.0x (3.0x opt) | 3.0x |
| Find contours + approxPolyDP | 0.158 ms | 0.5 ms, 3.2x (3.0x opt) | — | 3.0x |
| FAST + BRIEF matching (t=20, 250 kp, up to 32 bits) | 2.369 ms | 12.4 ms, 5.2x (4.9x opt) | 7.4 ms, 3.1x (3.0x opt) | 3.0x |
| Top-hat morphology (7x7, r=3) | 0.028 ms | 0.4 ms, 16.0x (40.9x opt) | 0.1 ms, 2.5x (2.5x opt) | 2.5x |
| Rotate 30 deg + scale 0.6 | 0.264 ms | 2.8 ms, 10.4x (9.9x opt) | 0.6 ms, 2.4x (2.4x opt) | 2.4x |
| SSIM (11x11 Gaussian) | 3.097 ms | 8.8 ms, 2.8x (1.9x opt) | 5.8 ms, 1.9x (1.8x opt) | 1.8x |
| Contrast + brightness (a=1.3, b=40) | 0.064 ms | 0.5 ms, 7.8x (5.4x opt) | 0.1 ms, 2.1x (1.8x opt) | 1.8x |
| addWeighted (0.5 / 0.5) | 0.038 ms | 0.3 ms, 7.2x (5.8x opt) | 0.1 ms, 1.7x (1.7x opt) | 1.7x |
| Perspective unwarp (4-point quad) | 0.586 ms | 4.1 ms, 7.1x (7.1x opt) | 0.9 ms, 1.5x (1.5x opt) | 1.5x |
| Gaussian blur (sigma=1.1) | 0.198 ms | 1.9 ms, 9.8x (9.6x opt) | 0.3 ms, 1.4x (1.4x opt) | 1.4x |
| HSV red range mask | 0.124 ms | 0.2 ms, 1.6x (1.5x opt) | 0.3 ms, 2.1x (1.2x opt) | 1.2x |
| Otsu binary threshold | 0.030 ms | 0.0 ms, 1.5x (1.5x opt) | 0.0 ms, 1.2x (1.2x opt) | 1.2x |
| 2D convolution (5x5 box kernel) | 0.662 ms | 4.0 ms, 6.0x (4.6x opt) | 0.9 ms, 1.3x (1.2x opt) | 1.2x |
| PSNR | 0.146 ms | 0.4 ms, 2.8x (2.7x opt) | 0.0 ms, 0.1x (1.1x opt) | 0.1x |
| Oriented keypoints (t=30, max=250) | 6.597 ms | 2.4 ms, 0.4x (0.3x opt) | — | 0.3x |
| Histogram equalisation | 0.254 ms | 0.4 ms, 1.4x (1.4x opt) | 0.3 ms, 1.3x (0.9x opt) | 0.9x |
| Box blur (5x5, r=2) | 0.239 ms | 1.5 ms, 6.2x (5.6x opt) | 0.2 ms, 1.0x (0.9x opt) | 0.9x |
| Gaussian blur + Laplacian edge | 0.746 ms | 4.0 ms, 5.3x (2.6x opt) | 0.9 ms, 1.2x (1.0x opt) | 1.0x |
| Sobel X derivative | 0.144 ms | 4.4 ms, 30.7x (29.0x opt) | 0.1 ms, 0.7x (0.7x opt) | 0.7x |
| Gaussian blur + Canny (50/150) | 2.214 ms | 18.3 ms, 8.3x (7.2x opt) | 1.8 ms, 0.8x (0.8x opt) | 0.8x |
| Canny + standard Hough lines | 6.727 ms | 22.8 ms, 3.4x (3.1x opt) | 5.9 ms, 0.9x (0.9x opt) | 0.9x |
| Canny + circle Hough (r=15..40) | 3.944 ms | — | 0.9 ms, 0.2x (0.2x opt) | 0.2x |
| Template match (TM_SQDIFF) | 1.635 ms | 119.9 ms, 73.4x (73.5x opt) | 1.1 ms, 0.7x (0.7x opt) | 0.7x |
