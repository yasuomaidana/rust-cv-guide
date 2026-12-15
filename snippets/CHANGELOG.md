# Changelog

## Unreleased

- Shared helpers: `common::gradient`, `common::fnv1a`, `common::sample`, `common::describe`.
- Examples expose parameterised functions that the `live/` crate runs in the browser; output pictures are no longer committed.
- [RUSTCVGUID-184] `brief` module: shared BRIEF sampling and FAST non-max suppression; imageproc canny snippet no longer blurs twice; Hough snippets take a suppression radius.
- [RUSTCVGUID-191] The alternative solutions use `oxipix` 0.2.0 `imgproc` kernels (examples `oxipix_*`). `oxipix_pyramids` goes down and back up with `pyr_up`. New `oxipix_features` group: `oxipix_fast` (`fast`, `fast9`, `suppress_non_max`, `strongest`) and `oxipix_brief_match` (`fast`, `brief`, `match_nearest`, with the shared `brief::pairs`); no ORB example until OXI-143. `oxipix_homography` uses `warp::homography` + `warp::warp_perspective` onto the same page as the `imageproc` version (mean difference 0.089 instead of 3.52 with `mosaic::unwarp_quad_rgba`), so the `mosaic` feature is no longer enabled.
- [RUSTCVGUID-189] `opencv_*` example groups (native only, compiled by `snippets-opencv`).
