# OpenCV 5.1.0 vs Pure Rust vs oxipix Benchmark Harness

Standalone runner (excluded from the root workspace so CI does not require native OpenCV) that executes:

1. `bench.cpp` compiled with `-O3` against Homebrew OpenCV 5.1.0 (`opencv5`).
2. `src/main.rs` compiled with `--release` calling the exact functions from `snippets/examples/` for pure Rust and the `oxipix` kernels (`src/oxi.rs`).

It writes measured median wall-clock timings (excluding image decode and fixture setup) to `catalog/benchmarks.json`.

## Running

```bash
./run.sh            # needs Homebrew OpenCV 5.1 (`brew install opencv`); writes ../../catalog/benchmarks.json
```

`run.sh` builds `bench.cpp` with `-O3`, runs the Rust runner twice (default release, then fat LTO + one codegen unit + `target-cpu=native`) and merges both into the catalog.

## What the numbers mean

- `opencv_ms` reuses one output `Mat` (the OpenCV idiom); `opencv_fresh_ms` releases it before each call, so it allocates like the Rust snippets do. Compare Rust against `opencv_fresh_ms`.
- `rust_opt_ms` / `oxipix_opt_ms` come from the optimised build. A gap that survives it is not a build-profile effect.
- `calibration` is the probe-overhead floor: an empty closure and one allocate-and-drop per input size.
- `rust_stats` / `oxipix_stats` hold median, p10, p90, MAD and iteration count. A ratio only counts as a difference when it exceeds 5 % and twice the relative MAD.
- `environment.max_load_average` is the highest one-minute load average seen during the run. From 10 on the catalog is indicative only (the benchmark and queue pages say so): confirm a gap or a fix on an idle machine.
- `parity` is `mismatch` when the backends produce outputs that differ in size or mean (images) or by more than 25 % in count (keypoints, lines). A mismatching row compares different work and must be fixed before its ratio is trusted.

## The oxipix backend

`src/oxi.rs` runs the `oxipix` 0.2.1 (crates.io) `imgproc` kernels on the same input and with the same parameters as each tutorial snippet. Rows carry `oxipix_ms` and friends, and the parity check covers this backend like the others. `feature_detection_orb` times `orb::orb_detect` with the parameters of `cv::ORB::create(250)` (detection only, as `bench.cpp`'s `orb->detect`), and `src/parity.rs` checks on the same decoded pixels that it returns OpenCV's keypoints, and that `orb_detect_and_compute` returns OpenCV's descriptor bytes; `environment.oxipix_source` records the resolved version from `Cargo.lock`.

The row digests compare each side with its own decoded input, and `bench.cpp` decodes the JPEG photos with OpenCV's `imread` while the Rust side uses `image`, so counts can differ by a few (FAST on `building.jpg`: 2091 for OpenCV, 2095 for `oxipix`). `src/parity.rs` (run by `cargo test`) removes that variable: it gives OpenCV, through the `opencv` crate, the very same pixels and requires `pyramid::pyr_down` and `pyramid::pyr_up` to be bit-exact (grey and colour), `features::fast` to return the same corners and responses as `cv::FAST(TYPE_9_16, nonmax)`, and `contours::find_contours` to find as many borders as `findContours(RETR_LIST)` and keep as many outlines after `approxPolyDP`.

## GPU chains (`./run.sh chain`)

`src/chain/` runs 1 to 16 3x3 filters or perspective warps on RGBA pictures four ways (`oxipix` on all threads, OpenCV on all threads, one GPU call per step, a resident `GpuChain`) and prints the tables of the website's "When the GPU wins" page. `cargo test chain::` checks that the four compute the same picture. It needs a GPU and a load average under 10.

## The adoption gate (`./run.sh gate`)

oxipix [ADR-0006](https://github.com/yasuomaidana/oxipix/blob/main/docs/adr/0006-adoption-gate.md) ships an operation only if `r = oxipix / OpenCV <= 1.05` at small (256x256), medium (1920x1080) and large (3840x2160) pictures, in two modes: one thread against `cv::setNumThreads(1)` (process CPU time), and all threads (`parallel`) against OpenCV's default threads (wall clock).

```bash
uptime                                  # wait for a load average well under 10
./run.sh gate                           # writes ../../catalog/perf_gate.json
(cd ../.. && cargo run -p cvg-tools -- perf-gate)   # table per operation; non-zero exit unless the gate passes
```

- **Rounds:** nine interleaved rounds (the `gate.cpp` binary, then the Rust side, nine times). A side's time is the lower quartile of its round medians. Cells with `1.05 < r <= 1.10` are measured again, once, over another nine rounds, and the second result decides (`first_r` keeps the first).
- **Verdicts:** `pass`, `FAIL`, `RERUN` (borderline and not measured again), `MISMATCH` (the two outputs differ in size, mean or count), `MISSING`. A run with a load average of 10 or more, or fewer than nine rounds, is indicative and never passes.
- **Same work:** both sides build the same procedural pictures, allocate a fresh output per call and use matching parameters. Where `oxipix` takes `ceil(2 sigma)` taps a side, OpenCV is given that kernel size. The output fingerprint check is coarse; golden-output tests live in oxipix.
- **File:** `catalog/benchmarks.json` is unchanged. The gate has its own file with cells `{op, size, mode, oxipix: {time, mad, rounds}, opencv, parity, first_r}` and an `environment` block. Operations are listed in `catalog/perf_gate.yaml`.
- **Shorter runs:** `CVG_GATE_SIZES=small,medium` (then `perf-gate --sizes small,medium`), `CVG_GATE_OPS=clahe,canny`, `CVG_GATE_ROUNDS=1`.
- **oxipix source:** the `oxipix` line of `Cargo.toml` is the only place that names it.

Not implemented from the ADR: golden outputs with stated tolerances, the forced-parallel equals forced-sequential tests, WGPU twins, the `unstable` feature rule, benchmarking of other candidate crates, the inference adapter baseline, Gap Records, and the x86_64 and discrete GPU runs. BRIEF has no probe and shows as `MISSING`, so the full gate cannot pass yet.
