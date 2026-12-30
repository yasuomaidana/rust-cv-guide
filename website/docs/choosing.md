---
title: Rust only, OpenCV, or both?
---

The guide shows each tutorial three ways: Rust only (`image` + `imageproc`, or `oxipix`) and the `opencv` crate, which calls a native OpenCV. This page says, from the benchmarks, where staying in Rust costs little and where OpenCV is worth the dependency. The `opencv` column is what a Rust program gets from the guide's `opencv` example on all threads, including the copies between `image` buffers and OpenCV matrices. The Rust column is the fastest Rust backend measured, including `oxipix` with its `parallel` feature.

The rule: "Rust only" only where Rust is as fast as OpenCV (at most 1.05x of its time) or faster; where OpenCV is faster by up to 4x, stay in Rust unless this step is your bottleneck; beyond that, call OpenCV for it.

| Operation | Picture | Fastest Rust | `opencv` crate | Rust vs OpenCV | Recommendation |
|---|---|---|---|---|---|
| addWeighted (0.5 / 0.5) | 320x240 RGB | 0.04 ms (oxipix) | 0.19 ms | 0.2x | Rust only |
| Contrast + brightness (a=1.3, b=40) | 600x400 RGB | 0.09 ms (oxipix, threads) | 0.30 ms | 0.3x | Rust only |
| PSNR | 640x480 grey | 0.04 ms (oxipix, threads) | 0.08 ms | 0.5x | Rust only |
| SSIM (11x11 Gaussian) | 640x480 grey | 9.44 ms (oxipix, threads) | 126.43 ms | 0.1x | Rust only |
| FAST-9 corners (t=30, 3x3 non-max suppression, uncapped) | 868x600 grey | 0.99 ms (oxipix) | 1.99 ms | 0.5x | Rust only |
| ORB detect, no descriptors (250 features, 8 levels, scale 1.2, FAST t=20, 31x31 patch) | 868x600 grey | 20.25 ms (oxipix, threads) | 99.15 ms | 0.2x | Rust only |
| FAST + BRIEF matching (t=20, 250 kp, up to 32 bits) | 868x600 vs 856x593 grey | 9.23 ms (oxipix) | 29.39 ms | 0.3x | Rust only |
| Perspective unwarp (4-point quad) | 640x480 RGB | 1.87 ms (oxipix) | 2.49 ms | 0.8x | Rust only |
| Otsu binary threshold | 384x303 grey | 0.08 ms (oxipix) | 0.12 ms | 0.6x | Rust only |
| HSV red range mask | 320x240 RGB | 0.28 ms (oxipix) | 0.43 ms | 0.6x | Rust only |
| Histogram equalisation | 640x480 grey | 0.46 ms (oxipix, threads) | 1.11 ms | 0.4x | Rust only |
| Erode (5x5 square, r=2) | 384x303 grey | 0.02 ms (oxipix) | 0.04 ms | 0.5x | Rust only |
| Top-hat morphology (7x7, r=3) | 384x303 grey | 0.07 ms (oxipix) | 0.10 ms | 0.7x | Rust only |
| Distance transform (L2) | 384x303 mask | 1.20 ms (oxipix) | 0.62 ms | 1.9x | Rust first; call OpenCV for this step if it is your bottleneck |
| Find contours + approxPolyDP | 560x420 mask | 0.31 ms (oxipix, threads) | 0.54 ms | 0.6x | Rust only |
| Box blur (5x5, r=2) | 451x300 RGB | 0.23 ms (oxipix) | 0.78 ms | 0.3x | Rust only |
| Gaussian blur (sigma=1.1) | 451x300 RGB | 0.29 ms (oxipix) | 2.22 ms | 0.1x | Rust only |
| Median filter (5x5, r=2) | 451x300 RGB | 0.50 ms (oxipix) | 1.69 ms | 0.3x | Rust only |
| Bilateral filter (d=5, r=2, sc=30) | 451x300 RGB | 1.50 ms (oxipix, threads) | 5.20 ms | 0.3x | Rust only |
| 2D convolution (5x5 box kernel) | 451x300 RGB | 0.39 ms (oxipix) | 2.03 ms | 0.2x | Rust only |
| Gaussian blur + Laplacian edge | 640x480 grey | 0.67 ms (oxipix) | 5.64 ms | 0.1x | Rust only |
| Sobel X derivative | 640x480 grey | 0.15 ms (oxipix) | 0.54 ms | 0.3x | Rust only |
| Gaussian blur + Canny (50/150) | 640x480 grey | 2.64 ms (oxipix) | 6.15 ms | 0.4x | Rust only |
| Canny + standard Hough lines | 640x480 grey | 36.45 ms (oxipix) | 56.27 ms | 0.6x | Rust only |
| Canny + circle Hough (r=15..40) | 384x303 grey | 2.08 ms (oxipix) | 28.87 ms | 0.1x | Rust only |
| 3-level pyrDown | 451x300 RGB | 0.09 ms (oxipix) | 0.28 ms | 0.3x | Rust only |
| Rotate 30 deg + scale 0.6 | 512x512 RGB | 0.75 ms (oxipix) | 1.14 ms | 0.7x | Rust only |
| Template match (TM_SQDIFF) | 451x300 vs 40x40 grey | 2.49 ms (oxipix, threads) | 6.12 ms | 0.4x | Rust only |
| Gaussian blur (sigma=1.1, RGB) | small (640x480) | 0.72 ms (oxipix) | 2.78 ms | 0.3x | Rust only |
| Sobel x (grey) | small (640x480) | 0.08 ms (oxipix) | 0.27 ms | 0.3x | Rust only |
| Canny 50/150 (grey) | small (640x480) | 1.58 ms (oxipix) | 4.64 ms | 0.3x | Rust only |
| Median 5x5 (RGB) | small (640x480) | 0.55 ms (oxipix, threads) | 1.15 ms | 0.5x | Rust only |
| Erode 5x5 (grey) | small (640x480) | 0.06 ms (oxipix) | 0.11 ms | 0.6x | Rust only |
| Bilateral r=2 (RGB) | small (640x480) | 5.70 ms (oxipix) | 5.22 ms | 1.1x | Rust first; call OpenCV for this step if it is your bottleneck |
| Rotate 30 deg, scale 0.6 (RGB) | small (640x480) | 0.58 ms (oxipix) | 1.06 ms | 0.5x | Rust only |
| pyrDown (RGB) | small (640x480) | 0.14 ms (oxipix) | 0.31 ms | 0.5x | Rust only |
| Gaussian blur (sigma=1.1, RGB) | medium (1920x1080) | 7.42 ms (oxipix) | 20.66 ms | 0.4x | Rust only |
| Sobel x (grey) | medium (1920x1080) | 0.53 ms (oxipix) | 4.04 ms | 0.1x | Rust only |
| Canny 50/150 (grey) | medium (1920x1080) | 3.70 ms (oxipix, threads) | 76.07 ms | 0.0x | Rust only |
| Median 5x5 (RGB) | medium (1920x1080) | 3.76 ms (oxipix, threads) | 25.30 ms | 0.1x | Rust only |
| Erode 5x5 (grey) | medium (1920x1080) | 0.40 ms (oxipix) | 6.45 ms | 0.1x | Rust only |
| Bilateral r=2 (RGB) | medium (1920x1080) | 45.75 ms (oxipix, threads) | 36.42 ms | 1.3x | Rust first; call OpenCV for this step if it is your bottleneck |
| Rotate 30 deg, scale 0.6 (RGB) | medium (1920x1080) | 3.40 ms (oxipix) | 16.14 ms | 0.2x | Rust only |
| pyrDown (RGB) | medium (1920x1080) | 1.20 ms (oxipix, threads) | 3.32 ms | 0.4x | Rust only |
| Gaussian blur (sigma=1.1, RGB) | big (3840x2160) | 9.98 ms (oxipix, threads) | 22.88 ms | 0.4x | Rust only |
| Sobel x (grey) | big (3840x2160) | 2.78 ms (oxipix, threads) | 20.78 ms | 0.1x | Rust only |
| Canny 50/150 (grey) | big (3840x2160) | 29.97 ms (oxipix) | 52.60 ms | 0.6x | Rust only |
| Median 5x5 (RGB) | big (3840x2160) | 15.35 ms (oxipix, threads) | 23.29 ms | 0.7x | Rust only |
| Erode 5x5 (grey) | big (3840x2160) | 1.47 ms (oxipix, threads) | 4.00 ms | 0.4x | Rust only |
| Bilateral r=2 (RGB) | big (3840x2160) | 82.75 ms (oxipix, threads) | 129.17 ms | 0.6x | Rust only |
| Rotate 30 deg, scale 0.6 (RGB) | big (3840x2160) | 11.49 ms (oxipix, threads) | 37.40 ms | 0.3x | Rust only |
| pyrDown (RGB) | big (3840x2160) | 6.76 ms (oxipix) | 42.83 ms | 0.2x | Rust only |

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

