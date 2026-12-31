# Changelog

## Unreleased

- [RUSTCVGUID-204] Pin `oxipix` to GitHub HEAD `af9ca68` with `fft` enabled.
- [RUSTCVGUID-206] Add `adaptive_threshold` to `imgproc_color/threshold`, `oxipix_imgproc/threshold`, and `opencv_color/threshold`; update `oxipix_contours` (`OXI-212` strict parity) and `oxipix_hough_lines` (`OXI-219`) test expectations.
- [RUSTCVGUID-207] Add rotated BRIEF (`brief::rotated_bits`, `brief::hamming`) and `match_two_orb` in `features/brief_match`.
- [RUSTCVGUID-208] Add `oxipix_imgproc/template_matching` example and parity tests.
- Shared helpers: `common::gradient`, `common::fnv1a`, `common::sample`, `common::describe`.
- Examples expose parameterised functions that the `live/` crate runs in the browser; output pictures are no longer committed.
- [RUSTCVGUID-184] `brief` module: shared BRIEF sampling and FAST non-max suppression; imageproc canny snippet no longer blurs twice; Hough snippets take a suppression radius.
- [RUSTCVGUID-191] The alternative solutions use `oxipix` 0.2.0 `imgproc` kernels (examples `oxipix_*`). `oxipix_pyramids` goes down and back up with `pyr_up`. New `oxipix_features` group: `oxipix_fast` (`fast`, `fast9`, `suppress_non_max`, `strongest`) and `oxipix_brief_match` (`fast`, `brief`, `match_nearest`, with the shared `brief::pairs`); no ORB example until OXI-143. `oxipix_homography` uses `warp::homography` + `warp::warp_perspective` onto the same page as the `imageproc` version (mean difference 0.089 instead of 3.52 with `mosaic::unwarp_quad_rgba`), so the `mosaic` feature is no longer enabled.
- [RUSTCVGUID-189] `opencv_*` example groups (native only, compiled by `snippets-opencv`).
- [RUSTCVGUID-198] `oxipix` 0.2.1. New examples `oxipix_orb` (`orb::orb_detect`) and `oxipix_orb_match` (`orb::orb_detect_and_compute` + `match_nearest`), with tests that the keypoints are oriented and sized by their level, that the count is the feature cap OpenCV keeps, and that ORB matches survive a turn of 30 and 90 degrees where FAST + BRIEF has none. New `rotate` module (`rotated_view`, `rotate_point`, `match_turned`, `turn_report`); `vis::Matcher` and `vis::MATCH_SAMPLES` are shared by `match_report` and `turn_report`.
