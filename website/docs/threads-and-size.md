---
title: Threads and picture size
---

OpenCV runs on all the threads it finds by default, while the algorithm tables on the other benchmark pages pin it to one thread so that algorithms are compared, not core counts. This page puts the two side by side on small (640x480), medium (1920x1080) and big (3840x2160) pictures. `imageproc` is single-threaded; `oxipix` is shown on one thread and, with its `parallel` feature, on all threads. The last two columns say how far the best single-threaded Rust backend is from OpenCV on one thread, and how far the best Rust result on any number of threads is from OpenCV on all threads. For the GPU, see [Does the GPU help?](gpu.md).

- **OpenCV threads by default:** 8
- **OpenCV found an OpenCL device:** yes

| Operation | Picture | OpenCV, 1 thread | OpenCV, all threads | imageproc | oxipix, 1 thread | oxipix, all threads | Best 1-thread Rust vs OpenCV 1 thread | Best Rust vs OpenCV all threads |
|---|---|---|---|---|---|---|---|---|
| Gaussian blur (sigma=1.1, RGB) | small (640x480) | 0.43 ms | 0.17 ms (2.6x faster) | 3.93 ms | 0.59 ms | 0.24 ms | 1.4x | 1.5x |
| Gaussian blur (sigma=1.1, RGB) | medium (1920x1080) | 2.90 ms | 0.83 ms (3.5x faster) | 26.56 ms | 4.09 ms | 1.01 ms | 1.4x | 1.2x |
| Gaussian blur (sigma=1.1, RGB) | big (3840x2160) | 11.58 ms | 3.08 ms (3.8x faster) | 106.71 ms | 16.62 ms | 3.96 ms | 1.4x | 1.3x |
| Sobel x (grey) | small (640x480) | 0.09 ms | 0.09 ms (1.0x faster) | 1.93 ms | 0.06 ms | 0.06 ms | 0.7x | 0.7x |
| Sobel x (grey) | medium (1920x1080) | 0.54 ms | 0.38 ms (1.4x faster) | 13.06 ms | 0.37 ms | 0.37 ms | 0.7x | 1.0x |
| Sobel x (grey) | big (3840x2160) | 2.24 ms | 1.58 ms (1.4x faster) | 52.12 ms | 2.10 ms | 2.06 ms | 0.9x | 1.3x |
| Canny 50/150 (grey) | small (640x480) | 1.29 ms | 0.45 ms (2.9x faster) | 10.61 ms | 1.01 ms | 1.00 ms | 0.8x | 2.2x |
| Canny 50/150 (grey) | medium (1920x1080) | 6.71 ms | 1.72 ms (3.9x faster) | 68.37 ms | 5.98 ms | 5.17 ms | 0.9x | 3.0x |
| Canny 50/150 (grey) | big (3840x2160) | 18.49 ms | 5.02 ms (3.7x faster) | 258.86 ms | 20.73 ms | 16.76 ms | 1.1x | 3.3x |
| Median 5x5 (RGB) | small (640x480) | 0.93 ms | 0.20 ms (4.6x faster) | 40.23 ms | 7.18 ms | 2.44 ms | 7.8x | 12.2x |
| Median 5x5 (RGB) | medium (1920x1080) | 5.64 ms | 1.10 ms (5.1x faster) | 310.87 ms | 48.28 ms | 14.75 ms | 8.6x | 13.4x |
| Median 5x5 (RGB) | big (3840x2160) | 21.69 ms | 4.35 ms (5.0x faster) | 1178.66 ms | 196.01 ms | 63.38 ms | 9.0x | 14.6x |
| Erode 5x5 (grey) | small (640x480) | 0.03 ms | 0.03 ms (1.0x faster) | 0.17 ms | 0.07 ms | 0.08 ms | 3.0x | 2.9x |
| Erode 5x5 (grey) | medium (1920x1080) | 0.17 ms | 0.17 ms (1.0x faster) | 0.96 ms | 0.46 ms | 0.46 ms | 2.8x | 2.7x |
| Erode 5x5 (grey) | big (3840x2160) | 0.66 ms | 0.66 ms (1.0x faster) | 3.83 ms | 2.08 ms | 2.07 ms | 3.2x | 3.2x |
| Bilateral r=2 (RGB) | small (640x480) | 1.82 ms | 0.67 ms (2.7x faster) | 18.68 ms | 6.76 ms | 1.46 ms | 3.7x | 2.2x |
| Bilateral r=2 (RGB) | medium (1920x1080) | 12.38 ms | 2.68 ms (4.6x faster) | 126.03 ms | 45.74 ms | 10.21 ms | 3.7x | 3.8x |
| Bilateral r=2 (RGB) | big (3840x2160) | 50.04 ms | 10.74 ms (4.7x faster) | 505.30 ms | 200.93 ms | 40.12 ms | 4.0x | 3.7x |
| Rotate 30 deg, scale 0.6 (RGB) | small (640x480) | 0.31 ms | 0.07 ms (4.1x faster) | 2.96 ms | 0.74 ms | 0.23 ms | 2.4x | 3.1x |
| Rotate 30 deg, scale 0.6 (RGB) | medium (1920x1080) | 2.01 ms | 0.45 ms (4.5x faster) | 20.05 ms | 5.04 ms | 1.14 ms | 2.5x | 2.6x |
| Rotate 30 deg, scale 0.6 (RGB) | big (3840x2160) | 8.82 ms | 2.02 ms (4.4x faster) | 83.14 ms | 20.83 ms | 4.74 ms | 2.4x | 2.3x |
| pyrDown (RGB) | small (640x480) | 0.07 ms | 0.03 ms (2.4x faster) | 3.13 ms | 0.06 ms | 0.06 ms | 0.8x | 1.8x |
| pyrDown (RGB) | medium (1920x1080) | 0.49 ms | 0.13 ms (3.9x faster) | 21.64 ms | 0.34 ms | 0.11 ms | 0.7x | 0.9x |
| pyrDown (RGB) | big (3840x2160) | 2.26 ms | 0.50 ms (4.5x faster) | 84.96 ms | 1.57 ms | 0.44 ms | 0.7x | 0.9x |
