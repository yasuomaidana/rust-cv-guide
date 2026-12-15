## Goal

Find keypoints in a photograph: places that can be found again in another picture of the same scene. `imageproc`
detects **FAST-9** corners, keeping only the strongest corner of each 3×3 neighbourhood (non-max suppression), as
OpenCV does, and can add an orientation to each corner. `oxipix` detects the same FAST-9 corners as OpenCV's `cv::FAST`.

:::note oxipix has no ORB yet
`oxipix` 0.2.0 has FAST-9 but no ORB: no keypoint orientation and no scale pyramid (`OXI-143`). Its **Descriptor-ready** keypoints are FAST-9 corners kept far enough from the border for BRIEF, without an orientation.
:::

## Theory

A good keypoint is distinctive and repeatable. **FAST-9** looks at 16 pixels on a circle around each pixel and calls it
a corner when 9 consecutive ring pixels are all brighter or all darker than the centre by a threshold; it is very fast and
gives many corners. **Descriptor-ready** keypoints stay far enough from the border for a 31×31 BRIEF patch, so two views can
be matched by Hamming distance (see [Feature Description](./tutorial_feature_description)). `imageproc` can also add an
orientation to each corner (`oriented_fast`).

## Code

- **FAST-9**: `imageproc::corners::corners_fast9`, thinned by the guide's `suppress_non_max`.
- **Descriptor-ready**: `imageproc::corners::oriented_fast`, kept far enough from the border for the BRIEF patch.
- **oxipix**: `oxipix::imgproc::features::fast(image, threshold, true)` (non-max suppression included) and `strongest(corners, max)`; `fast9` and `suppress_non_max` do the same in two steps.

{{snippet}}

## Explanation

1. Selecting **FAST-9** runs `corners_fast9` with non-max suppression and keeps the `max` strongest corners.
2. Selecting **Descriptor-ready** runs `oriented_fast` (FAST-9 with intensity-centroid orientation).
3. In `oxipix`, `fast` returns what `cv::FAST(TYPE_9_16)` returns: the same corners, OpenCV's response as the score, and the same non-max suppression (a corner is kept when its score is strictly above all eight neighbours). The `imageproc` score is a different measure, so `oxipix` keeps a slightly different set: 3928 corners after suppression on the building photo against 4190.
4. Describing these keypoints with a 256-bit BRIEF and matching them between two views is the [Feature Description](./tutorial_feature_description) tutorial.

## Result

<LiveExample fn="features_detect" label="image + imageproc" alt={{fn: "features_detect_oxipix", label: "oxipix (FAST-9, no orientation)"}} sample="building.jpg" samples={[{file: "building.jpg", label: "Building"}, {file: "astronaut.png", label: "Astronaut"}, {file: "chelsea.png", label: "Cat (chelsea)"}, {file: "coffee.png", label: "Coffee"}, {file: "coins.png", label: "Coins"}, {file: "invoice.png", label: "Invoice"}, {file: "box_in_scene.png", label: "Box in scene"}]} params={[{name: "algo", label: "Algorithm", options: ["FAST-9", "Descriptor-ready (oriented FAST)"], value: 0}, {name: "threshold", label: "Threshold", min: 5, max: 80, step: 1, value: 20}, {name: "max", label: "Keypoints kept", min: 20, max: 1000, step: 10, value: 300}]} />

Switch between **Sample image** choices to compare how FAST-9 corners and descriptor-ready keypoints behave across architectural, portrait, fur, coin, and text scenes. To see descriptor matching between two views across these images, see [Feature Description](./tutorial_feature_description). Move the controls, or use your own image: the code runs in your browser as WebAssembly. For the sample photo and the settings this page starts with, the code prints the numbers below, and a test asserts this exact text:

```text
corners = 4190
kept = 300
orb_kept = 300
```

The `oxipix` version prints:

```text
raw = 19164
corners = 3928
kept = 300
descriptor_ready = 300
```

## OpenCV to Rust

| OpenCV 5.1 | Rust |
|---|---|
| `cv::FAST(img, keypoints, threshold, true)` | `imageproc::corners::corners_fast9` + non-max suppression, or `oxipix::imgproc::features::fast(img, threshold, true)` |
| `cv::KeyPointsFilter::retainBest(kp, n)` | sort by score and truncate, or `oxipix::imgproc::features::strongest` |
| `cv::ORB::create(n)->detect(..)` | `imageproc::corners::oriented_fast`; not in `oxipix` 0.2.0 (`OXI-143`) |
| `cv::BFMatcher(NORM_HAMMING).match(..)` | `imageproc::binary_descriptors::match_binary_descriptors` |
| `cv::drawKeypoints` | `common::draw_points`, a few lines |
