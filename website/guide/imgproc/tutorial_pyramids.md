## Goal

Build an image pyramid: shrink a picture by half again and again with `pyrDown`, and enlarge it with `pyrUp`, as in the OpenCV
tutorial. Both `image` + `imageproc` and `oxipix` are shown side by side for the way down.

:::note oxipix is still working on it
`oxipix` has `pyrDown` but no `pyrUp` yet; its team is still working on it (`OXI-142`). The `oxipix` tab and the second live picture only go down.
:::

## Theory

A pyramid keeps several resolutions of one picture. Going down, each level is the previous one blurred/averaged and thinned to
half the resolution (`div_ceil(2)`). Going up doubles each side by bilinear interpolation, so down then up gives a smooth
approximation of the original rather than recovering lost high-frequency detail.

## Code

{{snippet}}

## Explanation

1. In `imageproc`, `separable_filter_equal(input, &BINOMIAL)` blurs with `[1, 4, 6, 4, 1] / 16` before subsampling every second pixel, and `imageops::resize(..., FilterType::Triangle)` doubles each side.
2. `oxipix::imgproc::pyramid::pyr_down` blurs with the same binomial kernel in integers, repeats the nearest edge pixel outside the picture and keeps every second row and column (sides rounded up).
3. Because each side is rounded up on the way down, down three times and up three times gives 456 × 304 for a 451 × 300 photo. The live example crops the result to the input's size. With **Down then back up** selected, the `oxipix` picture still shows the way down only.

## Result

<LiveExample fn="pyramid" label="image + imageproc" alt={{fn: "pyramid_oxipix", label: "oxipix (down only)"}} sample="chelsea.png" params={[{name: "levels", label: "Levels", min: 1, max: 4, step: 1, value: 2}, {name: "back", label: "Result", options: ["Down only (smaller, top left)", "Down then back up (blurred)"], value: 0}]} />

Move the controls, or use your own image: both implementations run in your browser as WebAssembly. For the sample photo and the
settings this page starts with, the `imageproc` code prints the numbers below, and a test asserts this exact text:

```text
input(50,30) = [110, 71, 42]
down1(50,30) = [133, 96, 65]
down2(50,30) = [82, 54, 16]
down3(50,30) = [140, 117, 108]
up3(50,30) = [120, 80, 52]
sizes = 451x300, 226x150, 113x75, 57x38, 456x304
```

`oxipix` prints `[134, 97, 66]`, `[84, 55, 17]` and `[143, 120, 111]` for the three levels down, with the same first three sizes and `57x38`.

(The figures at (50, 30) are different places of the scene at each size, which is why the numbers differ.)

## OpenCV to Rust

| OpenCV 5.1 | Rust |
|---|---|
| `cv::pyrDown(src, dst)` | `separable_filter_equal` + subsample (`imageproc`), or `oxipix::imgproc::pyramid::pyr_down` |
| `cv::pyrUp(src, dst)` | `imageops::resize(.., FilterType::Triangle)`; not in `oxipix` yet (`OXI-142`) |
