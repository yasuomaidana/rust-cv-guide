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
