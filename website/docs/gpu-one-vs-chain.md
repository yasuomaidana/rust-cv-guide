---
title: "When the GPU wins: one operation vs a chain"
draft: true
---

:::caution Draft, no results yet
This page states a hypothesis and the protocol that tests it. Every number is a TODO placeholder. Nothing here is a measurement.
:::

[Does the GPU help?](gpu.md) times single calls and finds the multi-threaded CPU as fast as or faster than the GPU, transfers included. It also says that the GPU may pay off when many operations are chained on the device without a readback in between, and that those single-call numbers do not measure that. This page is the plan to measure it.

## Hypothesis

1. **One operation:** the multi-threaded CPU beats WGPU, because upload, dispatch and download cost as much as the work.
2. **A chain of operations:** a GPU that keeps the picture resident and runs the whole chain in one command encoder wins from some chain length N upward, because the transfers are paid once, not N times.

The hypothesis can fail. If the GPU never beats the CPU on all threads at any N, the answer for the guide stays the one on the [GPU page](gpu.md).

## Protocol

- **Sizes:** 640x480, 1920x1080 and 3840x2160, RGBA8.
- **Arms:**
  1. CPU, 1 thread.
  2. CPU, all threads (`parallel` feature).
  3. GPU round trip per operation: upload, one dispatch, download, repeated N times.
  4. GPU resident chain: upload once, N dispatches in one command encoder, download once.
- **Chain lengths:** N = 1, 2, 4, 8, 16, with the same operation (or the same fixed list of operations) in every arm so that the work is equal.
- **Reported:** time per arm and size at each N; the **break-even N** (the smallest N where the resident chain beats the best CPU arm) or "none up to 16"; and the share of the GPU time spent in upload and download.
- **Conditions:** load average below 10 during every run (the oxipix kernel PRs were measured at 70 to 300, which is too loaded for wall-clock claims); minimum or median of many calls after warm-up, with the spread reported.
- **Hardware:** one machine with unified memory (Apple M3). Unified memory makes the copies cheap. A discrete GPU pays PCIe copies for upload and download, so the break-even N there is expected to be higher; this page does not measure that, and must not claim it.

The measurements come from oxipix ticket OXI-111 (`docs/research/opencv-parity/07_GPU_CHAINS.md` in the oxipix repository, once it exists). The guide quotes them as reported by oxipix until it reruns them.

## Results

TODO: fill from OXI-111. Do not publish this page with a placeholder left in.

| Size | N | CPU 1 thread | CPU all threads | GPU round trip per op | GPU resident chain | Upload + download share of the resident chain |
|---|---|---|---|---|---|---|
| 640x480 | 1 | TODO | TODO | TODO | TODO | TODO |
| 640x480 | 16 | TODO | TODO | TODO | TODO | TODO |
| 1920x1080 | 1 | TODO | TODO | TODO | TODO | TODO |
| 1920x1080 | 16 | TODO | TODO | TODO | TODO | TODO |
| 3840x2160 | 1 | TODO | TODO | TODO | TODO | TODO |
| 3840x2160 | 16 | TODO | TODO | TODO | TODO | TODO |

Break-even N per size: TODO (640x480), TODO (1080p), TODO (4K).

## What would change the guide's advice

- Break-even N of 2 to 4 at 1080p or above: the guide would recommend resident GPU chains for pipelines of that length.
- No break-even up to N = 16: keep "do not chase the GPU" and say that this was measured on unified memory, where the transfers are cheapest.
