## Goal

Describe detected keypoints with 256-bit binary descriptors and match them between two views, as OpenCV's `DescriptorExtractor` and `BFMatcher(NORM_HAMMING)` do. The pipeline runs on diverse photographs: FAST-9 corners with 3×3 non-maximum suppression, the same 256-test BRIEF over a 31×31 patch, and Hamming matching, with `imageproc`'s `corners_fast9` and `brief`, and with `oxipix`'s `fast`, `brief` and `match_nearest`.

:::note ORB in oxipix
`oxipix` 0.2.1 adds ORB: `orb_detect_and_compute` returns the keypoints and descriptors of `cv::ORB::detectAndCompute`, byte for byte (checked against OpenCV 5.1.0 on the same pixels). Its tests turn with each keypoint's angle, so its matches survive a turn of the picture, where FAST + BRIEF loses them all (see the turned view below).
:::

## Theory

A binary descriptor turns a patch around each keypoint into 256 bits by comparing pairs of pixel intensities: bit `i` is `1` if the first sample is darker than the second. Two patches match when their bit strings are close in **Hamming distance** (number of differing bits, computed in one CPU instruction with `popcnt`).

- **31×31 BRIEF**: 256 pairs of 5×5 box means (computed with an integral image) inside a 31×31 window around each FAST-9 corner. `imageproc` ships this as `brief`.
- **FAST-9 with non-max suppression**: `imageproc::corners::corners_fast9` reports every pixel that passes the test, so adjacent hits are thinned to the strongest of their 3×3 neighbourhood (as OpenCV's `FastFeatureDetector` does) before the strongest `max` are kept.
- **Rotation and scale**: the FAST + BRIEF pipeline does not estimate keypoint orientation or build multi-scale pyramids, so matching succeeds on translated or mildly relit views (`shift = (12, 7)`) and fails when the object is rotated, scaled, or perspective-warped (`box.png` in `box_in_scene.png`).
- **ORB** (oriented FAST and rotated BRIEF) gives each keypoint the angle of its intensity centroid and turns the 256 test pairs by that angle before comparing, and detects on an 8-level pyramid, so a turned or resized view gives the same bits at the same place.

## Code

{{snippet}}

## Explanation

1. `fixed_pairs()` converts the shared deterministic 256-pair sampling pattern (`brief::pairs`) inside a 31×31 patch, so descriptor comparison is reproducible across runs and WebAssembly.
2. `extract_brief` thins FAST-9 corners with non-max suppression, keeps those at least 17 pixels inside the image borders (required by `imageproc::binary_descriptors::brief::brief`), keeps the `max` strongest by score, and computes 256-bit descriptors.
3. `match_two` pairs each descriptor in the first view with its closest Hamming match in the second view within `max_dist`, then uses `consensus_matches` to find the translation `(dx, dy)` most pairs agree on (green lines = consensus inliers, red = outliers).
4. The `oxipix` version keeps the strongest FAST-9 corners from `fast(input, threshold, true)` that fit the patch (`strongest`), computes `brief(input, &points, &pairs())` with the same 256 test pairs and 5×5 box means as `cvg_snippets::brief::bits`, and pairs them with `match_nearest(&query, &train, max_dist)`. Note two subtle differences from `imageproc`: `oxipix` uses OpenCV's strict `>` 3×3 non-maximum suppression (while the pure-Rust helper breaks equal-score plateaus by keeping one corner), and `imageproc 0.27.0`'s `brief` shifts out bits 0 and 128 when packing each `u128`.
5. The `oxipix` ORB version calls `orb_detect_and_compute(input, &OrbParams { n_features: max, fast_threshold: threshold, ..OrbParams::default() })` and pairs the descriptors with the same `match_nearest`.
6. Across multiple scenes under a `(12, 7)` shift, the pipeline gets `220/221` inliers on `building.jpg`, `248/248` on `astronaut.png`, `233/233` on `chelsea.png` and `242/246` on `coins.png`. It also recovers `(12, 7)` on `coffee.png`, `invoice.png` (repetitive text) and under a `+20` brightness shift. It fails to form a rigid-translation consensus on rotated/scaled `box.png` vs `box_in_scene.png` and perspective-warped `invoice.png` vs `invoice_photo.png`.

## Result

### Shifted views across scenes

Both sides support both pipelines and can be switched independently or synced. However, their `ORB` options do very different amounts of work: `image + imageproc` runs a lightweight single-scale `oriented_fast` (no pyramid, no 3×3 non-maximum suppression, no Harris ranking, no Gaussian blur), while `oxipix` runs OpenCV's full 8-level pyramid `cv::ORB` (7×7 Sobel Harris ranking, 7×7 `f32` Gaussian blur, and 512-point rotated pattern). Coarse-octave `oxipix` ORB keypoints sit on up to a 3.6 px grid, so more genuine matches fall outside the 2 px shift-consensus tolerance and appear red.

<LiveExample fn="match_features" label="image + imageproc" alt={{fn: "match_features_oxipix", label: "oxipix"}} readout={{fn: "match_features_readout", label: "image + imageproc summary"}} altReadout={{fn: "match_features_readout_oxipix", label: "oxipix summary"}} sample="building.jpg" samples={[{file: "building.jpg", label: "Building"}, {file: "astronaut.png", label: "Astronaut"}, {file: "chelsea.png", label: "Cat (chelsea)"}, {file: "coffee.png", label: "Coffee"}, {file: "coins.png", label: "Coins"}, {file: "invoice.png", label: "Invoice"}]} defaultSynced={true} params={[{name: "algo", label: "Pipeline", options: ["FAST + BRIEF", "Oriented FAST + rotated BRIEF (single-scale)"], value: 0}, {name: "dx", label: "Shift X (pixels)", min: 0, max: 40, step: 1, value: 12}, {name: "dy", label: "Shift Y (pixels)", min: 0, max: 40, step: 1, value: 7}, {name: "max_dist", label: "Max Hamming distance", min: 8, max: 64, step: 2, value: 32}]} altParams={[{name: "algo", label: "Pipeline", options: ["FAST + BRIEF", "ORB (8-level cv::ORB)"], value: 0}, {name: "dx", label: "Shift X (pixels)", min: 0, max: 40, step: 1, value: 12}, {name: "dy", label: "Shift Y (pixels)", min: 0, max: 40, step: 1, value: 7}, {name: "max_dist", label: "Max Hamming distance", min: 8, max: 64, step: 2, value: 32}]} />

For the four sample images and default settings (`threshold = 20`, `max = 250`, `max_dist = 32`, shift `(12, 7)`), the code prints the numbers below, and a test asserts this exact text:

```text
building: shift=(12, 7) inliers=220/221
astronaut: shift=(12, 7) inliers=248/248
chelsea: shift=(12, 7) inliers=233/233
coins: shift=(12, 7) inliers=242/246
```

The `oxipix` version keeps a slightly different set of corners (OpenCV's FAST response decides which are strongest) and prints:

```text
building: shift=(12, 7) inliers=220/221
astronaut: shift=(12, 7) inliers=248/248
chelsea: shift=(12, 7) inliers=234/234
coins: shift=(12, 7) inliers=240/245
```

The `oxipix` ORB version matches every view too, with fewer inliers within the 2-pixel tolerance: keypoints of the smaller pyramid levels sit on a coarser grid (up to 3.6 px per step on the 8th level). Against copies turned by 30 degrees, it keeps most matches where the turn puts them (within 4 pixels):

```text
building: shift=(12, 7) inliers=132/210
astronaut: shift=(12, 7) inliers=142/211
chelsea: shift=(12, 7) inliers=133/190
coins: shift=(12, 7) inliers=105/190
building: turned 30 degrees, correct=106/140
astronaut: turned 30 degrees, correct=122/132
chelsea: turned 30 degrees, correct=102/103
coins: turned 30 degrees, correct=112/117
```

### Turned view: rotation-invariant matching (switch either side to FAST + BRIEF to compare)

<LiveExample fn="match_turned" label="image + imageproc" alt={{fn: "match_turned_oxipix", label: "oxipix"}} readout={{fn: "match_turned_readout", label: "image + imageproc summary"}} altReadout={{fn: "match_turned_readout_oxipix", label: "oxipix summary"}} sample="chelsea.png" samples={[{file: "building.jpg", label: "Building"}, {file: "astronaut.png", label: "Astronaut"}, {file: "chelsea.png", label: "Cat (chelsea)"}, {file: "coins.png", label: "Coins"}]} defaultSynced={true} params={[{name: "algo", label: "Pipeline", options: ["FAST + BRIEF", "Oriented FAST + rotated BRIEF (single-scale)"], value: 1}, {name: "degrees", label: "Turn (degrees)", min: 0, max: 180, step: 5, value: 30}, {name: "max_dist", label: "Max Hamming distance", min: 8, max: 64, step: 2, value: 32}]} altParams={[{name: "algo", label: "Pipeline", options: ["FAST + BRIEF", "ORB (8-level cv::ORB)"], value: 1}, {name: "degrees", label: "Turn (degrees)", min: 0, max: 180, step: 5, value: 30}, {name: "max_dist", label: "Max Hamming distance", min: 8, max: 64, step: 2, value: 32}]} />

The second picture is the first turned about its centre. A green line joins two points where the turn sends the first one (within 4 pixels), a red line is a wrong match. Both sides start **synced** on their rotation-invariant pipelines at 30 degrees (`image + imageproc` runs single-scale oriented FAST + rotated BRIEF; `oxipix` runs full 8-level `cv::ORB`). Switch **Pipeline** to **FAST + BRIEF** (or untick **Sync parameters** to compare independently) to see plain BRIEF lose almost every match from 30 degrees on while rotation-invariant descriptors hold up at every angle.

### Planar scene with rotation and scale (`box.png` in `box_in_scene.png`)

<LiveExample fn="match_pair" label="image + imageproc" alt={{fn: "match_pair_oxipix", label: "oxipix"}} sample="box.png" second="box_in_scene.png" defaultSynced={true} params={[{name: "algo", label: "Pipeline", options: ["FAST + BRIEF", "Oriented FAST + rotated BRIEF (single-scale)"], value: 0}, {name: "max_dist", label: "Max Hamming distance", min: 8, max: 64, step: 2, value: 32}]} altParams={[{name: "algo", label: "Pipeline", options: ["FAST + BRIEF", "ORB (8-level cv::ORB)"], value: 0}, {name: "max_dist", label: "Max Hamming distance", min: 8, max: 64, step: 2, value: 32}]} />

Because `box.png` is rotated and scaled inside `box_in_scene.png`, non-invariant binary descriptors cannot agree on the true correspondence (mostly red outlier lines). In addition, this demo colours matches using pure 2D translation consensus `(dx, dy)` rather than a homography, so even valid rotated and scaled ORB matches appear red when they do not share one shift. OpenCV's `ORB`/`SIFT` avoids descriptor failure with orientation assignment and scale-space pyramids; the turned view above shows `oxipix` ORB doing so against the known rotation.

## OpenCV to Rust

| OpenCV 5.1 | Rust |
|---|---|
| `cv::FastFeatureDetector::create(t, true)` | `imageproc::corners::corners_fast9` + non-max suppression, or `oxipix::imgproc::features::fast` |
| `cv::xfeatures2d::BriefDescriptorExtractor::compute` | `imageproc::binary_descriptors::brief::brief`, or `oxipix::imgproc::features::brief` |
| `cv::BFMatcher(NORM_HAMMING).match(..)` | `imageproc::binary_descriptors::match_binary_descriptors` or a Hamming loop, or `oxipix::imgproc::features::match_nearest` |
| `cv::ORB::create(n)->detectAndCompute(..)` | `oxipix::imgproc::orb::orb_detect_and_compute` (the same keypoints and descriptor bytes) |
| `cv::drawMatches` | `vis::draw_matches` |
