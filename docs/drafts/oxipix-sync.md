# oxipix sync draft (not published)

Source: oxipix `origin/main` (d6b64cf) and open pull requests, read 2026-11-30. Ratios are reported by the oxipix PR, single thread, loaded machine (load average 70 to 300 for #14 to #16), not guide measurements. The guide pins `oxipix = "0.1"` from crates.io, so none of these kernels can be used by a snippet until oxipix releases them.

## Inventory

| oxipix module | State | OpenCV function replaced | Reported ratio (oxipix / OpenCV, below 1.0 is faster) | Guide today |
|---|---|---|---|---|
| `imgproc::contours` (`find_contours`, `Retrieval::{External,Tree}`, `approx_poly_dp`, `contour_area`, `bounding_rect`) | merged, PR #14 | `findContours`, `approxPolyDP` | findContours 0.53x to 1.6x, approxPolyDP 0.42x to 0.73x (1080p and A4) | `tutorial_find_contours` is `partial` and uses `vectorize::trace_moore_neighbor_contours`; perf row `find_contours` edited in this worktree |
| `imgproc::clahe` (`clahe(&GrayImage, clip, tiles)`) | merged, PR #15 | `createCLAHE(...).apply` | 0.74x to 0.85x | no tutorial, no benchmark row |
| `imgproc::sharpen` (`unsharp_mask`, `laplacian_sharpen`) | open, PR #16 | `GaussianBlur` + `addWeighted`; `filter2D` with a sharpen kernel | 0.45x to 0.60x; 0.47x to 0.64x | no tutorial |
| `imgproc::phase` (`phase_correlate`) | in PR #20 | `phaseCorrelate` | 1.7x to 2x slower (52 ms vs 20 to 30 ms, 1080p, FFT-bound) | none |
| `imgproc::components` (`connected_components_with_stats`) | open, PR #17 | `connectedComponentsWithStats` | page-like 0.08x to 0.48x; noise with 8 threads of OpenCV 1.04x to 2.78x (slower) | none |
| `imgproc::hash` (`phash`, `dhash`, `hamming_distance`) | open, PR #18 | `img_hash::PHash` (no dHash in OpenCV) | pHash 0.29x to 0.33x; bit-identical to OpenCV on 96 of 96 pictures | none |
| `imgproc::undistort` (+ `gpu_undistort`) | open, PR #19 | `undistort` | 0.65x to 0.86x single thread, `parallel` 0.14x to 0.35x; GPU not measured | none |
| `mosaic::stitch_panorama`, `stitch_frames_feathered`; mosaic drops `oximedia-cv` | open, PR #20 | `Stitcher` (partly; FAST/BRIEF + RANSAC + blend, not the OpenCV pipeline) | unwarp RGBA 22 ms vs 13 to 15 ms (1.5x to 1.7x slower); no OpenCV figure for stitching | `tutorial_stitcher` coverage unchecked; `catalog/crates.yaml` note still says "mosaic stitching" |
| `gpu_laplacian_sharpen` | open, PR #21 | `filter2D` sharpen | no timing yet | none |

## Edits already made in the worktree (merged kernels only)

- `catalog/perf_queue.yaml`, `find_contours`: status `researched` to `fix-proposed`, fix_target now names oxipix PR #14 and quotes its ratios. Generated files (`PERF_QUEUE.md`, `catalog/perf_queue.json`, `website/docs/perf-queue.md`) regenerated. `benchmarks.json` is untouched, so the row still shows the released 0.1.0 number (1.66x).
- `catalog/crates.yaml`: oxipix note lists contours and CLAHE as on git main, unreleased.

## Not done, because it needs a release or a measurement

- A guide measurement of contours and CLAHE: needs `comparisons/opencv` cases and an oxipix release (or a git dependency, which the snippets crate and `deny` policy do not allow today). Then update `oxipix_next_source`, the `find_contours` row, and set the queue status by the new ratio. The reported findContours ratio straddles 1.0, so the 5% rule needs the guide's own run.
- CLAHE: no OpenCV tutorial exists for it. Options: add a section to `tutorial_histogram_equalization` (already `covered`, alternatives image/imageproc/oximedia-cv/opencv) with an `oxipix` alternative snippet `oxipix/clahe`, plus a `clahe` row in `comparisons/opencv`. Do this after the release.
- Perf queue rows (new, only if a guide measurement shows a gap above 5 percent and noise): none proposed now. Phase correlation and unwarp are the known slower-than-OpenCV cases (1.5x to 2x); add rows when measured.
- `tutorial_find_contours` coverage reason says "no retrieval modes": once released, add an oxipix alternative using `Retrieval::Tree` and reword the reason. Not edited, because the existing alternative snippet `oxipix/contours` still uses the 0.1.0 API.
- Hash, components, sharpen, undistort, stitcher: draft coverage entries after merge and release. The OpenCV tutorials they map to: `tutorial_stitcher` (Stitcher), `tutorial_sharpening`-type content is in `tutorial_mat_mask_operations` (filter2D sharpen) and `tutorial_adding_images` (addWeighted); components, undistort, phaseCorrelate, pHash have no tutorial in `catalog/opencv-5.1.yaml`, so they belong under a function-level section or `crates.yaml` notes rather than coverage.

## Proposed RUSTCVGUID tickets

1. Bump snippets to the oxipix release that has contours and CLAHE; re-measure `find_contours`, add `clahe` case.
2. CLAHE alternative in `tutorial_histogram_equalization`.
3. Contours with hierarchy: oxipix alternative for `tutorial_find_contours`.
4. Sharpen and addWeighted/filter2D tutorials: oxipix `unsharp_mask`, `laplacian_sharpen` after #16 merges.
5. Stitcher page: oxipix `stitch_panorama` after #20, with the honest note that the pipeline differs from OpenCV's.
6. Function-level page for components, pHash/dHash, undistort, phaseCorrelate after #17 to #19 merge.
7. GPU one operation vs chain page: fill the numbers from OXI-111.
