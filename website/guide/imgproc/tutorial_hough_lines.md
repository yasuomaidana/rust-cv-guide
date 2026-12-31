## Goal

Find the straight lines in a photograph, as OpenCV's `HoughLines` does. Two crates do it, `imageproc` and `oxipix`, so the
page shows both and runs both on the same image. Each starts from its own crate's Canny edges with thresholds 50 and 150.

## Theory

Every edge pixel `(x, y)` votes for the lines that could pass through it. A line is written in normal form,
`x · cos θ + y · sin θ = ρ`, where `θ` is the direction of its normal and `ρ` its distance from the origin. Each pixel votes
for one `ρ` per angle `θ`; many pixels on the same line vote for the same `(ρ, θ)`, so peaks in the vote table are the
lines. A threshold on the number of votes decides which peaks count, and a neighbouring peak of a real line is not a new line.

## Code

{{snippet}}

## Explanation

1. `canny(input, 50.0, 150.0)` gives the edges, from `imageproc` in one version and from `oxipix` in the other.
2. `imageproc::hough::detect_lines` takes the edge image and `LineDetectionOptions`: the votes needed and a suppression radius (`8`, a `17×17` block), keeping only strict local maxima. Its angles are whole degrees `0°..=179°`.
3. `oxipix::imgproc::hough::hough_lines(&edges, votes)` follows `cv::HoughLines`: one pixel and one degree of resolution, keeping the cells with more than `votes` votes that are local maxima of their four neighbours, strongest first. For custom distance/angle steps or angle bounds, `oxipix::imgproc::hough::hough_lines_with(&edges, &LineParams { rho, theta, min_theta, max_theta, threshold })` accepts the full `cv::HoughLines` parameters.
4. The suppression is much narrower than `imageproc`'s `17×17` block and the edge maps differ, so the counts differ: near-duplicates of a strong line can survive in `oxipix` (as they do in OpenCV).
5. Tests check that both find a synthetic vertical edge at `(ρ = 50, θ = 0)`, that at vote thresholds `100`, `150` and `200` at least 60 % of the `imageproc` lines have an `oxipix` line within 10 pixels and 10 degrees, and that `oxipix` returns no line at `θ = π`.

## Result

<LiveExample fn="lines" label="image + imageproc" alt={{fn: "lines_oxipix", label: "oxipix"}} sample="building.jpg" samples={[{file: "building.jpg", label: "Building"}, {file: "invoice.png", label: "Invoice"}, {file: "invoice_photo.png", label: "Invoice photo"}]} params={[{name: "votes", label: "Votes needed", min: 60, max: 400, step: 10, value: 150}]} />

Move the control, switch samples, or use your own image: the code above runs in your browser as WebAssembly. For the sample photo and the
settings this page starts with, the `imageproc` code prints the number below, and a test asserts this exact text
(`oxipix` finds 22 lines):

```text
lines = 13
```

## OpenCV to Rust

| OpenCV 5.1 | Rust |
|---|---|
| `cv::Canny(src, edges, 50, 150)` | `imageproc::edges::canny`, or `oxipix::imgproc::canny::canny` |
| `cv::HoughLines(edges, lines, 1, CV_PI/180, votes)` | `imageproc::hough::detect_lines`, or `oxipix::imgproc::hough::hough_lines` |
| `cv::HoughLines(edges, lines, rho, theta, votes, 0, 0, min_theta, max_theta)` | `oxipix::imgproc::hough::hough_lines_with(&edges, &LineParams { rho, theta, min_theta, max_theta, threshold })` |
| `cv::line` over the polar lines | `common::draw_lines`, a few lines |
