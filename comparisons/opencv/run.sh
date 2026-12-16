#!/usr/bin/env bash
# Builds the native OpenCV benchmark, runs the default and the optimised Rust builds, and merges them
# into catalog/benchmarks.json. Usage: ./run.sh [output.json]
#        ./run.sh gate [output.json]   only the adoption-gate probes, written to catalog/perf_gate.json
#        (CVG_GATE_SIZES, CVG_GATE_OPS, CVG_GATE_ROUNDS shorten it; check `uptime`: the gate wants a load under 10)
#        ./run.sh chain                prints the tables of the "When the GPU wins" page (needs a GPU, a load under 10)
#        CVG_SMOKE=1 ./run.sh /tmp/x.json   one sample per series, only to check that the harness runs
set -euo pipefail
cd "$(dirname "$0")"
mode=full
if [ "${1:-}" = "gate" ] || [ "${1:-}" = "chain" ]; then mode="$1"; shift; fi
out="${1:-../../catalog/benchmarks.json}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
export PKG_CONFIG_PATH="${PKG_CONFIG_PATH:-/opt/homebrew/opt/opencv/lib/pkgconfig}"
# The `opencv` crate needs clang to generate its bindings and the OpenCV libraries at run time.
export LIBCLANG_PATH="${LIBCLANG_PATH:-/opt/homebrew/opt/llvm/lib}"
export DYLD_FALLBACK_LIBRARY_PATH="${DYLD_FALLBACK_LIBRARY_PATH:-/opt/homebrew/opt/opencv/lib:/opt/homebrew/opt/llvm/lib}"

if [ "$mode" = gate ]; then
  out="${1:-../../catalog/perf_gate.json}"
  clang++ -O3 -std=c++17 gate.cpp $(pkg-config --cflags --libs opencv5) -o "$work/gate_cpp"
  cargo run --release -q -- gate "$work/gate_cpp" "$out"
  exit 0
fi
if [ "$mode" = chain ]; then
  cargo run --release -q -- chain
  exit 0
fi
# Highest one-minute load average over the run, handed to the Rust runner (environment.max_load_average).
load() { sysctl -n vm.loadavg 2>/dev/null | awk '{print $2}'; }
peak() { awk -v a="${CVG_MAX_LOAD:-0}" -v b="$(load)" 'BEGIN { print (b > a ? b : a) }'; }
export CVG_MAX_LOAD="$(peak)"
clang++ -O3 -std=c++17 bench.cpp $(pkg-config --cflags --libs opencv5) -o "$work/bench_cpp"
"$work/bench_cpp" ../../snippets/assets > "$work/opencv.json"
CVG_MAX_LOAD="$(peak)"

# Optimised build first: fat LTO, one codegen unit, host CPU.
CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 CARGO_PROFILE_RELEASE_PANIC=abort \
RUSTFLAGS="-C target-cpu=native" \
  cargo run --release -q --target-dir "$work/target-opt" -- "$work/opencv.json" "$work/opt.json"

CVG_MAX_LOAD="$(peak)"
cargo run --release -q -- "$work/opencv.json" "$out" "$work/opt.json"
