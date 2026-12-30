# Changelog

## Unreleased

- [RUSTCVGUID-204] Pin `oxipix` to GitHub HEAD `af9ca68` with `fft` enabled (verified on `wasm32-unknown-unknown`).
- [RUSTCVGUID-206] Add adaptive mean thresholding (`kind == 6`) to `binarize` and `binarize_oxipix`.
- [RUSTCVGUID-207] Add `algo: u32` pipeline selector to all feature-matching exports in `features.rs` and `oxipix.rs`.
- [RUSTCVGUID-208] Add `template_track.rs` exporting `TemplateTrackResult` and `track_template_frame` (backed by `oxipix_imgproc/template_matching` FFT and `imageproc`).
- [RUSTCVGUID-191] The alternative implementations are computed by `oxipix`: their exports end in `_oxipix` (`quality_oxipix` for the readout), `pyramid_oxipix` takes the same `back` argument as `pyramid` (oxipix 0.2.0 `pyr_up`), and the ORB alternatives are gone until OXI-143. New feature alternatives `features_detect_oxipix`, `match_features_oxipix`, `match_pair_oxipix` and `match_features_readout_oxipix` (FAST-9 + BRIEF, no orientation); both readouts share `match_readout`.
- [RUSTCVGUID-198] `oxipix` 0.2.1. `features_detect_oxipix` with `algo` 1 shows ORB keypoints (`orb::points`); new `match_turned` / `match_turned_readout` (FAST + BRIEF) and `match_turned_oxipix` / `match_turned_readout_oxipix` (ORB) match a picture with its turned copy through the shared `matched_turned` and `turn_readout`; `Matcher` comes from `cvg_snippets::vis`.

## 0.1.0

- Browser entry points for the eight examples: blend, contrast and brightness, smoothing, thresholding, Canny, morphology, histogram equalisation, Sobel.
