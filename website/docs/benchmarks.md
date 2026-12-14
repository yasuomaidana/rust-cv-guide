---
title: Performance benchmarks
---

Incremental performance reference comparing native **OpenCV**, pure Rust (`image` + `imageproc`), and **`oximedia-cv` / `oxipix`** across every implemented tutorial.

- **Host / profile:** macos aarch64 (`cargo run --release`)
- **OpenCV:** 5.1.0
- **Crates:** `oximedia-cv` 0.2.1, `oxipix` 0.1.0, `imageproc` 0.27.0
- **oxipix imgproc backend:** https://github.com/yasuomaidana/oxipix?rev=fdb620e85a8722e2b91d571ffeb3ec2348f3459f#fdb620e85a8722e2b91d571ffeb3ec2348f3459f (imgproc + parallel)
- **Divergence thresholds:** >= 3.0x (`oximedia` vs pure Rust) or >= 20.0x vs OpenCV triggers an automated warning callout.

| Tutorial | Operation | Input | OpenCV | Pure Rust | oximedia / oxipix | oxi / Rust | Notes |
|---|---|---|---|---|---|---|---|
| [Adding (blending) two images using OpenCV](opencv/core/tutorial_adding_images.mdx) | addWeighted (0.5 / 0.5) | 320x240 RGB | 0.038 ms | 0.274 ms | 0.518 ms | 1.89x | — |
| [Changing the contrast and brightness of an image!](opencv/core/tutorial_basic_linear_transform.mdx) | Contrast + brightness (a=1.3, b=40) | 600x400 RGB | 0.063 ms | 0.496 ms | — (OXI-88) | — | — |
| [Video Input with OpenCV and similarity measurement](opencv/app/tutorial_video_input_psnr_ssim.mdx) | PSNR | 640x480 grey | 0.146 ms | 0.405 ms | 0.432 ms | 1.07x | — |
| [Video Input with OpenCV and similarity measurement](opencv/app/tutorial_video_input_psnr_ssim.mdx) | SSIM (11x11 Gaussian) | 640x480 grey | 3.121 ms | 8.806 ms | 111.719 ms | 12.69x | oximedia-cv's SSIM (15.4x slower than pure Rust separable SSIM, 32.6x slower than OpenCV) runs a non-separable 2D 11x11 window loop with per-tap bounds checks per pixel instead of 5 separable 1D passes (cool-japan/oximedia#31). |
| [Feature Detection](opencv/features/tutorial_feature_detection.mdx) | FAST-9 corners (t=30, 3x3 non-max suppression, uncapped) | 868x600 grey | 0.575 ms | 3.433 ms | 7.535 ms | 2.19x | oximedia-cv's FastDetector misses corners whose 9-pixel arc wraps around the ring (1424 corners against 2091 in OpenCV and 2204 in imageproc), so its time is for less work. Known difference, see PERF_QUEUE.md. |
| [Feature Detection](opencv/features/tutorial_feature_detection.mdx) | Oriented keypoints (t=30, max=250) | 868x600 grey | 6.629 ms | 2.376 ms | 7.371 ms | 3.10x | oximedia-cv's FastDetector (about 7 ms) is about 3x slower than imageproc's oriented FAST (about 2 ms) on the same 868x600 photo. Tracked in the perf queue under feature_detection_fast and feature_description. |
| [Feature Description](opencv/features/tutorial_feature_description.mdx) | FAST + BRIEF matching (t=20, 250 kp, up to 32 bits) | 868x600 vs 856x593 grey | 2.363 ms | 12.390 ms | 16.436 ms | 1.33x | — |
| [Basic concepts of the homography explained with code](opencv/features/tutorial_homography.mdx) | Perspective unwarp (4-point quad) | 640x480 RGB | 0.586 ms | 4.135 ms | 6.718 ms | 1.62x | — |
| [Basic Thresholding Operations](opencv/imgproc/tutorial_threshold.mdx) | Otsu binary threshold | 384x303 grey | 0.030 ms | 0.045 ms | 0.166 ms | 3.69x | The oxipix threshold helper runs a per-pixel GrayImage::from_fn wrapper over otsu_threshold (~3.6x slower than imageproc's tight slice loop; native slice thresholding tracked in OXI-89). |
| [Thresholding Operations using inRange](opencv/imgproc/tutorial_threshold_inRange.mdx) | HSV red range mask | 320x240 RGB | 0.124 ms | 0.201 ms | 0.445 ms | 2.21x | — |
| [Histogram Equalization](opencv/imgproc/tutorial_histogram_equalization.mdx) | Histogram equalisation | 640x480 grey | 0.253 ms | 0.353 ms | 0.305 ms | 0.86x | — |
| [Eroding and Dilating](opencv/imgproc/tutorial_erosion_dilatation.mdx) | Erode (5x5 square, r=2) | 384x303 grey | 0.010 ms | 0.280 ms | 3.274 ms | 11.69x | oximedia-cv erode is 11.4x slower than imageproc (335x slower than OpenCV) because StructuringElement::iter_active recomputes (i % w, i / w) offsets and checks bounds per tap with no separable rectangular fast path (cool-japan/oximedia#30). |
| [More Morphology Transformations](opencv/imgproc/tutorial_opening_closing_hats.mdx) | Top-hat morphology (7x7, r=3) | 384x303 grey | 0.029 ms | 0.447 ms | 14.030 ms | 31.39x | oximedia-cv top_hat is 33.8x slower than imageproc (507x slower than OpenCV) for a 7x7 square window due to non-separable 2D erode/dilate with per-pixel iter_active() coordinate division and bounds checks (cool-japan/oximedia#30). |
| [Image Segmentation with Distance Transform and Watershed Algorithm](opencv/imgproc/tutorial_distance_transform.mdx) | Distance transform (L2) | 384x303 mask | 0.249 ms | 0.867 ms | — (OXI-91) | — | — |
| [Finding contours in your image](opencv/imgproc/tutorial_find_contours.mdx) | Find contours + approxPolyDP | 560x420 mask | 0.158 ms | 0.510 ms | 0.263 ms | 0.52x | — |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Box blur (5x5, r=2) | 451x300 RGB | 0.239 ms | 1.487 ms | 1.588 ms | 1.07x | — |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Gaussian blur (sigma=1.1) | 451x300 RGB | 0.198 ms | 1.947 ms | 4.689 ms | 2.41x | oximedia-cv GaussianBlur is 2.7x slower than image::imageops::blur (23.9x slower than OpenCV) due to per-channel plane splitting and generic 2D/separable float passes without integer SIMD vectorisation (cool-japan/oximedia#29). |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Median filter (5x5, r=2) | 451x300 RGB | 0.435 ms | 18.186 ms | 38.517 ms | 2.12x | Median 5x5 is 41.0x (imageproc) to 90.0x (oximedia-cv) slower than OpenCV: oximedia-cv heap-allocates a Vec and calls sort_unstable() at every pixel instead of using a 256-bin sliding histogram (cool-japan/oximedia#29, OXI-93). |
| [Smoothing Images](opencv/imgproc/tutorial_gausian_median_blur_bilateral_filter.mdx) | Bilateral filter (d=5, r=2, sc=30) | 451x300 RGB | 0.808 ms | 9.165 ms | 34.154 ms | 3.73x | oximedia-cv bilateral filter is 3.6x slower than imageproc (41.5x slower than OpenCV): it runs 3 grayscale passes in f64 calling f64::exp() inside the 4-deep loop without a 256-entry range LUT (cool-japan/oximedia#29, OXI-93). |
| [Making your own linear filters!](opencv/imgproc/tutorial_filter_2d.mdx) | 2D convolution (5x5 box kernel) | 451x300 RGB | 0.662 ms | 3.963 ms | 8.722 ms | 2.20x | — |
| [Laplace Operator](opencv/imgproc/tutorial_laplace_operator.mdx) | Gaussian blur + Laplacian edge | 640x480 grey | 0.733 ms | 3.961 ms | 6.508 ms | 1.64x | — |
| [Sobel Derivatives](opencv/imgproc/tutorial_sobel_derivatives.mdx) | Sobel X derivative | 640x480 grey | 0.144 ms | 4.423 ms | 0.899 ms | 0.20x | Pure Rust imageproc Sobel X is ~4.9x slower than oximedia-cv (27.2x slower than OpenCV) because horizontal_sobel allocates an intermediate i16 buffer and remaps pixels separately, while oximedia-cv writes directly on the flat slice. |
| [Canny Edge Detector](opencv/imgproc/tutorial_canny_detector.mdx) | Gaussian blur + Canny (50/150) | 640x480 grey | 2.237 ms | 18.343 ms | 22.177 ms | 1.21x | — |
| [Hough Line Transform](opencv/imgproc/tutorial_hough_lines.mdx) | Canny + standard Hough lines | 640x480 grey | 6.582 ms | 22.751 ms | 42.109 ms | 1.85x | — |
| [Hough Circle Transform](opencv/imgproc/tutorial_hough_circle.mdx) | Canny + circle Hough (r=15..40) | 384x303 grey | 3.974 ms | — | 63.237 ms | — | — |
| [Image Pyramids](opencv/imgproc/tutorial_pyramids.mdx) | 3-level pyrDown | 451x300 RGB | 0.045 ms | 1.954 ms | 0.867 ms | 0.44x | Pure Rust imageops::resize(Gaussian) is 40.5x slower than OpenCV pyrDown (and 2.1x slower than oximedia-cv pyr_down) because it runs a full variable-radius Gaussian resampler rather than a fixed 5-tap separable pyramid downsample. |
| [Affine Transformations](opencv/imgproc/tutorial_warp_affine.mdx) | Rotate 30 deg + scale 0.6 | 512x512 RGB | 0.264 ms | 2.758 ms | 1.849 ms | 0.67x | — |
| [Template Matching](opencv/imgproc/tutorial_template_matching.mdx) | Template match (TM_SQDIFF) | 451x300 vs 40x40 grey | 1.636 ms | 119.941 ms | — (OXI-92) | — | imageproc template matching is 74.4x slower than OpenCV because it evaluates naive spatial O(W*H*w*h) sliding sums instead of FFT cross-correlation (oxipix support tracked in OXI-92). |

## Summary by crate

Every operation with each crate's median time and gap to OpenCV (fresh output buffer). `opt` is the fat-LTO, native-CPU build. The ranked work list is the [performance queue](perf-queue.md).

| Operation | OpenCV | image/imageproc | oximedia-cv / oxipix 0.1 | oxipix imgproc | Best gap |
|---|---|---|---|---|---|
| Median filter (5x5, r=2) | 0.435 ms | 18.2 ms, 41.8x (42.5x opt) | 38.5 ms, 88.5x (87.2x opt) | 3.2 ms, 7.4x (7.1x opt) | 7.1x |
| FAST-9 corners (t=30, 3x3 non-max suppression, uncapped) | 0.564 ms | 3.4 ms, 6.1x (5.5x opt) | 7.5 ms, 13.4x (12.4x opt) | 2.7 ms, 4.8x (4.3x opt) | 4.3x |
| Erode (5x5 square, r=2) | 0.010 ms | 0.3 ms, 28.0x (29.6x opt) | 3.3 ms, 327.4x (276.6x opt) | 0.0 ms, 3.8x (3.7x opt) | 3.7x |
| Bilateral filter (d=5, r=2, sc=30) | 0.806 ms | 9.2 ms, 11.4x (7.2x opt) | 34.2 ms, 42.4x (42.4x opt) | 3.4 ms, 4.2x (3.5x opt) | 3.5x |
| Distance transform (L2) | 0.249 ms | 0.9 ms, 3.5x (3.4x opt) | — | 1.0 ms, 4.0x (4.1x opt) | 3.4x |
| 3-level pyrDown | 0.045 ms | 2.0 ms, 43.4x (41.0x opt) | 0.9 ms, 19.3x (18.7x opt) | 0.1 ms, 3.0x (3.0x opt) | 3.0x |
| FAST + BRIEF matching (t=20, 250 kp, up to 32 bits) | 2.369 ms | 12.4 ms, 5.2x (4.9x opt) | 16.4 ms, 6.9x (6.5x opt) | 7.4 ms, 3.1x (3.0x opt) | 3.0x |
| Top-hat morphology (7x7, r=3) | 0.028 ms | 0.4 ms, 16.0x (40.9x opt) | 14.0 ms, 501.1x (382.3x opt) | 0.1 ms, 2.5x (2.5x opt) | 2.5x |
| Rotate 30 deg + scale 0.6 | 0.264 ms | 2.8 ms, 10.4x (9.9x opt) | 1.8 ms, 7.0x (6.2x opt) | 0.6 ms, 2.4x (2.4x opt) | 2.4x |
| SSIM (11x11 Gaussian) | 3.097 ms | 8.8 ms, 2.8x (1.9x opt) | 111.7 ms, 36.1x (29.4x opt) | 5.8 ms, 1.9x (1.8x opt) | 1.8x |
| Contrast + brightness (a=1.3, b=40) | 0.064 ms | 0.5 ms, 7.8x (5.4x opt) | — | 0.1 ms, 2.1x (1.8x opt) | 1.8x |
| addWeighted (0.5 / 0.5) | 0.038 ms | 0.3 ms, 7.2x (5.8x opt) | 0.5 ms, 13.6x (12.5x opt) | 0.1 ms, 1.7x (1.7x opt) | 1.7x |
| Find contours + approxPolyDP | 0.158 ms | 0.5 ms, 3.2x (3.0x opt) | 0.3 ms, 1.7x (1.6x opt) | — | 1.6x |
| Perspective unwarp (4-point quad) | 0.586 ms | 4.1 ms, 7.1x (7.1x opt) | 6.7 ms, 11.5x (10.7x opt) | 0.9 ms, 1.5x (1.5x opt) | 1.5x |
| Gaussian blur (sigma=1.1) | 0.198 ms | 1.9 ms, 9.8x (9.6x opt) | 4.7 ms, 23.7x (24.2x opt) | 0.3 ms, 1.4x (1.4x opt) | 1.4x |
| HSV red range mask | 0.124 ms | 0.2 ms, 1.6x (1.5x opt) | 0.4 ms, 3.6x (3.0x opt) | 0.3 ms, 2.1x (1.2x opt) | 1.2x |
| Otsu binary threshold | 0.030 ms | 0.0 ms, 1.5x (1.5x opt) | 0.2 ms, 5.5x (4.6x opt) | 0.0 ms, 1.2x (1.2x opt) | 1.2x |
| 2D convolution (5x5 box kernel) | 0.662 ms | 4.0 ms, 6.0x (4.6x opt) | 8.7 ms, 13.2x (12.6x opt) | 0.9 ms, 1.3x (1.2x opt) | 1.2x |
| PSNR | 0.146 ms | 0.4 ms, 2.8x (2.7x opt) | 0.4 ms, 3.0x (2.7x opt) | 0.0 ms, 0.1x (1.1x opt) | 0.1x |
| Oriented keypoints (t=30, max=250) | 6.597 ms | 2.4 ms, 0.4x (0.3x opt) | 7.4 ms, 1.1x (1.1x opt) | 2.5 ms, 0.4x (0.4x opt) | 0.3x |
| Histogram equalisation | 0.254 ms | 0.4 ms, 1.4x (1.4x opt) | 0.3 ms, 1.2x (1.2x opt) | 0.3 ms, 1.3x (0.9x opt) | 0.9x |
| Box blur (5x5, r=2) | 0.239 ms | 1.5 ms, 6.2x (5.6x opt) | 1.6 ms, 6.6x (6.4x opt) | 0.2 ms, 1.0x (0.9x opt) | 0.9x |
| Gaussian blur + Laplacian edge | 0.746 ms | 4.0 ms, 5.3x (2.6x opt) | 6.5 ms, 8.7x (7.6x opt) | 0.9 ms, 1.2x (1.0x opt) | 1.0x |
| Sobel X derivative | 0.144 ms | 4.4 ms, 30.7x (29.0x opt) | 0.9 ms, 6.2x (5.3x opt) | 0.1 ms, 0.7x (0.7x opt) | 0.7x |
| Gaussian blur + Canny (50/150) | 2.214 ms | 18.3 ms, 8.3x (7.2x opt) | 22.2 ms, 10.0x (8.9x opt) | 1.8 ms, 0.8x (0.8x opt) | 0.8x |
| Canny + standard Hough lines | 6.727 ms | 22.8 ms, 3.4x (3.1x opt) | 42.1 ms, 6.3x (5.8x opt) | 5.9 ms, 0.9x (0.9x opt) | 0.9x |
| Canny + circle Hough (r=15..40) | 3.944 ms | — | 63.2 ms, 16.0x (15.9x opt) | 0.9 ms, 0.2x (0.2x opt) | 0.2x |
| Template match (TM_SQDIFF) | 1.635 ms | 119.9 ms, 73.4x (73.5x opt) | — | 1.1 ms, 0.7x (0.7x opt) | 0.7x |
