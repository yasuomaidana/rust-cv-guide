//! `cvg-bench chain`: chains of 1 to 16 operations on RGBA pictures, the CPU against the GPU. Prints the Markdown
//! tables of the guide's "When the GPU wins" page.

mod example;
#[cfg(test)]
mod tests;

use crate::measure::time_ms;
use example::{Op, cpu, gpu_chain, gpu_per_operation, opencv};
use image::{Rgba, RgbaImage};
use oxipix::gpu::{GAUSSIAN_3X3, GpuContext};
use std::hint::black_box;

const SHARPEN: [f32; 9] = [0.0, -1.0, 0.0, -1.0, 5.0, -1.0, 0.0, -1.0, 0.0];
/// A mild perspective, destination to source.
const WARP: [f32; 9] = [1.0, 0.02, 1.0, 0.01, 1.0, 1.0, 0.00001, 0.0, 1.0];
const LENGTHS: [usize; 5] = [1, 2, 4, 8, 16];
const SIZES: [(&str, u32, u32); 3] = [
    ("640x480", 640, 480),
    ("1920x1080", 1920, 1080),
    ("3840x2160", 3840, 2160),
];

/// A list of `n` operations of one kind.
type Kind = fn(usize) -> Vec<Op>;

/// `n` filters alternating blur and sharpen.
fn filters(n: usize) -> Vec<Op> {
    [Op::Filter(GAUSSIAN_3X3), Op::Filter(SHARPEN)]
        .into_iter()
        .cycle()
        .take(n)
        .collect()
}

/// `n` perspective warps.
fn warps(n: usize) -> Vec<Op> {
    vec![Op::Warp(WARP); n]
}

fn picture(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| {
        Rgba([(x % 251) as u8, (y % 241) as u8, ((x + y) % 239) as u8, 255])
    })
}

/// One table row: the median milliseconds of every arm for `ops` on `input`.
fn row(ctx: &GpuContext, label: &str, input: &RgbaImage, ops: &[Op]) -> String {
    let threads = time_ms(9, || {
        black_box(cpu(input, ops));
    });
    let reference = time_ms(9, || {
        black_box(opencv(input, ops).expect("opencv chain"));
    });
    let per_operation = time_ms(9, || {
        black_box(gpu_per_operation(input, ops));
    });
    let chain = time_ms(9, || {
        black_box(gpu_chain(ctx, input, ops).expect("gpu chain"));
    });
    format!(
        "| {label} | {} | {threads:.2} | {reference:.2} | {per_operation:.2} | {chain:.2} | {:.1}x | {:.1}x |",
        ops.len(),
        threads / chain,
        reference / chain,
    )
}

/// Prints one table per kind of operation.
pub fn run() {
    let ctx = GpuContext::global().expect("this benchmark needs a GPU adapter");
    println!("adapter: {}", ctx.adapter_name());
    println!("threads: {}", rayon::current_num_threads());
    println!("load at start: {:?}", crate::load_average());
    let kinds: [(&str, Kind); 2] = [("3x3 filters", filters), ("perspective warps", warps)];
    for (title, ops) in kinds {
        println!("\n### {title}\n");
        println!(
            "| Picture | N | oxipix, all threads | OpenCV, all threads | GPU, one call per step | GPU chain | chain vs oxipix | chain vs OpenCV |"
        );
        println!("|---|---|---|---|---|---|---|---|");
        for (label, width, height) in SIZES {
            let input = picture(width, height);
            for n in LENGTHS {
                println!("{}", row(ctx, label, &input, &ops(n)));
                eprintln!("{title} {label} N={n}: load {:?}", crate::load_average());
            }
        }
    }
    println!("\nload at end: {:?}", crate::load_average());
}
