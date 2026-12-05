//! The adoption gate of oxipix (ADR-0006): `oxipix` against OpenCV on procedural pictures at small (256x256),
//! medium (1920x1080) and large (3840x2160) sizes, in two modes: one thread against `cv::setNumThreads(1)` (process
//! CPU time) and all threads against OpenCV's default threads (wall clock).
//!
//! Rounds are interleaved: the OpenCV binary (`gate.cpp`) measures every cell, then this process does, nine times.
//! Each side's time is the lower quartile of its round medians. Cells with `1.05 < r <= 1.10` are measured again,
//! once, and the second result decides. The result is `catalog/perf_gate.json`, judged by `cvg-tools perf-gate`.
//!
//! `CVG_GATE_ROUNDS`, `CVG_GATE_SIZES` and `CVG_GATE_OPS` (comma separated) shorten a run; a run with fewer than
//! nine rounds is labelled indicative by the judge.

mod pictures;
mod probes;
mod sample;

use crate::measure::{Digest, parity};
use crate::next::{Threads, pool};
use pictures::{Pictures, pictures};
use probes::{PROBES, Probe};
use sample::{Clock, median, sample};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

/// `(name, width, height)`.
const SIZES: [(&str, u32, u32); 3] = [
    ("small", 256, 256),
    ("medium", 1920, 1080),
    ("large", 3840, 2160),
];
const MODES: [&str; 2] = ["one", "all"];
const ROUNDS: usize = 9;
/// A first result in `(PASS, RERUN]` is measured again.
const PASS: f64 = 1.05;
const RERUN: f64 = 1.10;
/// Pause between cells, so that the previous cell's worker threads are asleep.
const SETTLE: Duration = Duration::from_millis(5);

/// One cell to measure: an operation at a size in one mode.
struct Target {
    probe: &'static Probe,
    size: (&'static str, u32, u32),
    mode: &'static str,
}

impl Target {
    fn key(&self) -> String {
        format!("{}:{}:{}", self.probe.id, self.size.0, self.mode)
    }
}

/// What `gate.cpp` prints for one round.
#[derive(Deserialize)]
struct OcvRound {
    opencv_version: String,
    threads: usize,
    load_average: f64,
    cells: BTreeMap<String, OcvCell>,
}

#[derive(Clone, Copy, Deserialize)]
struct OcvCell {
    ms: f64,
    w: u32,
    h: u32,
    mean: f64,
}

/// The round medians of one cell.
#[derive(Default)]
struct Series {
    oxipix: Vec<f64>,
    opencv: Vec<f64>,
    digests: (Option<Digest>, Option<Digest>),
}

#[derive(Clone, Serialize)]
struct Timing {
    /// Lower quartile of the round medians, milliseconds.
    time: f64,
    /// Median absolute deviation of the round medians.
    mad: f64,
    rounds: Vec<f64>,
}

/// The lower quartile and spread of the round medians; `None` without any round.
fn summarise(rounds: &[f64]) -> Option<Timing> {
    let mut sorted = rounds.to_vec();
    let middle = median(&mut sorted);
    let mut deviations: Vec<f64> = sorted.iter().map(|v| (v - middle).abs()).collect();
    let at = (sorted.len().checked_sub(1)? as f64 * 0.25).round() as usize;
    Some(Timing {
        time: sorted[at],
        mad: median(&mut deviations),
        rounds: rounds.to_vec(),
    })
}

fn ratio(series: &Series) -> Option<f64> {
    let (ox, ocv) = (summarise(&series.oxipix)?, summarise(&series.opencv)?);
    (ocv.time > 0.0).then(|| ox.time / ocv.time)
}

#[derive(Serialize)]
struct Cell {
    op: &'static str,
    size: &'static str,
    width: u32,
    height: u32,
    /// `one` (CPU time, one thread each) or `all` (wall clock, all threads each).
    mode: &'static str,
    oxipix: Option<Timing>,
    opencv: Option<Timing>,
    /// `ok`, `mismatch` (the two sides did different work) or `n/a`.
    parity: &'static str,
    /// The ratio of the first measurement, when the cell was run again.
    #[serde(skip_serializing_if = "Option::is_none")]
    first_r: Option<f64>,
}

#[derive(Serialize)]
struct Environment {
    os: &'static str,
    arch: &'static str,
    opencv_version: String,
    opencv_threads: usize,
    rust_threads: usize,
    /// Highest one-minute load average seen at the start of a round.
    max_load_average: f64,
    rounds: usize,
    oxipix_source: &'static str,
}

#[derive(Serialize)]
struct Output {
    environment: Environment,
    cells: Vec<Cell>,
}

/// True when the environment variable `name` is unset or lists `item`.
fn listed(list: Option<&str>, item: &str) -> bool {
    list.is_none_or(|l| l.split(',').any(|s| s == item))
}

fn targets(sizes: Option<&str>, ops: Option<&str>) -> Vec<Target> {
    let mut all = Vec::new();
    for size in SIZES.into_iter().filter(|s| listed(sizes, s.0)) {
        for probe in PROBES.iter().filter(|p| listed(ops, p.id)) {
            all.extend(MODES.map(|mode| Target { probe, size, mode }));
        }
    }
    all
}

/// One OpenCV round over `targets`.
fn opencv_round(binary: &Path, targets: &[&Target]) -> OcvRound {
    let keys: Vec<String> = targets.iter().map(|t| t.key()).collect();
    let out = Command::new(binary)
        .arg(keys.join(","))
        .output()
        .expect("run the OpenCV gate binary");
    assert!(
        out.status.success(),
        "the OpenCV gate binary failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).expect("parse the OpenCV round")
}

/// One `oxipix` measurement of `target`, in a pool of one thread or of all of them.
fn oxipix_cell(target: &Target, pics: &Pictures) -> (f64, Option<Digest>) {
    let (threads, clock) = match target.mode {
        "one" => (Threads::One, Clock::Cpu),
        _ => (Threads::All, Clock::Wall),
    };
    let mut op = (target.probe.build)(pics);
    std::thread::sleep(SETTLE);
    pool(threads).install(move || {
        let digest = op(true);
        let ms = sample(clock, || {
            op(false);
        });
        (ms, digest)
    })
}

/// State of a run: the binary, the pictures of every size and what is known about the machine.
struct Runner<'a> {
    binary: &'a Path,
    rounds: usize,
    pictures: BTreeMap<&'static str, Pictures>,
    max_load: f64,
    opencv: (String, usize),
}

impl Runner<'_> {
    /// `rounds` interleaved rounds (OpenCV, then `oxipix`) over `targets`.
    fn measure(&mut self, targets: &[&Target]) -> BTreeMap<String, Series> {
        let mut series: BTreeMap<String, Series> = BTreeMap::new();
        for round in 1..=self.rounds {
            let ocv = opencv_round(self.binary, targets);
            eprintln!(
                "round {round}/{}: {} cells, load average {:.1}",
                self.rounds,
                targets.len(),
                ocv.load_average
            );
            self.max_load = self.max_load.max(ocv.load_average);
            self.opencv = (ocv.opencv_version, ocv.threads);
            for target in targets {
                let (ms, digest) = oxipix_cell(target, &self.pictures[target.size.0]);
                let entry = series.entry(target.key()).or_default();
                entry.oxipix.push(ms);
                entry.digests.0 = digest;
                if let Some(c) = ocv.cells.get(&target.key()) {
                    entry.opencv.push(c.ms);
                    entry.digests.1 = Some(Digest {
                        w: c.w,
                        h: c.h,
                        mean: c.mean,
                    });
                }
            }
        }
        series
    }
}

fn cell(target: &Target, series: &Series, first_r: Option<f64>) -> Cell {
    Cell {
        op: target.probe.id,
        size: target.size.0,
        width: target.size.1,
        height: target.size.2,
        mode: target.mode,
        oxipix: summarise(&series.oxipix),
        opencv: summarise(&series.opencv),
        parity: parity(series.digests.0, series.digests.1),
        first_r,
    }
}

fn needs_rerun(r: f64) -> bool {
    r > PASS && r <= RERUN
}

/// Runs the gate with the OpenCV binary `binary` and writes the result to `out`.
pub fn run(binary: &Path, out: &str) {
    let env = |name: &str| std::env::var(name).ok();
    let targets = targets(
        env("CVG_GATE_SIZES").as_deref(),
        env("CVG_GATE_OPS").as_deref(),
    );
    assert!(!targets.is_empty(), "no probe matches the filters");
    let rounds = env("CVG_GATE_ROUNDS").map_or(ROUNDS, |v| v.parse().expect("a round count"));
    let mut runner = Runner {
        binary,
        rounds: rounds.max(1),
        pictures: SIZES.map(|s| (s.0, pictures(s.1, s.2))).into(),
        max_load: 0.0,
        opencv: (String::new(), 0),
    };
    let all: Vec<&Target> = targets.iter().collect();
    let series = runner.measure(&all);
    let first: BTreeMap<String, f64> = series
        .iter()
        .filter_map(|(k, s)| Some((k.clone(), ratio(s).filter(|&r| needs_rerun(r))?)))
        .collect();
    let again: Vec<&Target> = targets
        .iter()
        .filter(|t| first.contains_key(&t.key()))
        .collect();
    let second = if again.is_empty() {
        BTreeMap::new()
    } else {
        eprintln!("running {} borderline cells again", again.len());
        runner.measure(&again)
    };
    let cells: Vec<Cell> = targets
        .iter()
        .map(|t| {
            let key = t.key();
            let decided = second.get(&key).unwrap_or(&series[&key]);
            cell(t, decided, first.get(&key).copied())
        })
        .collect();
    let output = Output {
        environment: Environment {
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
            opencv_version: runner.opencv.0,
            opencv_threads: runner.opencv.1,
            rust_threads: std::thread::available_parallelism().map_or(1, usize::from),
            max_load_average: runner.max_load,
            rounds: runner.rounds,
            oxipix_source: crate::source::oxipix_next(),
        },
        cells,
    };
    let json = serde_json::to_string_pretty(&output).expect("serialize the gate");
    std::fs::write(out, format!("{json}\n")).expect("write the gate file");
    eprintln!("Wrote {} cells to {out}", output.cells.len());
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn a_side_is_the_lower_quartile_of_its_rounds() {
        let t = summarise(&[9.0, 1.0, 5.0, 3.0, 7.0, 2.0, 8.0, 4.0, 6.0]).unwrap();
        assert_eq!((t.time, t.mad, t.rounds.len()), (3.0, 2.0, 9));
        assert!(summarise(&[]).is_none());
    }

    #[rstest]
    #[case(1.05, false)]
    #[case(1.07, true)]
    #[case(1.10, true)]
    #[case(1.11, false)]
    fn only_borderline_cells_are_run_again(#[case] r: f64, #[case] again: bool) {
        assert_eq!(needs_rerun(r), again);
    }

    #[test]
    fn filters_select_cells() {
        assert_eq!(targets(None, None).len(), PROBES.len() * 6);
        let some = targets(Some("small"), Some("clahe"));
        assert_eq!(some.len(), 2);
        assert_eq!(some[0].key(), "clahe:small:one");
    }
}
