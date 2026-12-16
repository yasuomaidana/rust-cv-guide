---
title: Rust only, OpenCV, or both?
---

The guide shows each tutorial three ways: Rust only (`image` + `imageproc`, or `oxipix`) and the `opencv` crate, which calls a native OpenCV. This page says, from the benchmarks, where staying in Rust costs little and where OpenCV is worth the dependency. The `opencv` column is what a Rust program gets from the guide's `opencv` example on all threads, including the copies between `image` buffers and OpenCV matrices. The Rust column is the fastest Rust backend measured, including `oxipix` with its `parallel` feature.

The rule: "Rust only" only where Rust is as fast as OpenCV (at most 1.05x of its time) or faster; where OpenCV is faster by up to 4x, stay in Rust unless this step is your bottleneck; beyond that, call OpenCV for it.

| Operation | Picture | Fastest Rust | `opencv` crate | Rust vs OpenCV | Recommendation |
|---|---|---|---|---|---|
| addWeighted (0.5 / 0.5) | 320x240 RGB | 0.06 ms (oxipix) | 0.04 ms | 1.6x | Rust first; call OpenCV for this step if it is your bottleneck |
| Contrast + brightness (a=1.3, b=40) | 600x400 RGB | 0.14 ms (oxipix) | 0.06 ms | 2.3x | Rust first; call OpenCV for this step if it is your bottleneck |
| PSNR | 640x480 grey | 0.02 ms (oxipix) | 0.03 ms | 0.7x | Rust only |
| SSIM (11x11 Gaussian) | 640x480 grey | 5.56 ms (oxipix, threads) | 3.36 ms | 1.7x | Rust first; call OpenCV for this step if it is your bottleneck |
| FAST-9 corners (t=30, 3x3 non-max suppression, uncapped) | 868x600 grey | 0.08 ms (oxipix, threads) | 0.63 ms | 0.1x | Rust only |
| ORB detect, no descriptors (250 features, 8 levels, scale 1.2, FAST t=20, 31x31 patch) | 868x600 grey | 2.24 ms (imageproc) | 4.78 ms | 0.5x | Rust only |
| FAST + BRIEF matching (t=20, 250 kp, up to 32 bits) | 868x600 vs 856x593 grey | 1.10 ms (oxipix, threads) | 2.38 ms | 0.5x | Rust only |
| Perspective unwarp (4-point quad) | 640x480 RGB | 0.25 ms (oxipix, threads) | 0.20 ms | 1.3x | Rust first; call OpenCV for this step if it is your bottleneck |
| Otsu binary threshold | 384x303 grey | 0.04 ms (oxipix) | 0.04 ms | 0.9x | Rust only |
| HSV red range mask | 320x240 RGB | 0.20 ms (imageproc) | 0.13 ms | 1.5x | Rust first; call OpenCV for this step if it is your bottleneck |
| Histogram equalisation | 640x480 grey | 0.32 ms (oxipix, threads) | 0.56 ms | 0.6x | Rust only |
| Erode (5x5 square, r=2) | 384x303 grey | 0.04 ms (oxipix) | 0.01 ms | 2.5x | Rust first; call OpenCV for this step if it is your bottleneck |
| Top-hat morphology (7x7, r=3) | 384x303 grey | 0.07 ms (oxipix) | 0.03 ms | 2.1x | Rust first; call OpenCV for this step if it is your bottleneck |
| Distance transform (L2) | 384x303 mask | 0.84 ms (imageproc) | 0.26 ms | 3.3x | Rust first; call OpenCV for this step if it is your bottleneck |
| Find contours + approxPolyDP | 560x420 mask | 0.18 ms (oxipix) | 0.16 ms | 1.1x | Rust first; call OpenCV for this step if it is your bottleneck |
| Box blur (5x5, r=2) | 451x300 RGB | 0.12 ms (oxipix, threads) | 0.25 ms | 0.5x | Rust only |
| Gaussian blur (sigma=1.1) | 451x300 RGB | 0.13 ms (oxipix, threads) | 0.10 ms | 1.2x | Rust first; call OpenCV for this step if it is your bottleneck |
| Median filter (5x5, r=2) | 451x300 RGB | 3.16 ms (oxipix) | 0.14 ms | 23.2x | Mixed approach: call OpenCV for this step |
| Bilateral filter (d=5, r=2, sc=30) | 451x300 RGB | 0.68 ms (oxipix, threads) | 0.45 ms | 1.5x | Rust first; call OpenCV for this step if it is your bottleneck |
| 2D convolution (5x5 box kernel) | 451x300 RGB | 0.26 ms (oxipix, threads) | 0.68 ms | 0.4x | Rust only |
| Gaussian blur + Laplacian edge | 640x480 grey | 0.64 ms (oxipix, threads) | 0.51 ms | 1.3x | Rust first; call OpenCV for this step if it is your bottleneck |
| Sobel X derivative | 640x480 grey | 0.10 ms (oxipix) | 0.16 ms | 0.6x | Rust only |
| Gaussian blur + Canny (50/150) | 640x480 grey | 1.68 ms (oxipix, threads) | 0.74 ms | 2.3x | Rust first; call OpenCV for this step if it is your bottleneck |
| Canny + standard Hough lines | 640x480 grey | 5.89 ms (oxipix, threads) | 2.23 ms | 2.6x | Rust first; call OpenCV for this step if it is your bottleneck |
| Canny + circle Hough (r=15..40) | 384x303 grey | 0.91 ms (oxipix) | 1.29 ms | 0.7x | Rust only |
| 3-level pyrDown | 451x300 RGB | 0.04 ms (oxipix) | 0.05 ms | 0.7x | Rust only |
| Rotate 30 deg + scale 0.6 | 512x512 RGB | 0.20 ms (oxipix, threads) | 0.12 ms | 1.6x | Rust first; call OpenCV for this step if it is your bottleneck |
| Template match (TM_SQDIFF) | 451x300 vs 40x40 grey | 1.07 ms (oxipix) | 0.90 ms | 1.2x | Rust first; call OpenCV for this step if it is your bottleneck |
| Gaussian blur (sigma=1.1, RGB) | small (640x480) | 0.24 ms (oxipix, threads) | 0.21 ms | 1.2x | Rust first; call OpenCV for this step if it is your bottleneck |
| Sobel x (grey) | small (640x480) | 0.06 ms (oxipix) | 0.10 ms | 0.6x | Rust only |
| Canny 50/150 (grey) | small (640x480) | 1.00 ms (oxipix, threads) | 0.47 ms | 2.1x | Rust first; call OpenCV for this step if it is your bottleneck |
| Median 5x5 (RGB) | small (640x480) | 2.44 ms (oxipix, threads) | 0.23 ms | 10.4x | Mixed approach: call OpenCV for this step |
| Erode 5x5 (grey) | small (640x480) | 0.07 ms (oxipix) | 0.04 ms | 2.1x | Rust first; call OpenCV for this step if it is your bottleneck |
| Bilateral r=2 (RGB) | small (640x480) | 1.46 ms (oxipix, threads) | 0.69 ms | 2.1x | Rust first; call OpenCV for this step if it is your bottleneck |
| Rotate 30 deg, scale 0.6 (RGB) | small (640x480) | 0.23 ms (oxipix, threads) | 0.14 ms | 1.7x | Rust first; call OpenCV for this step if it is your bottleneck |
| pyrDown (RGB) | small (640x480) | 0.06 ms (oxipix) | 0.06 ms | 0.9x | Rust only |
| Gaussian blur (sigma=1.1, RGB) | medium (1920x1080) | 1.01 ms (oxipix, threads) | 1.13 ms | 0.9x | Rust only |
| Sobel x (grey) | medium (1920x1080) | 0.37 ms (oxipix) | 0.46 ms | 0.8x | Rust only |
| Canny 50/150 (grey) | medium (1920x1080) | 5.17 ms (oxipix, threads) | 1.82 ms | 2.8x | Rust first; call OpenCV for this step if it is your bottleneck |
| Median 5x5 (RGB) | medium (1920x1080) | 14.75 ms (oxipix, threads) | 1.39 ms | 10.6x | Mixed approach: call OpenCV for this step |
| Erode 5x5 (grey) | medium (1920x1080) | 0.46 ms (oxipix) | 0.23 ms | 2.0x | Rust first; call OpenCV for this step if it is your bottleneck |
| Bilateral r=2 (RGB) | medium (1920x1080) | 10.21 ms (oxipix, threads) | 2.91 ms | 3.5x | Rust first; call OpenCV for this step if it is your bottleneck |
| Rotate 30 deg, scale 0.6 (RGB) | medium (1920x1080) | 1.14 ms (oxipix, threads) | 0.70 ms | 1.6x | Rust first; call OpenCV for this step if it is your bottleneck |
| pyrDown (RGB) | medium (1920x1080) | 0.11 ms (oxipix, threads) | 0.26 ms | 0.4x | Rust only |
| Gaussian blur (sigma=1.1, RGB) | big (3840x2160) | 3.96 ms (oxipix, threads) | 4.30 ms | 0.9x | Rust only |
| Sobel x (grey) | big (3840x2160) | 2.06 ms (oxipix, threads) | 2.12 ms | 1.0x | Rust only |
| Canny 50/150 (grey) | big (3840x2160) | 16.76 ms (oxipix, threads) | 5.45 ms | 3.1x | Rust first; call OpenCV for this step if it is your bottleneck |
| Median 5x5 (RGB) | big (3840x2160) | 63.38 ms (oxipix, threads) | 5.52 ms | 11.5x | Mixed approach: call OpenCV for this step |
| Erode 5x5 (grey) | big (3840x2160) | 2.07 ms (oxipix, threads) | 1.06 ms | 2.0x | Rust first; call OpenCV for this step if it is your bottleneck |
| Bilateral r=2 (RGB) | big (3840x2160) | 40.12 ms (oxipix, threads) | 12.04 ms | 3.3x | Rust first; call OpenCV for this step if it is your bottleneck |
| Rotate 30 deg, scale 0.6 (RGB) | big (3840x2160) | 4.74 ms (oxipix, threads) | 3.19 ms | 1.5x | Rust first; call OpenCV for this step if it is your bottleneck |
| pyrDown (RGB) | big (3840x2160) | 0.44 ms (oxipix, threads) | 1.24 ms | 0.4x | Rust only |

## What each option costs

| | Rust only | `oxipix` imgproc | `opencv` crate | Mixed |
|---|---|---|---|---|
| Native dependency | none | none | OpenCV 4.x or 5.x and clang at build time | OpenCV for the steps that use it |
| WebAssembly | yes | yes | no | not for the OpenCV steps |
| Threads | `imageproc` single-threaded | `parallel` feature, automatic size threshold | OpenCV's thread pool | both |
| Build time and binary size | small | small | large | large |
| Licence | MIT / Apache-2.0 | MIT / Apache-2.0 | crate MIT, OpenCV Apache-2.0 | both |

## Mixing the two

Keep the pipeline in Rust and call OpenCV only for the steps in the table that say so. Moving a picture between the worlds costs one copy each way (the guide's helpers in `snippets-opencv/src/lib.rs`; measured at under 30% of the call on the guide's photographs, and negligible next to a heavy step). In a hot loop, wrap the `image` buffer without copying with `Mat::new_rows_cols_with_data` for as long as the buffer lives.

