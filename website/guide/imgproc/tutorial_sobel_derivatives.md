
## Goal

Compute the horizontal and vertical Sobel derivatives of a photograph and combine them into one gradient picture, the
`cv::Sobel` recipe of the OpenCV tutorial. Both `imageproc` and `oxipix` implement it side by side.

## Theory

The Sobel operator approximates the intensity derivative with a 3×3 kernel that differentiates in one direction and
smooths in the other. The x kernel responds to vertical edges and the y kernel to horizontal ones. The gradient
magnitude is `√(Gx² + Gy²)`, and the tutorial approximates it by blending the absolute values of both derivatives.

## Code

{{snippet}}

## Explanation

1. `horizontal_sobel` / `vertical_sobel` (`imageproc`) and `gradient::sobel_x` / `sobel_y` (`oxipix`) return signed 16-bit images, because derivatives can be negative.
2. `to_u8` (`imageproc` version) and `gradient::scale_abs` (`oxipix`) take the absolute value and saturate at 255, matching `cv::convertScaleAbs`.
3. Both versions expose the same two ways to combine `Gx` and `Gy`: the **Euclidean magnitude** `√(Gx² + Gy²)` computed from the signed 16-bit derivatives (full contrast up to 255), and the OpenCV tutorial's **50/50 blend** `0.5 · |Gx| + 0.5 · |Gy|` (`addWeighted` on already-clamped 8-bit derivatives, which looks softer and caps axis-aligned edges at 128).

## Result

<LiveExample fn="sobel_gradient" label="image + imageproc" alt={{fn: "sobel_oxipix", label: "oxipix"}} sample="building.jpg" params={[{name: "kind", label: "Output", options: ["x derivative", "y derivative", "Euclidean magnitude √(Gx² + Gy²)", "OpenCV blend (0.5|Gx| + 0.5|Gy|)"], value: 2}]} />

Move the controls, or use your own image: both implementations run in your browser as WebAssembly and now compute the same formula for every option. For the sample photo and the settings this page starts with, both crates print the numbers below, and tests assert this exact text:

```text
grad_x(430,300) = 22
grad_y(430,300) = 196
magnitude(430,300) = 197
input(430,300) = 235
```

Switch **Output** to **OpenCV blend (0.5|Gx| + 0.5|Gy|)** to see the softer tutorial approximation: both crates output `109` at `(430, 300)` (half of `22 + 196`), capping pure horizontal or vertical edges at `128`.

This point lies on a horizontal ledge: the x derivative is small and the y derivative large, so the magnitude is dominated by `Gy`.

## OpenCV to Rust

| OpenCV 5.1 | Rust |
|---|---|
| `cv::Sobel(src, dst, CV_16S, 1, 0)` | `imageproc::gradients::horizontal_sobel` or `oxipix::imgproc::gradient::sobel_x` |
| `cv::Sobel(src, dst, CV_16S, 0, 1)` | `imageproc::gradients::vertical_sobel` or `oxipix::imgproc::gradient::sobel_y` |
| `cv::convertScaleAbs` | `to_u8` above, or `oxipix::imgproc::gradient::scale_abs` |
| `cv::magnitude` | `imageproc::gradients::sobel_gradients` |
| `cv::addWeighted` of both derivatives | `oxipix::imgproc::arith::add_weighted` |
