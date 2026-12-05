//! The adoption gate of oxipix (ADR-0006) as a command: `cvg-tools perf-gate`.
//!
//! An operation passes when `r = oxipix / OpenCV` (lower quartile of the interleaved rounds) is at most 1.05 in all
//! six cells: small, medium and large pictures, one thread against `cv::setNumThreads(1)` and all threads against
//! OpenCV's defaults. A first result in `(1.05, 1.10]` must be measured again, and the second result decides. An
//! unmeasured cell, or one whose two sides produced different output, cannot show that the gate is met. A run with
//! a load average of 10 or more, or with fewer than nine rounds, is indicative and never passes.

use crate::load::at;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::Path;

/// The size classes and thread modes every gated probe needs a cell for.
pub const SIZES: [&str; 3] = ["small", "medium", "large"];
pub const MODES: [&str; 2] = ["one", "all"];
/// The highest passing ratio.
const PASS: f64 = 1.05;
/// The highest first ratio that is measured again rather than failed.
const RERUN: f64 = 1.10;
const MAX_LOAD: f64 = 10.0;
const MIN_ROUNDS: usize = 9;

/// One side of a cell in `catalog/perf_gate.json`.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Timing {
    /// Lower quartile of the round medians.
    pub time: f64,
    /// Median absolute deviation of the round medians (shown, not judged).
    #[serde(default)]
    pub mad: f64,
}

#[derive(Debug, Default, Deserialize)]
pub struct Cell {
    pub op: String,
    pub size: String,
    pub mode: String,
    #[serde(default)]
    pub oxipix: Option<Timing>,
    #[serde(default)]
    pub opencv: Option<Timing>,
    #[serde(default)]
    pub parity: String,
    /// Set when the cell was run again.
    #[serde(default)]
    pub first_r: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
pub struct Environment {
    #[serde(default)]
    pub max_load_average: f64,
    #[serde(default)]
    pub rounds: usize,
    #[serde(default)]
    pub opencv_threads: usize,
    #[serde(default)]
    pub rust_threads: usize,
    #[serde(default)]
    pub oxipix_source: String,
}

impl Environment {
    /// True when the run may not decide a release.
    fn indicative(&self) -> bool {
        self.max_load_average >= MAX_LOAD || self.rounds < MIN_ROUNDS
    }
}

#[derive(Debug, Default, Deserialize)]
pub struct GateData {
    #[serde(default)]
    pub environment: Environment,
    #[serde(default)]
    pub cells: Vec<Cell>,
}

/// An operation of `catalog/perf_gate.yaml`.
#[derive(Debug, Deserialize)]
pub struct GatedOp {
    pub name: String,
    /// Probe ids in `catalog/perf_gate.json`; the operation needs all six cells of each.
    pub probes: Vec<String>,
    #[serde(default = "yes")]
    pub gated: bool,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Deserialize)]
struct GateList {
    operations: Vec<GatedOp>,
}

/// Verdict of one cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict {
    Pass,
    /// A first result in `(1.05, 1.10]` that has not been measured again.
    Rerun,
    Fail,
    /// The two sides produced different output.
    Mismatch,
    Missing,
}

impl Verdict {
    pub fn passes(self) -> bool {
        self == Self::Pass
    }

    fn label(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Rerun => "RERUN",
            Self::Fail => "FAIL",
            Self::Mismatch => "MISMATCH",
            Self::Missing => "MISSING",
        }
    }
}

/// Relative MAD of a series (`mad / time`), zero for an empty one.
fn relative_mad(t: Timing) -> f64 {
    if t.time > 0.0 { t.mad / t.time } else { 0.0 }
}

/// The ratio `r` and verdict of a cell.
pub fn judge(cell: &Cell) -> (Option<f64>, Verdict) {
    let both = cell.oxipix.zip(cell.opencv);
    let Some((oxipix, opencv)) = both.filter(|(a, b)| a.time > 0.0 && b.time > 0.0) else {
        return (None, Verdict::Missing);
    };
    let r = oxipix.time / opencv.time;
    let verdict = if cell.parity == "mismatch" {
        Verdict::Mismatch
    } else if r <= PASS {
        Verdict::Pass
    } else if r <= RERUN && cell.first_r.is_none() {
        Verdict::Rerun
    } else {
        Verdict::Fail
    };
    (Some(r), verdict)
}

/// Looks up a cell.
fn find<'a>(data: &'a GateData, op: &str, size: &str, mode: &str) -> Option<&'a Cell> {
    data.cells
        .iter()
        .find(|c| c.op == op && c.size == size && c.mode == mode)
}

/// The outcome of the gate: the printable table and whether every gated operation passes.
pub struct Report {
    pub text: String,
    pub passed: bool,
}

fn header(env: &Environment) -> String {
    let mut text = format!(
        "Adoption gate (r = oxipix / OpenCV, CPU time on one thread, wall clock on all; OpenCV threads {}, oxipix threads {}, {} rounds, highest load average {:.1})\noxipix: {}\n",
        env.opencv_threads, env.rust_threads, env.rounds, env.max_load_average, env.oxipix_source,
    );
    if env.indicative() {
        text.push_str(
            "WARNING: load average of 10 or more, or fewer than 9 rounds: these numbers are indicative only.\n",
        );
    }
    text
}

/// One table line and its verdict.
fn row(data: &GateData, probe: &str, size: &str, mode: &str) -> (String, Verdict) {
    let cell = find(data, probe, size, mode);
    let (r, verdict) = cell.map_or((None, Verdict::Missing), judge);
    let mad =
        |t: Option<Timing>| t.map_or("-".into(), |t| format!("{:.1}%", 100.0 * relative_mad(t)));
    let r = r.map_or("-".into(), |r| format!("{r:.2}x"));
    let again = cell
        .and_then(|c| c.first_r)
        .map_or(String::new(), |f| format!(" (run again, first {f:.2}x)"));
    let line = format!(
        "  {size:<8} {mode:<5} {r:>7} {:>9} {:>9}  {}{again}",
        mad(cell.and_then(|c| c.oxipix)),
        mad(cell.and_then(|c| c.opencv)),
        verdict.label()
    );
    (line, verdict)
}

/// Appends the table of one probe and returns how many of its cells do not pass.
fn table(text: &mut String, data: &GateData, probe: &str, sizes: &[&str]) -> usize {
    let _ = writeln!(
        text,
        "  {:<8} {:<5} {:>7} {:>9} {:>9}  verdict",
        "size", "mode", "r", "mad ox", "mad ocv"
    );
    let mut failing = 0;
    for size in sizes {
        for mode in MODES {
            let (line, verdict) = row(data, probe, size, mode);
            let _ = writeln!(text, "{line}");
            failing += usize::from(!verdict.passes());
        }
    }
    failing
}

/// The closing line.
fn verdict(failing: &BTreeMap<&str, usize>, indicative: bool, partial: bool) -> String {
    if !failing.is_empty() {
        let list: Vec<String> = failing
            .iter()
            .map(|(n, c)| format!("{n} ({c} cells)"))
            .collect();
        format!("\nGate FAILED: {}\n", list.join(", "))
    } else if indicative {
        "\nGate NOT DECIDED: every cell passes, but the run is indicative only.\n".into()
    } else if partial {
        "\nGate: every gated operation passes for the sizes asked (partial, not a release verdict).\n"
            .into()
    } else {
        "\nGate: every gated operation passes.\n".into()
    }
}

/// Judges every listed operation. `sizes` limits the expected size classes (all three when empty).
pub fn evaluate(data: &GateData, ops: &[GatedOp], sizes: &[&str]) -> Report {
    let partial = !sizes.is_empty();
    let sizes = if partial { sizes } else { &SIZES };
    let mut text = header(&data.environment);
    let mut failing: BTreeMap<&str, usize> = BTreeMap::new();
    for op in ops {
        let note = if op.gated { "" } else { " (not gated)" };
        for probe in &op.probes {
            let _ = writeln!(text, "\n{} [{probe}]{note}", op.name);
            let bad = table(&mut text, data, probe, sizes);
            if op.gated && bad > 0 {
                *failing.entry(&op.name).or_default() += bad;
            }
        }
    }
    let indicative = data.environment.indicative();
    text.push_str(&verdict(&failing, indicative, partial));
    Report {
        text,
        passed: failing.is_empty() && !indicative,
    }
}

/// Loads `catalog/perf_gate.yaml`.
fn load_ops(root: &Path) -> Result<Vec<GatedOp>, String> {
    let path = root.join("catalog/perf_gate.yaml");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let list: GateList =
        serde_yaml_ng::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(list.operations)
}

/// `cvg-tools perf-gate [--sizes small,medium] [path/to/perf_gate.json]`: prints the table; an error carries the
/// table when a gated cell fails or is missing, so the exit code is non-zero.
pub fn run(args: &[String], root: &Path) -> Result<String, String> {
    let mut sizes: Vec<&str> = Vec::new();
    let mut file = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--sizes" {
            sizes = iter
                .next()
                .ok_or("--sizes needs a list")?
                .split(',')
                .collect();
        } else {
            file = Some(arg.as_str());
        }
    }
    let path = file.map_or_else(|| root.join("catalog/perf_gate.json"), |f| root.join(f));
    let text = fs::read_to_string(&path).map_err(|e| {
        format!(
            "{}: {e} (run comparisons/opencv/run.sh gate)",
            path.display()
        )
    })?;
    let data: GateData = serde_json::from_str(&text).map_err(at(&path))?;
    let report = evaluate(&data, &load_ops(root)?, &sizes);
    if report.passed {
        Ok(report.text)
    } else {
        Err(report.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::{fixture, rstest};

    fn t(time: f64) -> Option<Timing> {
        Some(Timing { time, mad: 0.01 })
    }

    fn cell(op: &str, size: &str, mode: &str, ox: f64) -> Cell {
        Cell {
            op: op.into(),
            size: size.into(),
            mode: mode.into(),
            oxipix: t(ox),
            opencv: t(1.0),
            parity: "ok".into(),
            first_r: None,
        }
    }

    #[rstest]
    #[case(0.8, "ok", None, Verdict::Pass)]
    #[case(1.05, "ok", None, Verdict::Pass)]
    #[case(1.07, "ok", None, Verdict::Rerun)]
    #[case(1.07, "ok", Some(1.08), Verdict::Fail)]
    #[case(1.04, "ok", Some(1.08), Verdict::Pass)]
    #[case(1.11, "ok", None, Verdict::Fail)]
    #[case(0.5, "mismatch", None, Verdict::Mismatch)]
    fn cells_are_judged_by_ratio_rerun_and_parity(
        #[case] ox: f64,
        #[case] parity: &str,
        #[case] first_r: Option<f64>,
        #[case] want: Verdict,
    ) {
        let c = Cell {
            parity: parity.into(),
            first_r,
            ..cell("a", "small", "one", ox)
        };
        assert_eq!(judge(&c).1, want);
    }

    #[rstest]
    #[case(None, t(1.0))]
    #[case(t(1.0), None)]
    #[case(t(1.0), t(0.0))]
    fn a_cell_without_both_times_is_missing(
        #[case] oxipix: Option<Timing>,
        #[case] opencv: Option<Timing>,
    ) {
        let c = Cell {
            oxipix,
            opencv,
            ..Cell::default()
        };
        assert_eq!(judge(&c).1, Verdict::Missing);
        assert_eq!(
            relative_mad(Timing {
                time: 0.0,
                mad: 1.0
            }),
            0.0
        );
    }

    fn full(ox: f64) -> Vec<Cell> {
        SIZES
            .iter()
            .flat_map(|s| MODES.map(|m| cell("gaussian", s, m, ox)))
            .collect()
    }

    #[fixture]
    fn ops(#[default(true)] gated: bool) -> Vec<GatedOp> {
        vec![GatedOp {
            name: "blur".into(),
            probes: vec!["gaussian".into()],
            gated,
        }]
    }

    fn data(cells: Vec<Cell>) -> GateData {
        GateData {
            environment: Environment {
                rounds: 9,
                ..Environment::default()
            },
            cells,
        }
    }

    /// Six cells that pass.
    #[fixture]
    fn passing() -> Vec<Cell> {
        full(0.9)
    }

    #[rstest]
    fn six_passing_cells_pass(passing: Vec<Cell>, ops: Vec<GatedOp>) {
        let report = evaluate(&data(passing), &ops, &[]);
        assert!(report.passed && report.text.contains("every gated operation passes."));
    }

    #[rstest]
    fn one_failing_cell_fails_a_gated_operation_only(
        #[from(passing)] mut cells: Vec<Cell>,
        #[from(ops)] gated: Vec<GatedOp>,
        #[from(ops)]
        #[with(false)]
        ungated: Vec<GatedOp>,
    ) {
        cells[3] = cell("gaussian", "medium", "all", 2.0);
        cells[3].first_r = Some(1.09);
        let report = evaluate(&data(cells), &gated, &[]);
        assert!(!report.passed && report.text.contains("blur (1 cells)"));
        assert!(report.text.contains("first 1.09x"));
        assert!(evaluate(&data(full(2.0)), &ungated, &[]).passed);
    }

    #[rstest]
    fn a_missing_cell_fails_unless_the_size_is_not_expected(
        #[from(passing)] mut cells: Vec<Cell>,
        ops: Vec<GatedOp>,
    ) {
        cells.retain(|c| c.size != "large");
        let d = data(cells);
        let all = evaluate(&d, &ops, &[]);
        assert!(!all.passed && all.text.contains("MISSING"));
        let some = evaluate(&d, &ops, &["small", "medium"]);
        assert!(some.passed && some.text.contains("partial"));
    }

    #[rstest]
    fn the_table_names_borderline_and_mismatching_cells(
        #[from(passing)] mut cells: Vec<Cell>,
        ops: Vec<GatedOp>,
    ) {
        cells[0] = cell("gaussian", "small", "one", 1.07);
        cells[1].parity = "mismatch".into();
        let text = evaluate(&data(cells), &ops, &[]).text;
        assert!(
            text.contains("RERUN") && text.contains("MISMATCH"),
            "{text}"
        );
    }

    #[rstest]
    #[case(40.0, 9)]
    #[case(1.0, 3)]
    fn an_indicative_run_never_passes(
        #[case] load: f64,
        #[case] rounds: usize,
        passing: Vec<Cell>,
        ops: Vec<GatedOp>,
    ) {
        let mut d = data(passing);
        d.environment.max_load_average = load;
        d.environment.rounds = rounds;
        let report = evaluate(&d, &ops, &[]);
        assert!(!report.passed && report.text.contains("NOT DECIDED"));
    }

    #[rstest]
    #[case(None)]
    #[case(Some("operations: ["))]
    fn an_unreadable_operation_list_is_an_error(#[case] yaml: Option<&str>) {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("catalog")).unwrap();
        if let Some(text) = yaml {
            fs::write(dir.path().join("catalog/perf_gate.yaml"), text).unwrap();
        }
        assert!(load_ops(dir.path()).unwrap_err().contains("perf_gate.yaml"));
    }

    #[test]
    fn run_reads_the_files_and_reports_failure_as_an_error() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("catalog")).unwrap();
        fs::write(
            dir.path().join("catalog/perf_gate.yaml"),
            "operations:\n  - {name: blur, probes: [gaussian]}\n",
        )
        .unwrap();
        let line = |size: &str, mode: &str, ox: f64| {
            format!(
                r#"{{"op":"gaussian","size":"{size}","mode":"{mode}","oxipix":{{"time":{ox}}},"opencv":{{"time":1.0}}}}"#
            )
        };
        let write = |ox: f64| {
            let all: Vec<String> = SIZES
                .iter()
                .flat_map(|s| MODES.map(|m| line(s, m, ox)))
                .collect();
            let json = format!(
                r#"{{"environment":{{"rounds":9}},"cells":[{}]}}"#,
                all.join(",")
            );
            fs::write(dir.path().join("catalog/perf_gate.json"), json).unwrap();
        };
        write(0.5);
        assert!(run(&[], dir.path()).unwrap().contains("passes"));
        write(2.0);
        assert!(run(&[], dir.path()).unwrap_err().contains("Gate FAILED"));
        assert!(run(&["--sizes".into()], dir.path()).is_err());
        let sizes = ["--sizes".to_string(), "small".to_string()];
        assert!(run(&sizes, dir.path()).unwrap_err().contains("Gate FAILED"));
        assert!(run(&["nope.json".into()], dir.path()).is_err());
    }
}
