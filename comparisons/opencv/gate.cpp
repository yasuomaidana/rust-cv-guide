// OpenCV side of the oxipix adoption gate (ADR-0006). One run is one round: `gate_cpp <key,key,...>`, where a key is
// `probe:size:mode`, prints the median time and the output fingerprint of each known key as JSON. The Rust runner
// (src/gate/) interleaves the rounds. Pictures, parameters and the sampling rule match the Rust side.
#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdlib>
#include <ctime>
#include <functional>
#include <iostream>
#include <map>
#include <sstream>
#include <string>
#include <thread>
#include <vector>
#include <opencv2/opencv.hpp>
#include <opencv2/features.hpp>
#include <opencv2/img_hash.hpp>

struct Digest {
    double w, h, mean;
};

static Digest of_image(const cv::Mat& m) {
    cv::Scalar s = cv::mean(m);
    double sum = 0.0;
    for (int c = 0; c < m.channels(); ++c) sum += s[c];
    return {double(m.cols), double(m.rows), sum / m.channels()};
}

static Digest of_count(size_t n) { return {double(n), 1.0, 0.0}; }

// 32-bit LCG noise, byte `s >> 24`, row-major, `channels` interleaved samples per pixel.
static cv::Mat noise(int w, int h, int channels, unsigned seed) {
    cv::Mat m(h, w, CV_8UC(channels));
    unsigned s = seed;
    for (int y = 0; y < h; ++y) {
        uchar* row = m.ptr<uchar>(y);
        for (int i = 0; i < w * channels; ++i) {
            s = s * 1664525u + 1013904223u;
            row[i] = static_cast<uchar>(s >> 24);
        }
    }
    return m;
}

// 30x30 squares on a 40 px grid, a 10x10 hole in every square where (x/40 + y/40) is even.
static cv::Mat blob_mask(int w, int h) {
    cv::Mat m = cv::Mat::zeros(h, w, CV_8UC1);
    for (int y = 0; y < h; ++y)
        for (int x = 0; x < w; ++x) {
            int cx = x % 40, cy = y % 40;
            bool square = cx < 30 && cy < 30;
            bool hole = ((x / 40 + y / 40) % 2 == 0) && cx >= 10 && cx < 20 && cy >= 10 && cy < 20;
            m.at<uchar>(y, x) = (square && !hole) ? 255 : 0;
        }
    return m;
}

struct Pictures {
    cv::Mat gray, shifted, templ, rgb, rgba, blobs;
};

static Pictures pictures(int w, int h) {
    Pictures p;
    p.gray = noise(w, h, 1, 1);
    p.shifted.create(h, w, CV_8UC1);
    for (int y = 0; y < h; ++y)
        for (int x = 0; x < w; ++x) p.shifted.at<uchar>(y, x) = p.gray.at<uchar>((y + h - 3) % h, (x + w - 7) % w);
    p.templ = p.gray(cv::Rect(w / 3, h / 3, 32, 32)).clone();
    p.rgb = noise(w, h, 3, 2);
    p.rgba = noise(w, h, 4, 3);
    p.blobs = blob_mask(w, h);
    return p;
}

// A probe call: runs the operation with a freshly allocated output and, when asked, fingerprints it.
using Op = std::function<void(Digest*)>;
using Builder = std::function<Op(const Pictures&)>;

// An operation producing one image.
template <class Fn>
static Builder image_probe(Fn fn) {
    return [fn](const Pictures& p) -> Op {
        return [fn, &p](Digest* d) {
            cv::Mat out;
            fn(p, out);
            if (d) *d = of_image(out);
        };
    };
}

// The inverse (destination to source) rotation by 30 degrees and scale 0.6 about the centre, in float as in Rust.
static cv::Matx23f rotation(int w, int h) {
    float cx = w / 2.0f, cy = h / 2.0f, angle = -30.0f * static_cast<float>(CV_PI) / 180.0f;
    float s = std::sin(angle), c = std::cos(angle), k = 1.0f / 0.6f;
    return {c * k, -s * k, cx - (c * cx - s * cy) * k, s * k, c * k, cy - (s * cx + c * cy) * k};
}

static cv::Mat perspective(int cols, int rows) {
    float w = static_cast<float>(cols - 1), h = static_cast<float>(rows - 1);
    cv::Point2f page[4] = {{0, 0}, {w, 0}, {w, h}, {0, h}};
    cv::Point2f quad[4] = {{0.05f * w, 0.02f * h}, {0.97f * w, 0.0f}, {w, 0.98f * h}, {0.0f, h}};
    return cv::getPerspectiveTransform(page, quad);
}

static void add_filters(std::map<std::string, Builder>& m) {
    m["clahe"] = image_probe([](const Pictures& p, cv::Mat& out) { cv::createCLAHE(2.0, cv::Size(8, 8))->apply(p.gray, out); });
    // oxipix takes ceil(2 sigma) taps a side: 7x7 for sigma 1.5.
    m["unsharp"] = image_probe([](const Pictures& p, cv::Mat& out) {
        cv::Mat blurred;
        cv::GaussianBlur(p.gray, blurred, cv::Size(7, 7), 1.5);
        cv::addWeighted(p.gray, 2.0, blurred, -1.0, 0.0, out);
    });
    m["laplacian_sharpen"] = image_probe([](const Pictures& p, cv::Mat& out) {
        cv::filter2D(p.gray, out, -1, cv::Matx33f(0, -1, 0, -1, 5, -1, 0, -1, 0));
    });
    m["gaussian"] = image_probe([](const Pictures& p, cv::Mat& out) { cv::GaussianBlur(p.rgb, out, cv::Size(5, 5), 1.1); });
    m["median"] = image_probe([](const Pictures& p, cv::Mat& out) { cv::medianBlur(p.rgb, out, 5); });
    m["erode"] = image_probe([](const Pictures& p, cv::Mat& out) {
        cv::erode(p.gray, out, cv::getStructuringElement(cv::MORPH_RECT, cv::Size(5, 5)));
    });
    m["pyr_down"] = image_probe([](const Pictures& p, cv::Mat& out) { cv::pyrDown(p.rgb, out); });
    m["bilateral"] = image_probe([](const Pictures& p, cv::Mat& out) { cv::bilateralFilter(p.rgb, out, 5, 30.0, 2.0); });
    m["filter2d"] = image_probe([](const Pictures& p, cv::Mat& out) {
        cv::filter2D(p.rgb, out, -1, cv::Mat::ones(5, 5, CV_32F) / 25.0f);
    });
    m["canny"] = image_probe([](const Pictures& p, cv::Mat& out) {
        cv::Mat smooth;
        cv::GaussianBlur(p.gray, smooth, cv::Size(7, 7), 1.4);
        cv::Canny(smooth, out, 50.0, 150.0, 3, true);
    });
}

static Op affine_op(const Pictures& p) {
    cv::Matx23f m = rotation(p.rgba.cols, p.rgba.rows);
    return [m, &p](Digest* d) {
        cv::Mat out;
        cv::warpAffine(p.rgba, out, m, p.rgba.size(), cv::INTER_LINEAR | cv::WARP_INVERSE_MAP);
        if (d) *d = of_image(out);
    };
}

static void warp_page(const cv::Mat& src, const cv::Mat& m, cv::Mat& out) {
    cv::warpPerspective(src, out, m, src.size(), cv::INTER_LINEAR | cv::WARP_INVERSE_MAP);
}

static Op perspective_op(const Pictures& p) {
    cv::Mat m = perspective(p.rgba.cols, p.rgba.rows);
    return [m, &p](Digest* d) {
        cv::Mat out;
        warp_page(p.rgba, m, out);
        if (d) *d = of_image(out);
    };
}

static Op remap_op(const Pictures& p) {
    cv::Matx23f m = rotation(p.rgba.cols, p.rgba.rows);
    cv::Mat map(p.rgba.size(), CV_32FC2);
    for (int y = 0; y < map.rows; ++y)
        for (int x = 0; x < map.cols; ++x) {
            float fx = static_cast<float>(x), fy = static_cast<float>(y);
            map.at<cv::Vec2f>(y, x) = {m(0, 0) * fx + m(0, 1) * fy + m(0, 2), m(1, 0) * fx + m(1, 1) * fy + m(1, 2)};
        }
    return [map, &p](Digest* d) {
        cv::Mat out;
        cv::remap(p.rgba, out, map, cv::noArray(), cv::INTER_LINEAR);
        if (d) *d = of_image(out);
    };
}

static void add_geometry(std::map<std::string, Builder>& m) {
    m["warp_affine_rgba"] = affine_op;
    m["warp_perspective_rgba"] = perspective_op;
    // `unwarp_quad_rgba` is the corner solve plus the warp.
    m["unwarp_quad_rgba"] = image_probe([](const Pictures& p, cv::Mat& out) {
        warp_page(p.rgba, perspective(p.rgba.cols, p.rgba.rows), out);
    });
    m["remap_rgba"] = remap_op;
    m["undistort_rgba"] = image_probe([](const Pictures& p, cv::Mat& out) {
        double w = p.rgba.cols, h = p.rgba.rows;
        cv::Matx33d k(w, 0, w / 2, 0, w, h / 2, 0, 0, 1);
        cv::undistort(p.rgba, out, k, cv::Vec<double, 5>(0.15, 0, 0, 0, 0));
    });
}

// The window is built once; the conversion of the 8-bit pictures to float is part of the call.
static Op phase_op(const Pictures& p) {
    cv::Mat window;
    cv::createHanningWindow(window, p.gray.size(), CV_32F);
    return [window, &p](Digest* d) {
        cv::Mat a, b;
        p.gray.convertTo(a, CV_32F);
        p.shifted.convertTo(b, CV_32F);
        cv::Point2d s = cv::phaseCorrelate(a, b, window);
        if (d) *d = {0.0, 0.0, 100.0 * std::round(s.x) + std::round(s.y)};
    };
}

static Op phash_op(const Pictures& p) {
    return [&p](Digest* d) {
        cv::Mat hash;
        cv::img_hash::PHash::create()->compute(p.gray, hash);
        if (!d) return;
        unsigned long long bits = 0;
        for (int i = 0; i < 8; ++i) bits |= static_cast<unsigned long long>(hash.at<uchar>(i)) << (8 * i);
        *d = {double(bits >> 32), double(bits & 0xffffffffULL), 0.0};
    };
}

static Builder contour_probe(int mode) {
    return [mode](const Pictures& p) -> Op {
        return [mode, &p](Digest* d) {
            std::vector<std::vector<cv::Point>> contours;
            std::vector<cv::Vec4i> hierarchy;
            cv::findContours(p.blobs, contours, hierarchy, mode, cv::CHAIN_APPROX_NONE);
            if (d) *d = of_count(contours.size());
        };
    };
}

static Op approx_op(const Pictures& p) {
    std::vector<std::vector<cv::Point>> contours;
    cv::findContours(p.blobs, contours, cv::RETR_EXTERNAL, cv::CHAIN_APPROX_NONE);
    return [contours](Digest* d) {
        size_t points = 0;
        for (const auto& c : contours) {
            std::vector<cv::Point> approx;
            cv::approxPolyDP(c, approx, 2.0, true);
            points += approx.size();
        }
        if (d) *d = of_count(points);
    };
}

static Op components_op(const Pictures& p) {
    return [&p](Digest* d) {
        cv::Mat labels, stats, centroids;
        int n = cv::connectedComponentsWithStats(p.blobs, labels, stats, centroids, 8, CV_32S);
        if (d) *d = of_count(static_cast<size_t>(n - 1));  // OpenCV counts the background
    };
}

static Op fast_op(const Pictures& p) {
    return [&p](Digest* d) {
        std::vector<cv::KeyPoint> corners;
        cv::FAST(p.gray, corners, 30, true);
        if (d) *d = of_count(corners.size());
    };
}

static void add_analysis(std::map<std::string, Builder>& m) {
    m["phase_correlate"] = phase_op;
    m["phash"] = phash_op;
    m["contours_external"] = contour_probe(cv::RETR_EXTERNAL);
    m["contours_tree"] = contour_probe(cv::RETR_TREE);
    m["approx_poly"] = approx_op;
    m["components"] = components_op;
    m["fast"] = fast_op;
    m["distance_transform"] = image_probe([](const Pictures& p, cv::Mat& out) {
        cv::distanceTransform(p.blobs, out, cv::DIST_L2, cv::DIST_MASK_PRECISE);
    });
    m["template_match"] = image_probe([](const Pictures& p, cv::Mat& out) {
        cv::matchTemplate(p.gray, p.templ, out, cv::TM_SQDIFF);
    });
}

// ---- Sampling: the same rule as src/gate/sample.rs.

static double wall_ms() {
    return std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now().time_since_epoch()).count();
}

static double cpu_ms() {
    timespec t{};
    clock_gettime(CLOCK_PROCESS_CPUTIME_ID, &t);
    return 1e3 * static_cast<double>(t.tv_sec) + 1e-6 * static_cast<double>(t.tv_nsec);
}

static double batch(double (*now)(), int calls, const Op& op) {
    double start = now();
    for (int i = 0; i < calls; ++i) op(nullptr);
    return (now() - start) / calls;
}

static double sample(double (*now)(), const Op& op) {
    op(nullptr);
    double first = batch(wall_ms, 1, op);
    int calls = static_cast<int>(std::clamp(std::ceil(2.0 / std::max(first, 1e-6)), 1.0, 10000.0));
    double started = wall_ms();
    std::vector<double> samples;
    while (samples.size() < 3 || (samples.size() < 30 && wall_ms() - started < 60.0))
        samples.push_back(batch(now, calls, op));
    std::sort(samples.begin(), samples.end());
    return samples[samples.size() / 2];
}

static std::vector<std::string> split(const std::string& text, char at) {
    std::vector<std::string> parts;
    std::stringstream in(text);
    for (std::string part; std::getline(in, part, at);) parts.push_back(part);
    return parts;
}

struct Gate {
    std::map<std::string, Builder> probes;
    std::map<std::string, Pictures> sizes;
    int default_threads = 1;
};

// Measures one `probe:size:mode` key and prints its JSON member; unknown keys are left out (shown as MISSING).
static bool measure(Gate& gate, const std::string& key, bool first) {
    std::vector<std::string> parts = split(key, ':');
    if (parts.size() != 3 || !gate.probes.count(parts[0]) || !gate.sizes.count(parts[1])) return false;
    bool one = parts[2] == "one";
    cv::setNumThreads(one ? 1 : gate.default_threads);
    Op op = gate.probes[parts[0]](gate.sizes[parts[1]]);
    std::this_thread::sleep_for(std::chrono::milliseconds(5));
    Digest d{};
    op(&d);
    double ms = sample(one ? cpu_ms : wall_ms, op);
    std::cout << (first ? "" : ",") << "\n  \"" << key << "\": {\"ms\": " << ms << ", \"w\": " << static_cast<unsigned long long>(d.w)
              << ", \"h\": " << static_cast<unsigned long long>(d.h) << ", \"mean\": " << d.mean << "}";
    return true;
}

int main(int argc, char** argv) {
    if (argc < 2) {
        std::cerr << "usage: gate_cpp <probe:size:mode,...>\n";
        return 2;
    }
    Gate gate;
    gate.default_threads = cv::getNumThreads();
    add_filters(gate.probes);
    add_geometry(gate.probes);
    add_analysis(gate.probes);
    gate.sizes = {{"small", pictures(256, 256)}, {"medium", pictures(1920, 1080)}, {"large", pictures(3840, 2160)}};
    double load[1] = {-1.0};
    getloadavg(load, 1);
    std::cout.precision(12);
    std::cout << "{\"opencv_version\": \"" << CV_VERSION << "\", \"threads\": " << gate.default_threads
              << ", \"load_average\": " << load[0] << ", \"cells\": {";
    bool first = true;
    for (const std::string& key : split(argv[1], ','))
        if (measure(gate, key, first)) first = false;
    std::cout << "\n}}\n";
    return 0;
}
