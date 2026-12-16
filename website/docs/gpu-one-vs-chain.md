---
title: "When the GPU wins: one operation vs a chain"
---

[Does the GPU help?](gpu.md) times single calls and finds the multi-threaded CPU as fast as or faster than the GPU. That is only half of the answer. A single GPU call pays for an upload, a dispatch and a readback. A chain of operations that stays on the GPU pays the upload and the readback **once**, however long it is.

:::warning Informative measurement, not yet verified
These numbers were taken on a busy machine (1-minute load 59 to 76, wanted below 10). Load slows the CPU more than the GPU, so the GPU's advantage here is probably **overstated**. A quiet run is tracked in [issue #83](https://github.com/yasuomaidana/rust-cv-guide/issues/83).
:::

## What it shows

- **One operation:** the CPU usually wins or ties.
- **2 to 4 operations:** mixed. The GPU chain starts to pay off, but which arm wins depends on the picture size, the operation and the run.
- **8 operations or more:** in both runs the resident GPU chain beat `oxipix` and OpenCV on all threads, for both kinds of operation and all three sizes.
- **16 operations:** the chain was 2.0x to 8.9x faster than the better of the two CPU libraries.
- **Calling the GPU once per step is not a chain.** It pays the transfers every time, and from 8 steps on it was always slower than the resident chain.

For filters, an earlier quiet-machine study by `oxipix` (load 7 to 9, without an OpenCV arm, with the predecessor of `GpuChain`) found the same shape: the CPU wins one operation, and the chain wins from 2 to 4 operations on. See [07_GPU_CHAINS](https://github.com/yasuomaidana/oxipix/blob/main/docs/research/opencv-parity/07_GPU_CHAINS.md).

## The code

The same list of operations, run four ways. `gpu_chain` is the one that pays off: one `upload`, every step added with `then`, one `download`.

```rust
//! The same list of operations four ways: `oxipix` on the CPU, the GPU called once per operation, a chain that
//! stays on the GPU, and OpenCV. Run the timings with `./run.sh chain`.

use image::{Rgba, RgbaImage};
use opencv::core::{AlgorithmHint, BORDER_CONSTANT, BORDER_REPLICATE, Mat, Point, Scalar};
use opencv::prelude::*;
use opencv::{Result as CvResult, imgproc};
use oxipix::gpu::{Convolve3x3, GpuContext, GpuError, GpuImageExt, WarpPerspective};
use oxipix::imgproc::{filter2d::filter2d, warp::warp_perspective};

/// One step of a pipeline. A warp matrix maps destination pixels to source pixels.
#[derive(Clone, Copy)]
pub enum Op {
    Filter([f32; 9]),
    Warp([f32; 9]),
}

/// `oxipix` on the CPU, one operation after the other (all threads, `parallel` feature).
pub fn cpu(input: &RgbaImage, ops: &[Op]) -> RgbaImage {
    ops.iter().fold(input.clone(), |image, op| match op {
        Op::Filter(kernel) => filter2d(&image, kernel, 3),
        Op::Warp(matrix) => warp_perspective(&image, matrix, image.dimensions()),
    })
}

/// The GPU called once per operation: every step uploads the picture and reads the result back.
pub fn gpu_per_operation(input: &RgbaImage, ops: &[Op]) -> RgbaImage {
    ops.iter().fold(input.clone(), |image, op| match op {
        Op::Filter(kernel) => image.gpu_filter3x3(kernel),
        Op::Warp(matrix) => image.gpu_warp_perspective(matrix, image.width(), image.height()),
    })
}

/// One upload, every operation in one submission, one readback.
pub fn gpu_chain(ctx: &GpuContext, input: &RgbaImage, ops: &[Op]) -> Result<RgbaImage, GpuError> {
    let (width, height) = input.dimensions();
    let chain = ops.iter().fold(ctx.chain(), |chain, op| match *op {
        Op::Filter(kernel) => chain.then(Convolve3x3 { kernel }),
        Op::Warp(inv_h) => chain.then(WarpPerspective {
            inv_h,
            width,
            height,
        }),
    });
    chain.run(&ctx.upload(input)?)?.download::<Rgba<u8>>()
}

/// `cv::filter2D` and `cv::warpPerspective` with the same borders and interpolation, on OpenCV's default threads.
pub fn opencv(input: &RgbaImage, ops: &[Op]) -> CvResult<Mat> {
    let (width, height) = (input.width() as i32, input.height() as i32);
    let flat = Mat::new_rows_cols_with_data(height, width * 4, input.as_raw())?;
    let mut image = flat.reshape(4, height)?.try_clone()?;
    for op in ops {
        let mut next = Mat::default();
        match op {
            Op::Filter(kernel) => {
                let kernel = Mat::from_slice_2d(&kernel.chunks(3).collect::<Vec<_>>())?;
                let anchor = Point::new(-1, -1);
                imgproc::filter_2d(
                    &image,
                    &mut next,
                    -1,
                    &kernel,
                    anchor,
                    0.0,
                    BORDER_REPLICATE,
                )?;
            }
            Op::Warp(matrix) => {
                let matrix = Mat::from_slice_2d(&matrix.chunks(3).collect::<Vec<_>>())?;
                let flags = imgproc::INTER_LINEAR | imgproc::WARP_INVERSE_MAP;
                let (size, white) = (image.size()?, Scalar::all(255.0));
                let hint = AlgorithmHint::ALGO_HINT_DEFAULT;
                imgproc::warp_perspective(
                    &image,
                    &mut next,
                    &matrix,
                    size,
                    flags,
                    BORDER_CONSTANT,
                    white,
                    hint,
                )?;
            }
        }
        image = next;
    }
    Ok(image)
}
```

## Measurements

Apple M3 (8 threads, unified memory, Metal), `oxipix` 0.2.1 and OpenCV 5.1.0, RGBA pictures. Every arm starts from a picture in CPU memory and ends with one, so the GPU arms include the transfers. The CPU arms include one copy of the input. Each cell is the range of the medians of two runs, in milliseconds. Reproduce with `./run.sh chain` in `comparisons/opencv`.

### 3x3 filters (alternating blur and sharpen)

| Picture | N | oxipix, all threads | OpenCV, all threads | GPU, one call per step | GPU chain |
|---|---|---|---|---|---|
| 640x480 | 1 | 0.43 to 0.62 | 0.81 to 0.92 | 0.63 to 1.09 | 0.62 to 1.21 |
| 640x480 | 2 | 0.77 to 1.20 | 1.37 to 1.45 | 1.30 to 2.06 | 0.75 to 1.40 |
| 640x480 | 4 | 1.53 to 2.03 | 2.85 to 2.97 | 2.60 to 5.99 | 0.98 to 1.86 |
| 640x480 | 8 | 3.38 to 9.74 | 5.32 to 7.17 | 6.34 to 6.99 | 1.61 to 2.40 |
| 640x480 | 16 | 7.17 to 10.39 | 10.51 to 12.55 | 11.97 to 16.11 | 3.66 to 3.87 |
| 1920x1080 | 1 | 3.01 to 5.14 | 2.60 to 2.64 | 3.23 to 5.20 | 2.77 to 3.41 |
| 1920x1080 | 2 | 5.32 to 7.83 | 3.07 to 3.93 | 5.85 to 8.44 | 3.32 to 4.86 |
| 1920x1080 | 4 | 10.00 to 13.47 | 4.86 to 7.15 | 11.45 to 20.72 | 5.20 to 8.06 |
| 1920x1080 | 8 | 33.08 to 48.52 | 18.03 to 20.97 | 37.95 to 42.11 | 7.25 to 10.16 |
| 1920x1080 | 16 | 45.91 to 56.29 | 56.28 to 60.23 | 46.63 to 107.52 | 12.87 to 14.22 |
| 3840x2160 | 1 | 11.95 to 19.99 | 7.48 to 10.47 | 11.04 to 18.23 | 9.51 to 25.47 |
| 3840x2160 | 2 | 28.39 to 29.38 | 12.98 to 14.50 | 28.26 to 35.68 | 14.13 to 30.78 |
| 3840x2160 | 4 | 51.26 to 66.34 | 26.19 to 26.76 | 62.16 to 68.69 | 19.02 to 20.55 |
| 3840x2160 | 8 | 123.17 to 128.83 | 65.04 to 79.26 | 130.08 to 133.75 | 29.04 to 32.39 |
| 3840x2160 | 16 | 232.97 to 573.23 | 109.21 to 468.33 | 255.22 to 265.66 | 50.96 to 52.79 |

### Perspective warps

| Picture | N | oxipix, all threads | OpenCV, all threads | GPU, one call per step | GPU chain |
|---|---|---|---|---|---|
| 640x480 | 1 | 0.60 to 0.61 | 0.64 to 0.76 | 0.96 to 0.96 | 0.64 to 0.99 |
| 640x480 | 2 | 1.40 to 1.44 | 1.46 to 1.47 | 1.84 to 2.19 | 1.17 to 2.25 |
| 640x480 | 4 | 1.44 to 6.15 | 1.44 to 7.38 | 2.91 to 9.24 | 1.60 to 2.34 |
| 640x480 | 8 | 2.20 to 5.21 | 2.66 to 4.82 | 6.73 to 7.17 | 1.14 to 2.48 |
| 640x480 | 16 | 5.24 to 5.29 | 4.68 to 5.07 | 12.32 to 12.71 | 2.08 to 2.34 |
| 1920x1080 | 1 | 2.36 to 2.73 | 2.11 to 2.36 | 2.70 to 3.32 | 2.44 to 3.40 |
| 1920x1080 | 2 | 3.31 to 5.72 | 4.01 to 5.22 | 5.18 to 8.07 | 2.93 to 3.24 |
| 1920x1080 | 4 | 7.04 to 7.09 | 8.14 to 14.49 | 11.26 to 13.94 | 3.49 to 5.90 |
| 1920x1080 | 8 | 14.02 to 16.87 | 15.59 to 18.27 | 19.19 to 27.84 | 4.87 to 9.99 |
| 1920x1080 | 16 | 33.62 to 39.27 | 31.69 to 42.30 | 39.34 to 62.84 | 8.04 to 10.64 |
| 3840x2160 | 1 | 6.83 to 16.39 | 8.02 to 19.52 | 12.98 to 21.12 | 21.52 to 29.79 |
| 3840x2160 | 2 | 29.39 to 58.38 | 22.93 to 36.67 | 27.27 to 28.25 | 15.38 to 24.34 |
| 3840x2160 | 4 | 34.83 to 75.84 | 29.51 to 42.84 | 47.68 to 56.81 | 16.69 to 18.65 |
| 3840x2160 | 8 | 66.68 to 83.28 | 61.28 to 90.69 | 76.18 to 291.53 | 19.20 to 20.79 |
| 3840x2160 | 16 | 129.58 to 145.95 | 131.97 to 151.26 | 175.20 to 364.16 | 27.84 to 42.23 |

## Limits

- **Unified memory.** Copies between CPU and GPU are cheap on this machine. A discrete GPU pays PCIe transfers, so its chain has to be longer to win. This page does not measure that.
- **Only what is on the device.** `oxipix` 0.2.1 chains 3x3 filters, perspective warps, undistortion and the grey resize used by ORB. A step that has to run on the CPU in the middle means a readback and a new upload.
- **The pictures are not identical.** The filter arms agree to within rounding. The GPU warp writes white outside the source where the `oxipix` CPU warp writes black, and it truncates where the others round, so a chain of warps drifts by up to one grey level per step (oxipix ticket OXI-157).
