## Goal

Find the circles in a photograph, here the coins of a museum photograph, as OpenCV's `HoughCircles` does. `imageproc` has a
Hough transform for lines but not for circles, so this page uses `oxipix`, which follows OpenCV's gradient method.

## Theory

The Hough transform lets every edge pixel vote for the shapes it could belong to. A circle has three parameters, a centre
`(x, y)` and a radius `r`. The gradient method uses the direction of the image gradient at each edge pixel: the centre of a
circle lies along that line, so the pixel votes only for points on it, at every distance in the radius range, in both
directions. Peaks of this two-dimensional vote table are the centres, and the radius of each centre is then the distance at
which most edge pixels lie.

## Code

`oxipix::imgproc::hough::hough_circles` takes the grey picture and does the edge detection itself.

{{snippet}}

## Explanation

1. `CircleParams` gives the radius range in whole pixels, the minimum distance between two centres (20 pixels), the high Canny threshold (150; the low one is half of it) and the number of votes needed.
2. `hough_circles(input, &params)` finds the Canny edges, takes gradient directions from a Gaussian-smoothed copy (`σ = 2`) and lets every edge pixel vote along its direction.
3. For each centre peak, strongest first and no two closer than the minimum distance, the radius is the one with the most edge pixels around it; a centre whose radius has fewer than `votes` edge pixels is dropped.
4. This is OpenCV's `HOUGH_GRADIENT` approach, not `HOUGH_GRADIENT_ALT`, and the settings do not map one to one onto `cv::HoughCircles`. The tests check it on a drawn disc: the circle is found within two pixels of its true centre and radius.

## Result

<LiveExample fn="circles_oxipix" label="oxipix" sample="coins.png" params={[{name: "min_radius", label: "Smallest radius", min: 8, max: 40, step: 1, value: 15}, {name: "max_radius", label: "Largest radius", min: 20, max: 60, step: 1, value: 40}, {name: "votes", label: "Votes needed", min: 15, max: 100, step: 1, value: 25}]} />

Move the controls, or use your own image: the code above runs in your browser as WebAssembly. For the sample photo and the
settings this page starts with, the code prints the numbers below, and a test asserts this exact text:

```text
circles = 24
```

## OpenCV to Rust

| OpenCV 5.1 | Rust |
|---|---|
| `cv::Canny` (inside `HoughCircles`) | `oxipix::imgproc::canny::canny` (called by `hough_circles`) |
| `cv::HoughCircles(gray, circles, HOUGH_GRADIENT, ..)` | `oxipix::imgproc::hough::hough_circles` |
| `cv::circle` (drawing) | `common::draw_circles`, a few lines |
