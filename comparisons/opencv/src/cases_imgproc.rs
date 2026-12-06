//! Benchmark specs for imgproc filter, edge, Hough, and geometry tutorials.

use crate::spec::{Assets, BenchSpec};
use crate::{
    bench_spec, canny, filter2d, hough_lines, laplace, op_closures, pyramids, smoothing, sobel,
    template_matching, warp_affine,
};
use imageproc::template_matching::MatchTemplateMethod;

/// Builds benchmark specifications for smoothing, edges, Hough, and geometry tutorials.
pub fn collect(a: &Assets) -> Vec<BenchSpec<'_>> {
    vec![
        bench_spec!(
            "smoothing_box",
            "tutorial_gausian_median_blur_bilateral_filter",
            "imgproc",
            "Box blur (5x5, r=2)",
            "451x300 RGB",
            20,
            None,
            op_closures!(smoothing::box_blur(&a.chelsea, 2))
        ),
        bench_spec!(
            "smoothing_gaussian",
            "tutorial_gausian_median_blur_bilateral_filter",
            "imgproc",
            "Gaussian blur (sigma=1.1)",
            "451x300 RGB",
            15,
            None,
            op_closures!(smoothing::gaussian(&a.chelsea, 1.1))
        ),
        bench_spec!(
            "smoothing_median",
            "tutorial_gausian_median_blur_bilateral_filter",
            "imgproc",
            "Median filter (5x5, r=2)",
            "451x300 RGB",
            10,
            Some("OXI-93"),
            op_closures!(smoothing::median(&a.chelsea, 2))
        ),
        bench_spec!(
            "smoothing_bilateral",
            "tutorial_gausian_median_blur_bilateral_filter",
            "imgproc",
            "Bilateral filter (d=5, r=2, sc=30)",
            "451x300 RGB",
            10,
            Some("OXI-93"),
            op_closures!(smoothing::bilateral(&a.chelsea, 2, 30.0))
        ),
        bench_spec!(
            "filter_2d",
            "tutorial_filter_2d",
            "imgproc",
            "2D convolution (5x5 box kernel)",
            "451x300 RGB",
            15,
            None,
            op_closures!(filter2d::filter_2d(&a.chelsea, filter2d::Preset::Box(5)))
        ),
        bench_spec!(
            "laplace",
            "tutorial_laplace_operator",
            "imgproc",
            "Gaussian blur + Laplacian edge",
            "640x480 grey",
            20,
            None,
            op_closures!(laplace::laplacian(&a.building, 1.0))
        ),
        bench_spec!(
            "sobel",
            "tutorial_sobel_derivatives",
            "imgproc",
            "Sobel X derivative",
            "640x480 grey",
            20,
            None,
            op_closures!(sobel::grad_x(&a.building))
        ),
        bench_spec!(
            "canny",
            "tutorial_canny_detector",
            "imgproc",
            "Gaussian blur + Canny (50/150)",
            "640x480 grey",
            15,
            None,
            op_closures!(canny::detect_edges(&a.building, 50.0, 150.0))
        ),
        bench_spec!(
            "hough_lines",
            "tutorial_hough_lines",
            "imgproc",
            "Canny + standard Hough lines",
            "640x480 grey",
            10,
            None,
            op_closures!(hough_lines::lines_with(&a.building, hough_lines::VOTES, 1))
        ),
        bench_spec!(
            "hough_circle",
            "tutorial_hough_circle",
            "imgproc",
            "Canny + circle Hough (r=15..40)",
            "384x303 grey",
            5,
            None,
            op_closures!()
        ),
        bench_spec!(
            "pyramids",
            "tutorial_pyramids",
            "imgproc",
            "3-level pyrDown",
            "451x300 RGB",
            20,
            None,
            op_closures!(pyramids::pyramid(&a.chelsea, 3, false))
        ),
        bench_spec!(
            "warp_affine",
            "tutorial_warp_affine",
            "imgproc",
            "Rotate 30 deg + scale 0.6",
            "512x512 RGB",
            20,
            None,
            op_closures!(warp_affine::rotate_scale(&a.astronaut, 30.0, 0.6))
        ),
        bench_spec!(
            "template_matching",
            "tutorial_template_matching",
            "imgproc",
            "Template match (TM_SQDIFF)",
            "451x300 vs 40x40 grey",
            10,
            Some("OXI-92"),
            op_closures!(template_matching::best_match(
                &a.chelsea_blur,
                &a.tmpl,
                MatchTemplateMethod::SumOfSquaredErrors
            ))
        ),
    ]
}
