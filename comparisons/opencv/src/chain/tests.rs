//! The four arms must do the same work before their times mean anything.

use super::example::{cpu, gpu_chain, gpu_per_operation, opencv};
use super::{filters, picture, warps};
use opencv::prelude::*;
use oxipix::gpu::GpuContext;
use rstest::rstest;

/// Mean absolute difference per byte over the pixels the CPU result took from inside the source (alpha 255). Outside
/// it the CPU warp of `oxipix` writes transparent black, while the GPU warp and the OpenCV call here write white.
fn mean_difference(want: &[u8], got: &[u8]) -> f64 {
    assert_eq!(want.len(), got.len());
    let inside = want
        .chunks(4)
        .zip(got.chunks(4))
        .filter(|(w, _)| w[3] == 255);
    let (total, count) = inside.fold((0u64, 0u64), |(total, count), (w, g)| {
        let pixel: u64 = w
            .iter()
            .zip(g)
            .map(|(&x, &y)| u64::from(x.abs_diff(y)))
            .sum();
        (total + pixel, count + 4)
    });
    assert!(
        count > want.len() as u64 / 2,
        "most of the picture is inside"
    );
    total as f64 / count as f64
}

#[rstest]
fn every_arm_computes_the_same_picture(
    #[values(filters(1), filters(4), warps(1), warps(4))] ops: Vec<super::Op>,
) {
    let ctx = GpuContext::global().expect("GPU adapter");
    let input = picture(320, 240);
    let want = cpu(&input, &ops);
    let chain = gpu_chain(ctx, &input, &ops).expect("chain");
    let steps = gpu_per_operation(&input, &ops);
    let native = opencv(&input, &ops).expect("opencv");
    for (name, got) in [
        ("chain", chain.as_raw().as_slice()),
        ("per operation", steps.as_raw().as_slice()),
        ("opencv", native.data_bytes().expect("bytes")),
    ] {
        let difference = mean_difference(want.as_raw(), got);
        println!("{name}: {difference:.3}");
        assert!(difference < 2.0, "{name} differs by {difference}");
    }
}
