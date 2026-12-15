# Development plan

## Direction (decided 2026-11-24)

- The guide preserves OpenCV's **functionality**, not its API. Rust crates do not have to mirror OpenCV names or signatures.
- **oxipix** (our own library) is the alternative crate beside `image`/`imageproc` (decided 2026-12, RUSTCVGUID-191; it replaces the earlier choice).
- Where both implement a feature, the page shows **both solutions side by side**: code tabs and a live toggle on the same sliders. A test checks that the two agree within a stated tolerance.
- The snippets, the live demos and the benchmark harness use the `oxipix` release from crates.io (0.2.0), with default features off (no wgpu); no git dependency. The switch from oximedia is recorded in [docs/oximedia-to-oxipix.md](../oximedia-to-oxipix.md).
- **RustCV** is catalogued only (native camera/GUI facade, no wasm, no processing of its own).
- Every example has a live WebAssembly demo on its page.

## Definition of done (decided 2026-11-24, updated 2026-11-25)

The examples are the coverage tests. Every new tutorial or feature must:
1. Attempt **both** a pure-Rust (`image` / `imageproc`) solution and an **`oxipix`** solution side by side with shared input controls where both exist.
2. When `oxipix` lacks the capability, file a tracking ticket on `oxipix` (`dendrite chronos request oxipix --synapse cv-guide-oxipix`) and record `oxipix_ticket: OXI-<id>` on the entry in `catalog/coverage/*.yaml`.
3. Update `catalog/benchmarks.json` (`comparisons/opencv`) incrementally with OpenCV 5.1.0 vs pure-Rust vs `oxipix` release timings.
4. When a backend is significantly slower (`>= 3x` between Rust and `oxipix`, or `>= 20x` vs OpenCV), record a root-cause `warning_note` in `catalog/benchmarks.json` (which `cvg-tools generate` renders automatically as a `:::warning Performance difference` admonition on the tutorial page) and file a reproduction and solution issue on `oxipix`.

A tutorial is not finished until `cvg-tools check` proves all of the above: tested example, page numbers asserted by the test, live wasm export, tested alternatives, `oxipix_ticket` or `oxipix` crate, incremental `catalog/benchmarks.json` entry with `warning_note` for divergent rows, and no orphan examples (`RUSTCVGUID-138`, `RUSTCVGUID-152`, `RUSTCVGUID-5`).

## Tickets

| Ticket | Goal | Blocked by |
|---|---|---|
| RUSTCVGUID-133 | Group examples, tests and live bindings by section (`max_files_per_dir = 12`) | |
| RUSTCVGUID-135 | imgproc umbrella: 10 more live examples | 133 |
| RUSTCVGUID-136 | Catalog RustCV, no example | |
| RUSTCVGUID-137 | oxipix examples: contours and homography beside imageproc | 133 |
| RUSTCVGUID-191 | `oxipix` is the alternative crate on every page that has one | |

## imgproc examples (135)

opening_closing_hats, laplace_operator, filter_2d, pyramids, warp_affine, hough_lines, find_contours, distance_transform, template_matching, threshold_inRange. One PR per sub-ticket into the umbrella trunk; the trunk PR targets `main`.
