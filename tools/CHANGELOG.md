# Changelog

## Unreleased

- [RUSTCVGUID-202] `choose::advise` returns `RustOnly` only at parity (Rust at most 1.05x of OpenCV); the 1.5x and 0.2 ms margins are gone.
- [RUSTCVGUID-200] A test keeps the code on the GPU chain page equal to the compiled file.
- [RUSTCVGUID-196] `check` fails on an implemented tutorial without an `opencv` alternative; pages with an `opencv` tab say under the live example why OpenCV does not run in the browser.
- [RUSTCVGUID-195] OpenCV is the reference: new `tier` module; benchmark tables show the `opencv` crate and a coloured `oxipix / OpenCV` column; the `faster_tier`, `slower_tier` and `gap_tier` fields replace the old thresholds; a `warning_note` is required from 3x of OpenCV (or a pure-Rust snippet 3x faster than `oxipix`); the queue summary has an `opencv` crate column.
- Per-section coverage files, guide bodies and `{{snippet}}` embedding, evidence rules in `check`.
- Catalog check and page generator.
- [RUSTCVGUID-184] `known_difference` in `catalog/perf_queue.yaml`; `cvg-tools check` fails on a benchmark row with `parity: mismatch` that has none (or no issue link); known differences are listed in `PERF_QUEUE.md`.
- [RUSTCVGUID-186] `root_cause` is required for queue items; `PERF_QUEUE.md` lists "Why it is slower, and the fix".
- [RUSTCVGUID-187] `oxipix_next_*` row fields, the `oxipix (imgproc)` backend in the queue ranking and an "oxipix imgproc" column in the summary table.
- [RUSTCVGUID-188] `sweep` module: renders the "Threads and picture size" page from the catalog `size_sweep`.
- [RUSTCVGUID-188] Sweep page: "oxipix, all threads" column and the best-Rust-on-any-threads gap.
- [RUSTCVGUID-189] `choose` module (recommendation page); native `opencv_*` examples are proven by `snippets-opencv` (manifest plus tests) instead of the live crate.
- [RUSTCVGUID-191] Row fields `oxipix_next_*` are now `oxipix_*`, the environment field is `oxipix_source`, and the queue, summary table and benchmark pages have one `oxipix` backend.
- [RUSTCVGUID-191] `environment.max_load_average` is rendered as a "Machine load" line on the benchmarks page and in `PERF_QUEUE.md`; at 10 or more it says the numbers are indicative only.
- [RUSTCVGUID-198] Coverage alternatives take an optional `label`, the title of their code tab; `check` fails when two alternatives of one tutorial would share a tab title.
