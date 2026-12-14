---
title: Threads and picture size
---

OpenCV runs on all the threads it finds by default, while the algorithm tables on the other benchmark pages pin it to one thread so that algorithms are compared, not core counts. This page puts the two side by side on small (640x480), medium (1920x1080) and big (3840x2160) pictures. `imageproc` is single-threaded; `oxipix` is shown on one thread and, with its `parallel` feature, on all threads. The last two columns say how far the best single-threaded Rust backend is from OpenCV on one thread, and how far the best Rust result on any number of threads is from OpenCV on all threads. For the GPU, see [Does the GPU help?](gpu.md).

- **OpenCV threads by default:** 8
- **OpenCV found an OpenCL device:** yes

| Operation | Picture | OpenCV, 1 thread | OpenCV, all threads | imageproc | oxipix, 1 thread | oxipix, all threads | Best 1-thread Rust vs OpenCV 1 thread | Best Rust vs OpenCV all threads |
|---|---|---|---|---|---|---|---|---|
| Gaussian blur (sigma=1.1, RGB) | small (640x480) | 0.43 ms | 0.16 ms (2.7x faster) | 4.19 ms | 0.59 ms | 0.23 ms | 1.3x | 1.4x |
| Gaussian blur (sigma=1.1, RGB) | medium (1920x1080) | 2.91 ms | 0.81 ms (3.6x faster) | 28.97 ms | 3.92 ms | 1.10 ms | 1.3x | 1.4x |
| Gaussian blur (sigma=1.1, RGB) | big (3840x2160) | 11.59 ms | 3.05 ms (3.8x faster) | 114.23 ms | 16.53 ms | 3.87 ms | 1.4x | 1.3x |
| Sobel x (grey) | small (640x480) | 0.09 ms | 0.09 ms (1.0x faster) | 1.99 ms | 0.06 ms | 0.06 ms | 0.7x | 0.7x |
| Sobel x (grey) | medium (1920x1080) | 0.54 ms | 0.39 ms (1.4x faster) | 13.96 ms | 0.36 ms | 0.38 ms | 0.7x | 0.9x |
| Sobel x (grey) | big (3840x2160) | 2.27 ms | 1.66 ms (1.4x faster) | 55.40 ms | 2.02 ms | 2.07 ms | 0.9x | 1.2x |
| Canny 50/150 (grey) | small (640x480) | 1.44 ms | 0.46 ms (3.2x faster) | 10.31 ms | 1.00 ms | 0.98 ms | 0.7x | 2.1x |
| Canny 50/150 (grey) | medium (1920x1080) | 6.62 ms | 1.78 ms (3.7x faster) | 68.17 ms | 5.87 ms | 4.99 ms | 0.9x | 2.8x |
| Canny 50/150 (grey) | big (3840x2160) | 19.12 ms | 4.93 ms (3.9x faster) | 264.71 ms | 21.30 ms | 17.45 ms | 1.1x | 3.5x |
| Median 5x5 (RGB) | small (640x480) | 0.93 ms | 0.22 ms (4.2x faster) | 41.26 ms | 7.11 ms | 2.43 ms | 7.7x | 11.2x |
| Median 5x5 (RGB) | medium (1920x1080) | 5.56 ms | 1.31 ms (4.2x faster) | 287.17 ms | 47.94 ms | 14.79 ms | 8.6x | 11.3x |
| Median 5x5 (RGB) | big (3840x2160) | 21.64 ms | 4.54 ms (4.8x faster) | 1197.63 ms | 194.57 ms | 61.53 ms | 9.0x | 13.6x |
| Erode 5x5 (grey) | small (640x480) | 0.03 ms | 0.03 ms (1.0x faster) | 0.17 ms | 0.08 ms | 0.08 ms | 2.9x | 2.9x |
| Erode 5x5 (grey) | medium (1920x1080) | 0.17 ms | 0.17 ms (1.0x faster) | 0.97 ms | 0.46 ms | 0.46 ms | 2.7x | 2.7x |
| Erode 5x5 (grey) | big (3840x2160) | 0.66 ms | 0.66 ms (1.0x faster) | 3.86 ms | 2.02 ms | 2.00 ms | 3.1x | 3.0x |
| Bilateral r=2 (RGB) | small (640x480) | 1.82 ms | 0.67 ms (2.7x faster) | 20.80 ms | 7.08 ms | 1.59 ms | 3.9x | 2.4x |
| Bilateral r=2 (RGB) | medium (1920x1080) | 12.40 ms | 3.19 ms (3.9x faster) | 140.55 ms | 48.51 ms | 11.97 ms | 3.9x | 3.8x |
| Bilateral r=2 (RGB) | big (3840x2160) | 50.01 ms | 11.13 ms (4.5x faster) | 562.53 ms | 188.99 ms | 42.72 ms | 3.8x | 3.8x |
| Rotate 30 deg, scale 0.6 (RGB) | small (640x480) | 0.31 ms | 0.09 ms (3.6x faster) | 3.24 ms | 0.74 ms | 0.23 ms | 2.4x | 2.7x |
| Rotate 30 deg, scale 0.6 (RGB) | medium (1920x1080) | 2.01 ms | 0.47 ms (4.3x faster) | 22.33 ms | 4.93 ms | 1.18 ms | 2.5x | 2.5x |
| Rotate 30 deg, scale 0.6 (RGB) | big (3840x2160) | 8.88 ms | 2.20 ms (4.0x faster) | 88.81 ms | 20.90 ms | 4.78 ms | 2.4x | 2.2x |
| pyrDown (RGB) | small (640x480) | 0.07 ms | 0.03 ms (2.4x faster) | 3.45 ms | 0.22 ms | 0.22 ms | 3.1x | 7.5x |
| pyrDown (RGB) | medium (1920x1080) | 0.47 ms | 0.14 ms (3.4x faster) | 23.38 ms | 1.46 ms | 0.44 ms | 3.1x | 3.1x |
| pyrDown (RGB) | big (3840x2160) | 2.40 ms | 0.58 ms (4.1x faster) | 96.26 ms | 6.42 ms | 1.47 ms | 2.7x | 2.5x |
