# Changelog

## Unreleased

- [RUSTCVGUID-191] The alternative implementations are computed by `oxipix`: their exports end in `_oxipix` (`quality_oxipix` for the readout), `pyramid_oxipix` takes the same `back` argument as `pyramid` (oxipix 0.2.0 `pyr_up`), and the ORB alternatives are gone until OXI-143. New feature alternatives `features_detect_oxipix`, `match_features_oxipix`, `match_pair_oxipix` and `match_features_readout_oxipix` (FAST-9 + BRIEF, no orientation); both readouts share `match_readout`.

## 0.1.0

- Browser entry points for the eight examples: blend, contrast and brightness, smoothing, thresholding, Canny, morphology, histogram equalisation, Sobel.
