---
title: Threads and picture size
---

OpenCV runs on all the threads it finds by default, while the algorithm tables on the other benchmark pages pin it to one thread so that algorithms are compared, not core counts. This page puts the two side by side on small (640x480), medium (1920x1080) and big (3840x2160) pictures. `imageproc` is single-threaded; `oxipix` is shown on one thread and, with its `parallel` feature, on all threads. The last two columns say how far the best single-threaded Rust backend is from OpenCV on one thread, and how far the best Rust result on any number of threads is from OpenCV on all threads. For the GPU, see [Does the GPU help?](gpu.md).

- **OpenCV threads by default:** 8
- **OpenCV found an OpenCL device:** yes

| Operation | Picture | OpenCV, 1 thread | OpenCV, all threads | imageproc | oxipix, 1 thread | oxipix, all threads | Best 1-thread Rust vs OpenCV 1 thread | Best Rust vs OpenCV all threads |
|---|---|---|---|---|---|---|---|---|
| Gaussian blur (sigma=1.1, RGB) | small (640x480) | 0.44 ms | 0.17 ms (2.6x faster) | 4.52 ms | 0.61 ms | 0.31 ms | 1.4x | 1.9x |
| Gaussian blur (sigma=1.1, RGB) | medium (1920x1080) | 3.67 ms | 0.93 ms (3.9x faster) | 29.41 ms | 4.01 ms | 1.12 ms | 1.1x | 1.2x |
| Gaussian blur (sigma=1.1, RGB) | big (3840x2160) | 13.32 ms | 3.65 ms (3.6x faster) | 130.20 ms | 17.28 ms | 5.29 ms | 1.3x | 1.4x |
| Sobel x (grey) | small (640x480) | 0.10 ms | 0.09 ms (1.1x faster) | 2.25 ms | 0.06 ms | 0.06 ms | 0.6x | 0.7x |
| Sobel x (grey) | medium (1920x1080) | 0.60 ms | 0.40 ms (1.5x faster) | 14.48 ms | 0.38 ms | 0.39 ms | 0.6x | 0.9x |
| Sobel x (grey) | big (3840x2160) | 2.53 ms | 2.03 ms (1.2x faster) | 56.89 ms | 2.05 ms | 2.18 ms | 0.8x | 1.0x |
| Canny 50/150 (grey) | small (640x480) | 1.32 ms | 0.48 ms (2.8x faster) | 11.04 ms | 1.01 ms | 1.25 ms | 0.8x | 2.1x |
| Canny 50/150 (grey) | medium (1920x1080) | 6.97 ms | 1.92 ms (3.6x faster) | 70.35 ms | 6.11 ms | 5.31 ms | 0.9x | 2.8x |
| Canny 50/150 (grey) | big (3840x2160) | 25.89 ms | 7.34 ms (3.5x faster) | 266.21 ms | 20.93 ms | 17.44 ms | 0.8x | 2.4x |
| Median 5x5 (RGB) | small (640x480) | 0.93 ms | 0.20 ms (4.6x faster) | 42.85 ms | 7.50 ms | 2.85 ms | 8.0x | 14.1x |
| Median 5x5 (RGB) | medium (1920x1080) | 5.81 ms | 1.36 ms (4.3x faster) | 292.12 ms | 50.07 ms | 17.09 ms | 8.6x | 12.6x |
| Median 5x5 (RGB) | big (3840x2160) | 25.17 ms | 5.54 ms (4.5x faster) | 1204.89 ms | 200.63 ms | 67.04 ms | 8.0x | 12.1x |
| Erode 5x5 (grey) | small (640x480) | 0.03 ms | 0.03 ms (1.0x faster) | 0.20 ms | 0.08 ms | 0.08 ms | 2.8x | 2.7x |
| Erode 5x5 (grey) | medium (1920x1080) | 0.20 ms | 0.19 ms (1.0x faster) | 1.07 ms | 0.48 ms | 0.47 ms | 2.4x | 2.5x |
| Erode 5x5 (grey) | big (3840x2160) | 0.75 ms | 0.76 ms (1.0x faster) | 4.25 ms | 2.35 ms | 2.39 ms | 3.1x | 3.1x |
| Bilateral r=2 (RGB) | small (640x480) | 2.39 ms | 1.76 ms (1.4x faster) | 18.68 ms | 7.10 ms | 1.75 ms | 3.0x | 1.0x |
| Bilateral r=2 (RGB) | medium (1920x1080) | 13.28 ms | 3.68 ms (3.6x faster) | 129.53 ms | 52.68 ms | 13.14 ms | 4.0x | 3.6x |
| Bilateral r=2 (RGB) | big (3840x2160) | 57.09 ms | 66.13 ms (0.9x faster) | 522.86 ms | 204.22 ms | 47.16 ms | 3.6x | 0.7x |
| Rotate 30 deg, scale 0.6 (RGB) | small (640x480) | 0.37 ms | 0.32 ms (1.2x faster) | 3.20 ms | 0.76 ms | 0.29 ms | 2.1x | 0.9x |
| Rotate 30 deg, scale 0.6 (RGB) | medium (1920x1080) | 2.95 ms | 0.67 ms (4.4x faster) | 22.35 ms | 5.16 ms | 1.39 ms | 1.7x | 2.1x |
| Rotate 30 deg, scale 0.6 (RGB) | big (3840x2160) | 12.02 ms | 3.23 ms (3.7x faster) | 81.59 ms | 20.89 ms | 4.99 ms | 1.7x | 1.5x |
| pyrDown (RGB) | small (640x480) | 0.15 ms | 0.05 ms (3.2x faster) | 3.76 ms | 0.06 ms | 0.06 ms | 0.4x | 1.2x |
| pyrDown (RGB) | medium (1920x1080) | 0.53 ms | 0.18 ms (2.9x faster) | 23.97 ms | 0.35 ms | 0.13 ms | 0.7x | 0.7x |
| pyrDown (RGB) | big (3840x2160) | 3.27 ms | 0.86 ms (3.8x faster) | 91.24 ms | 1.81 ms | 0.46 ms | 0.6x | 0.5x |
