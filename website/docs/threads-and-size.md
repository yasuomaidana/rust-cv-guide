---
title: Threads and picture size
---

OpenCV runs on all the threads it finds by default, while the algorithm tables on the other benchmark pages pin it to one thread so that algorithms are compared, not core counts. This page puts the two side by side on small (640x480), medium (1920x1080) and big (3840x2160) pictures. `imageproc` is single-threaded; `oxipix` is shown on one thread and, with its `parallel` feature, on all threads. The last two columns say how far the best single-threaded Rust backend is from OpenCV on one thread, and how far the best Rust result on any number of threads is from OpenCV on all threads. For the GPU, see [Does the GPU help?](gpu.md).

- **OpenCV threads by default:** 8
- **OpenCV found an OpenCL device:** yes

| Operation | Picture | OpenCV, 1 thread | OpenCV, all threads | imageproc | oxipix, 1 thread | oxipix, all threads | Best 1-thread Rust vs OpenCV 1 thread | Best Rust vs OpenCV all threads |
|---|---|---|---|---|---|---|---|---|
| Gaussian blur (sigma=1.1, RGB) | small (640x480) | 1.93 ms | 1.27 ms (1.5x faster) | 15.64 ms | 0.72 ms | 0.74 ms | 0.4x | 0.6x |
| Gaussian blur (sigma=1.1, RGB) | medium (1920x1080) | 71.45 ms | 9.57 ms (7.5x faster) | 355.58 ms | 7.42 ms | 7.91 ms | 0.1x | 0.8x |
| Gaussian blur (sigma=1.1, RGB) | big (3840x2160) | 150.96 ms | 22.82 ms (6.6x faster) | 638.18 ms | 19.27 ms | 9.98 ms | 0.1x | 0.4x |
| Sobel x (grey) | small (640x480) | 0.29 ms | 0.28 ms (1.0x faster) | 6.01 ms | 0.08 ms | 0.08 ms | 0.3x | 0.3x |
| Sobel x (grey) | medium (1920x1080) | 4.99 ms | 14.18 ms (0.4x faster) | 173.02 ms | 0.53 ms | 0.56 ms | 0.1x | 0.0x |
| Sobel x (grey) | big (3840x2160) | 7.89 ms | 25.72 ms (0.3x faster) | 280.11 ms | 3.08 ms | 2.78 ms | 0.4x | 0.1x |
| Canny 50/150 (grey) | small (640x480) | 11.26 ms | 5.69 ms (2.0x faster) | 33.08 ms | 1.58 ms | 1.67 ms | 0.1x | 0.3x |
| Canny 50/150 (grey) | medium (1920x1080) | 157.73 ms | 29.97 ms (5.3x faster) | 704.25 ms | 26.81 ms | 3.70 ms | 0.2x | 0.1x |
| Canny 50/150 (grey) | big (3840x2160) | 161.94 ms | 60.57 ms (2.7x faster) | 1135.36 ms | 29.97 ms | 39.07 ms | 0.2x | 0.5x |
| Median 5x5 (RGB) | small (640x480) | 2.94 ms | 3.29 ms (0.9x faster) | 160.66 ms | 1.06 ms | 0.55 ms | 0.4x | 0.2x |
| Median 5x5 (RGB) | medium (1920x1080) | 94.39 ms | 25.35 ms (3.7x faster) | 1954.69 ms | 6.68 ms | 3.76 ms | 0.1x | 0.1x |
| Median 5x5 (RGB) | big (3840x2160) | 273.29 ms | 35.95 ms (7.6x faster) | 6360.34 ms | 31.21 ms | 15.35 ms | 0.1x | 0.4x |
| Erode 5x5 (grey) | small (640x480) | 0.08 ms | 0.08 ms (1.0x faster) | 0.55 ms | 0.06 ms | 0.07 ms | 0.8x | 0.8x |
| Erode 5x5 (grey) | medium (1920x1080) | 0.47 ms | 0.48 ms (1.0x faster) | 5.18 ms | 0.40 ms | 0.64 ms | 0.9x | 0.8x |
| Erode 5x5 (grey) | big (3840x2160) | 1.88 ms | 2.35 ms (0.8x faster) | 13.88 ms | 1.99 ms | 1.47 ms | 1.1x | 0.6x |
| Bilateral r=2 (RGB) | small (640x480) | 16.48 ms | 17.43 ms (0.9x faster) | 92.53 ms | 5.70 ms | 6.21 ms | 0.3x | 0.3x |
| Bilateral r=2 (RGB) | medium (1920x1080) | 148.76 ms | 20.79 ms (7.2x faster) | 2117.14 ms | 157.92 ms | 45.75 ms | 1.1x | 2.2x |
| Bilateral r=2 (RGB) | big (3840x2160) | 1178.34 ms | 183.69 ms (6.4x faster) | 4943.52 ms | 167.44 ms | 82.75 ms | 0.1x | 0.5x |
| Rotate 30 deg, scale 0.6 (RGB) | small (640x480) | 0.87 ms | 1.07 ms (0.8x faster) | 10.67 ms | 0.58 ms | 0.80 ms | 0.7x | 0.5x |
| Rotate 30 deg, scale 0.6 (RGB) | medium (1920x1080) | 11.76 ms | 2.93 ms (4.0x faster) | 449.09 ms | 3.40 ms | 5.23 ms | 0.3x | 1.2x |
| Rotate 30 deg, scale 0.6 (RGB) | big (3840x2160) | 74.56 ms | 23.29 ms (3.2x faster) | 684.43 ms | 37.91 ms | 11.49 ms | 0.5x | 0.5x |
| pyrDown (RGB) | small (640x480) | 0.20 ms | 0.29 ms (0.7x faster) | 11.99 ms | 0.14 ms | 0.15 ms | 0.7x | 0.5x |
| pyrDown (RGB) | medium (1920x1080) | 2.01 ms | 0.80 ms (2.5x faster) | 151.38 ms | 1.23 ms | 1.20 ms | 0.6x | 1.5x |
| pyrDown (RGB) | big (3840x2160) | 6.16 ms | 6.42 ms (1.0x faster) | 504.16 ms | 6.76 ms | 18.01 ms | 1.1x | 1.1x |
