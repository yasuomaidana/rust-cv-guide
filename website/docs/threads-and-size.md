---
title: Threads and picture size
---

OpenCV runs on all the threads it finds by default, while the algorithm tables on the other benchmark pages pin it to one thread so that algorithms are compared, not core counts. This page puts the two side by side on small (640x480), medium (1920x1080) and big (3840x2160) pictures. `imageproc` is single-threaded; `oxipix` is shown on one thread and, with its `parallel` feature, on all threads. The last two columns say how far the best single-threaded Rust backend is from OpenCV on one thread, and how far the best Rust result on any number of threads is from OpenCV on all threads. For the GPU, see [Does the GPU help?](gpu.md).

- **OpenCV threads by default:** 8
- **OpenCV found an OpenCL device:** yes

| Operation | Picture | OpenCV, 1 thread | OpenCV, all threads | imageproc | oxipix, 1 thread | oxipix, all threads | Best 1-thread Rust vs OpenCV 1 thread | Best Rust vs OpenCV all threads |
|---|---|---|---|---|---|---|---|---|
| Gaussian blur (sigma=1.1, RGB) | small (640x480) | 0.45 ms | 0.17 ms (2.6x faster) | 4.74 ms | 0.72 ms | 0.43 ms | 1.6x | 2.5x |
| Gaussian blur (sigma=1.1, RGB) | medium (1920x1080) | 3.89 ms | 2.27 ms (1.7x faster) | 64.30 ms | 16.12 ms | 19.92 ms | 4.1x | 7.1x |
| Gaussian blur (sigma=1.1, RGB) | big (3840x2160) | 11.94 ms | 3.35 ms (3.6x faster) | 119.42 ms | 16.61 ms | 4.39 ms | 1.4x | 1.3x |
| Sobel x (grey) | small (640x480) | 0.10 ms | 0.10 ms (1.0x faster) | 2.21 ms | 0.06 ms | 0.06 ms | 0.6x | 0.6x |
| Sobel x (grey) | medium (1920x1080) | 0.64 ms | 0.78 ms (0.8x faster) | 18.38 ms | 0.67 ms | 0.61 ms | 1.1x | 0.8x |
| Sobel x (grey) | big (3840x2160) | 2.37 ms | 2.52 ms (0.9x faster) | 59.44 ms | 2.13 ms | 2.31 ms | 0.9x | 0.8x |
| Canny 50/150 (grey) | small (640x480) | 1.33 ms | 0.59 ms (2.2x faster) | 10.84 ms | 1.01 ms | 1.00 ms | 0.8x | 1.7x |
| Canny 50/150 (grey) | medium (1920x1080) | 6.81 ms | 2.03 ms (3.4x faster) | 75.23 ms | 6.29 ms | 5.85 ms | 0.9x | 2.9x |
| Canny 50/150 (grey) | big (3840x2160) | 25.88 ms | 9.57 ms (2.7x faster) | 273.37 ms | 21.06 ms | 18.23 ms | 0.8x | 1.9x |
| Median 5x5 (RGB) | small (640x480) | 0.93 ms | 0.21 ms (4.5x faster) | 43.19 ms | 7.24 ms | 2.64 ms | 7.8x | 12.7x |
| Median 5x5 (RGB) | medium (1920x1080) | 5.63 ms | 1.27 ms (4.4x faster) | 304.15 ms | 49.33 ms | 15.75 ms | 8.8x | 12.4x |
| Median 5x5 (RGB) | big (3840x2160) | 25.16 ms | 6.14 ms (4.1x faster) | 1164.56 ms | 195.05 ms | 64.26 ms | 7.8x | 10.5x |
| Erode 5x5 (grey) | small (640x480) | 0.03 ms | 0.03 ms (1.0x faster) | 0.18 ms | 0.08 ms | 0.08 ms | 2.7x | 2.8x |
| Erode 5x5 (grey) | medium (1920x1080) | 0.18 ms | 0.18 ms (1.0x faster) | 1.15 ms | 0.49 ms | 0.49 ms | 2.6x | 2.6x |
| Erode 5x5 (grey) | big (3840x2160) | 0.76 ms | 0.76 ms (1.0x faster) | 4.13 ms | 2.16 ms | 2.20 ms | 2.8x | 2.8x |
| Bilateral r=2 (RGB) | small (640x480) | 1.84 ms | 0.67 ms (2.7x faster) | 18.75 ms | 7.33 ms | 2.36 ms | 4.0x | 3.5x |
| Bilateral r=2 (RGB) | medium (1920x1080) | 12.71 ms | 2.99 ms (4.2x faster) | 126.97 ms | 51.03 ms | 28.40 ms | 4.0x | 9.5x |
| Bilateral r=2 (RGB) | big (3840x2160) | 51.26 ms | 12.28 ms (4.2x faster) | 507.71 ms | 196.93 ms | 43.86 ms | 3.8x | 3.6x |
| Rotate 30 deg, scale 0.6 (RGB) | small (640x480) | 0.31 ms | 0.09 ms (3.6x faster) | 7.25 ms | 1.50 ms | 0.42 ms | 4.8x | 4.9x |
| Rotate 30 deg, scale 0.6 (RGB) | medium (1920x1080) | 2.07 ms | 0.54 ms (3.8x faster) | 27.99 ms | 5.31 ms | 2.00 ms | 2.6x | 3.7x |
| Rotate 30 deg, scale 0.6 (RGB) | big (3840x2160) | 9.05 ms | 2.25 ms (4.0x faster) | 83.08 ms | 21.37 ms | 5.14 ms | 2.4x | 2.3x |
| pyrDown (RGB) | small (640x480) | 0.07 ms | 0.04 ms (1.9x faster) | 9.14 ms | 0.12 ms | 0.07 ms | 1.6x | 1.8x |
| pyrDown (RGB) | medium (1920x1080) | 0.52 ms | 0.14 ms (3.8x faster) | 25.39 ms | 0.36 ms | 0.12 ms | 0.7x | 0.9x |
| pyrDown (RGB) | big (3840x2160) | 2.47 ms | 0.59 ms (4.2x faster) | 92.25 ms | 1.89 ms | 0.49 ms | 0.8x | 0.8x |
