---
title: Rust only, OpenCV, or both?
---

The guide shows each tutorial three ways: Rust only (`image` + `imageproc`, or `oxipix`) and the `opencv` crate, which calls a native OpenCV. This page says, from the benchmarks, where staying in Rust costs little and where OpenCV is worth the dependency. The `opencv` column is what a Rust program gets from the guide's `opencv` example on all threads, including the copies between `image` buffers and OpenCV matrices. The Rust column is the fastest Rust backend measured, including `oxipix` with its `parallel` feature.

The rule: within 1.5x of OpenCV, or less than 0.2 ms apart, stay in Rust; up to 4x, stay in Rust unless this step is your bottleneck; beyond that, call OpenCV for it.

| Operation | Picture | Fastest Rust | `opencv` crate | Rust vs OpenCV | Recommendation |
|---|---|---|---|---|---|
| addWeighted (0.5 / 0.5) | 320x240 RGB | 0.06 ms (oxipix) | 0.04 ms | 1.6x | Rust only |
| Contrast + brightness (a=1.3, b=40) | 600x400 RGB | 0.14 ms (oxipix) | 0.06 ms | 2.3x | Rust only |
| Otsu binary threshold | 384x303 grey | 0.04 ms (oxipix) | 0.04 ms | 0.9x | Rust only |
| Histogram equalisation | 640x480 grey | 0.33 ms (oxipix) | 0.52 ms | 0.6x | Rust only |
| Erode (5x5 square, r=2) | 384x303 grey | 0.04 ms (oxipix) | 0.01 ms | 2.5x | Rust only |
| Box blur (5x5, r=2) | 451x300 RGB | 0.12 ms (oxipix, threads) | 0.29 ms | 0.4x | Rust only |
| Gaussian blur (sigma=1.1) | 451x300 RGB | 0.13 ms (oxipix, threads) | 0.24 ms | 0.5x | Rust only |
| Median filter (5x5, r=2) | 451x300 RGB | 3.28 ms (oxipix) | 0.17 ms | 18.9x | Mixed approach: call OpenCV for this step |
| Bilateral filter (d=5, r=2, sc=30) | 451x300 RGB | 0.84 ms (oxipix, threads) | 0.51 ms | 1.7x | Rust first; call OpenCV for this step if it is your bottleneck |
| Gaussian blur + Laplacian edge | 640x480 grey | 0.68 ms (oxipix, threads) | 0.86 ms | 0.8x | Rust only |
| Sobel X derivative | 640x480 grey | 0.11 ms (oxipix, threads) | 0.17 ms | 0.6x | Rust only |
| Gaussian blur + Canny (50/150) | 640x480 grey | 1.69 ms (oxipix, threads) | 0.80 ms | 2.1x | Rust first; call OpenCV for this step if it is your bottleneck |
| 3-level pyrDown | 451x300 RGB | 0.04 ms (oxipix) | 0.05 ms | 0.7x | Rust only |
| Rotate 30 deg + scale 0.6 | 512x512 RGB | 0.21 ms (oxipix, threads) | 0.13 ms | 1.6x | Rust only |
| Template match (TM_SQDIFF) | 451x300 vs 40x40 grey | 1.08 ms (oxipix, threads) | 0.95 ms | 1.1x | Rust only |
| Gaussian blur (sigma=1.1, RGB) | small (640x480) | 0.43 ms (oxipix, threads) | 0.46 ms | 0.9x | Rust only |
| Sobel x (grey) | small (640x480) | 0.06 ms (oxipix) | 0.10 ms | 0.6x | Rust only |
| Canny 50/150 (grey) | small (640x480) | 1.00 ms (oxipix, threads) | 0.49 ms | 2.0x | Rust first; call OpenCV for this step if it is your bottleneck |
| Median 5x5 (RGB) | small (640x480) | 2.64 ms (oxipix, threads) | 0.25 ms | 10.7x | Mixed approach: call OpenCV for this step |
| Erode 5x5 (grey) | small (640x480) | 0.08 ms (oxipix) | 0.04 ms | 2.0x | Rust only |
| Bilateral r=2 (RGB) | small (640x480) | 2.36 ms (oxipix, threads) | 1.88 ms | 1.3x | Rust only |
| Rotate 30 deg, scale 0.6 (RGB) | small (640x480) | 0.42 ms (oxipix, threads) | 0.45 ms | 0.9x | Rust only |
| pyrDown (RGB) | small (640x480) | 0.07 ms (oxipix, threads) | 0.13 ms | 0.6x | Rust only |
| Gaussian blur (sigma=1.1, RGB) | medium (1920x1080) | 16.12 ms (oxipix) | 4.02 ms | 4.0x | Mixed approach: call OpenCV for this step |
| Sobel x (grey) | medium (1920x1080) | 0.61 ms (oxipix, threads) | 1.12 ms | 0.5x | Rust only |
| Canny 50/150 (grey) | medium (1920x1080) | 5.85 ms (oxipix, threads) | 1.98 ms | 3.0x | Rust first; call OpenCV for this step if it is your bottleneck |
| Median 5x5 (RGB) | medium (1920x1080) | 15.75 ms (oxipix, threads) | 1.77 ms | 8.9x | Mixed approach: call OpenCV for this step |
| Erode 5x5 (grey) | medium (1920x1080) | 0.49 ms (oxipix) | 0.28 ms | 1.8x | Rust first; call OpenCV for this step if it is your bottleneck |
| Bilateral r=2 (RGB) | medium (1920x1080) | 28.40 ms (oxipix, threads) | 5.92 ms | 4.8x | Mixed approach: call OpenCV for this step |
| Rotate 30 deg, scale 0.6 (RGB) | medium (1920x1080) | 2.00 ms (oxipix, threads) | 1.47 ms | 1.4x | Rust only |
| pyrDown (RGB) | medium (1920x1080) | 0.12 ms (oxipix, threads) | 0.30 ms | 0.4x | Rust only |
| Gaussian blur (sigma=1.1, RGB) | big (3840x2160) | 4.39 ms (oxipix, threads) | 7.91 ms | 0.6x | Rust only |
| Sobel x (grey) | big (3840x2160) | 2.13 ms (oxipix) | 2.56 ms | 0.8x | Rust only |
| Canny 50/150 (grey) | big (3840x2160) | 18.23 ms (oxipix, threads) | 5.73 ms | 3.2x | Rust first; call OpenCV for this step if it is your bottleneck |
| Median 5x5 (RGB) | big (3840x2160) | 64.26 ms (oxipix, threads) | 5.83 ms | 11.0x | Mixed approach: call OpenCV for this step |
| Erode 5x5 (grey) | big (3840x2160) | 2.16 ms (oxipix) | 1.04 ms | 2.1x | Rust first; call OpenCV for this step if it is your bottleneck |
| Bilateral r=2 (RGB) | big (3840x2160) | 43.86 ms (oxipix, threads) | 14.09 ms | 3.1x | Rust first; call OpenCV for this step if it is your bottleneck |
| Rotate 30 deg, scale 0.6 (RGB) | big (3840x2160) | 5.14 ms (oxipix, threads) | 4.29 ms | 1.2x | Rust only |
| pyrDown (RGB) | big (3840x2160) | 0.49 ms (oxipix, threads) | 1.89 ms | 0.3x | Rust only |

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

