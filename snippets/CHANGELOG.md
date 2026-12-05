# Changelog

## Unreleased

- Shared helpers: `common::gradient`, `common::fnv1a`, `common::sample`, `common::describe`.
- Examples expose parameterised functions that the `live/` crate runs in the browser; output pictures are no longer committed.
- [RUSTCVGUID-184] `brief` module: shared BRIEF sampling and FAST non-max suppression; imageproc canny snippet no longer blurs twice; Hough snippets take a suppression radius.
- [RUSTCVGUID-191] The alternative solutions use `oxipix` `imgproc` kernels (examples `oxipix_*`). `oxipix` has no `pyrUp` yet (OXI-142), so its pyramids example only goes down; no ORB example until OXI-143.
- [RUSTCVGUID-189] `opencv_*` example groups (native only, compiled by `snippets-opencv`).
