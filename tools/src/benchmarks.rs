//! Benchmark catalog verification and Markdown rendering for `website/docs/benchmarks.md` and tutorial pages.

pub mod tier;

use crate::generate::Page;
use crate::model::{Catalog, Coverage, Entry, Status};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

fn default_faster() -> f64 {
    0.95
}

fn default_slower() -> f64 {
    1.05
}

fn default_gap() -> f64 {
    3.0
}

/// Environment metadata recorded alongside `catalog/benchmarks.json`.
#[derive(Debug, Default, Deserialize)]
pub struct Environment {
    #[serde(default)]
    pub os: String,
    #[serde(default)]
    pub arch: String,
    #[serde(default)]
    pub opencv_version: String,
    #[serde(default)]
    pub rust_profile: String,
    #[serde(default)]
    pub imageproc_version: String,
    /// Where the `oxipix` backend comes from.
    #[serde(default)]
    pub oxipix_source: String,
    /// Threads OpenCV uses by default on the benchmark machine.
    #[serde(default)]
    pub opencv_threads: usize,
    /// Whether OpenCV found an OpenCL device.
    #[serde(default)]
    pub opencv_opencl: bool,
    /// Highest one-minute load average seen during the run (absent in older catalogs).
    #[serde(default)]
    pub max_load_average: Option<f64>,
}

/// From this load average on, a run is indicative only (the adoption gate uses the same limit).
pub const MAX_LOAD: f64 = 10.0;

/// The machine-load line for the benchmark and queue pages, or nothing when the catalog has no load.
pub fn load_line(e: &Environment) -> String {
    match e.max_load_average {
        Some(l) if l >= MAX_LOAD => format!(
            "- **Machine load:** highest load average {l:.0} during the run. A load of {MAX_LOAD:.0} or more makes these numbers indicative only: confirm a gap or a fix on an idle machine before acting on it.\n"
        ),
        Some(l) => format!("- **Machine load:** highest load average {l:.1} during the run.\n"),
        None => String::new(),
    }
}

/// Spread of one timing series (milliseconds), as written by the benchmark harness.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct Stats {
    #[serde(default)]
    pub median: f64,
    #[serde(default)]
    pub mad: f64,
}

impl Stats {
    /// Relative noise floor `2 * MAD / median`: a gap smaller than this is not a real difference.
    pub fn noise(&self) -> f64 {
        if self.median > 0.0 {
            2.0 * self.mad / self.median
        } else {
            0.0
        }
    }
}

/// One measured comparison row across OpenCV, pure Rust, and `oxipix`.
#[derive(Debug, Default, Deserialize)]
pub struct BenchRow {
    pub id: String,
    pub tutorial: String,
    pub section: String,
    pub operation: String,
    pub input: String,
    #[serde(default)]
    pub opencv_ms: Option<f64>,
    #[serde(default)]
    pub rust_ms: Option<f64>,
    #[serde(default)]
    pub oxipix_ms: Option<f64>,
    #[serde(default)]
    pub oxipix_vs_rust: Option<f64>,
    #[serde(default)]
    pub rust_vs_opencv: Option<f64>,
    #[serde(default)]
    pub oxipix_vs_opencv: Option<f64>,
    #[serde(default)]
    pub oxipix_ticket: Option<String>,
    #[serde(default)]
    pub warning_note: Option<String>,
    /// OpenCV timed with a freshly allocated output, comparable with the Rust snippets.
    #[serde(default)]
    pub opencv_fresh_ms: Option<f64>,
    /// OpenCV with its default number of threads.
    #[serde(default)]
    pub opencv_mt_ms: Option<f64>,
    #[serde(default)]
    pub rust_opt_ms: Option<f64>,
    #[serde(default)]
    pub oxipix_opt_ms: Option<f64>,
    #[serde(default)]
    pub rust_stats: Option<Stats>,
    #[serde(default)]
    pub oxipix_stats: Option<Stats>,
    /// The `oxipix` kernels on all threads (`parallel` feature).
    #[serde(default)]
    pub oxipix_mt_ms: Option<f64>,
    /// The guide's `opencv` crate example (with the `image` <-> `Mat` copies) on one thread and on all threads.
    #[serde(default)]
    pub opencv_crate_ms: Option<f64>,
    #[serde(default)]
    pub opencv_crate_mt_ms: Option<f64>,
    /// `ok`, `mismatch` (backends do different work) or `n/a`.
    #[serde(default)]
    pub parity: String,
}

/// Deserialized `catalog/benchmarks.json`.
#[derive(Debug, Deserialize)]
pub struct Benchmarks {
    /// Ratio against OpenCV up to which a backend counts as faster.
    #[serde(default = "default_faster")]
    pub faster_tier: f64,
    /// Ratio above which it counts as slower.
    #[serde(default = "default_slower")]
    pub slower_tier: f64,
    /// Ratio from which the gap needs an explanation.
    #[serde(default = "default_gap")]
    pub gap_tier: f64,
    #[serde(default)]
    pub environment: Environment,
    #[serde(default)]
    pub benchmarks: Vec<BenchRow>,
    /// Small, medium and big pictures for the kernels where size and threads matter.
    #[serde(default)]
    pub size_sweep: Vec<BenchRow>,
}

impl Default for Benchmarks {
    fn default() -> Self {
        Self {
            faster_tier: default_faster(),
            slower_tier: default_slower(),
            gap_tier: default_gap(),
            environment: Environment::default(),
            benchmarks: Vec::new(),
            size_sweep: Vec::new(),
        }
    }
}

/// Returns true if `ticket` has the canonical `OXI-<digits>` shape.
pub fn valid_ticket(ticket: &str) -> bool {
    let Some(num) = ticket.strip_prefix("OXI-") else {
        return false;
    };
    !num.is_empty() && num.chars().all(|c| c.is_ascii_digit())
}

fn has_oxipix(entry: &Entry) -> bool {
    entry.crates.iter().any(|c| c == "oxipix")
}

fn row_problems<'a>(
    bench: &'a Benchmarks,
    known: &BTreeSet<&str>,
    by_tutorial: &mut BTreeSet<&'a str>,
    oxipix_measured: &mut BTreeSet<&'a str>,
) -> Vec<String> {
    let mut out = Vec::new();
    for row in &bench.benchmarks {
        by_tutorial.insert(row.tutorial.as_str());
        if row.oxipix_ms.is_some() {
            oxipix_measured.insert(row.tutorial.as_str());
        }
        if !known.contains(row.tutorial.as_str()) {
            out.push(format!(
                "benchmark row {} references unknown tutorial {}",
                row.id, row.tutorial
            ));
        }
        if tier::needs_note(row, bench) && tier::note(row).is_none() {
            out.push(format!(
                "benchmark row {} is far behind without a warning_note",
                row.id
            ));
        }
    }
    out
}

fn coverage_problems(
    coverage: &Coverage,
    by_tutorial: &BTreeSet<&str>,
    oxipix_measured: &BTreeSet<&str>,
) -> Vec<String> {
    let mut out = Vec::new();
    for (id, entry) in &coverage.tutorials {
        if let Some(ticket) = entry.oxipix_ticket.as_deref()
            && !valid_ticket(ticket)
        {
            out.push(format!("tutorial {id} has invalid oxipix_ticket {ticket}"));
        }
        if !matches!(entry.status, Status::Covered | Status::Partial) {
            continue;
        }
        if !by_tutorial.contains(id.as_str()) {
            out.push(format!(
                "tutorial {id} is {} but has no entry in catalog/benchmarks.json",
                entry.status.label()
            ));
        }
        let has_ticket = entry.oxipix_ticket.as_deref().is_some_and(valid_ticket);
        if !has_oxipix(entry) && !has_ticket {
            out.push(format!(
                "tutorial {id} lacks oxipix and has no oxipix_ticket"
            ));
        }
        if oxipix_measured.contains(id.as_str()) && !has_oxipix(entry) {
            out.push(format!(
                "tutorial {id} has measured oxipix_ms in catalog/benchmarks.json but omits oxipix in catalog/coverage"
            ));
        }
    }
    out
}

/// Checks parity between `catalog/coverage/*.yaml` and `catalog/benchmarks.json`.
pub fn problems(catalog: &Catalog, coverage: &Coverage, bench: &Benchmarks) -> Vec<String> {
    let known: BTreeSet<&str> = catalog.tutorials.iter().map(|t| t.id.as_str()).collect();
    let (mut by_tutorial, mut oxipix_measured) = (BTreeSet::new(), BTreeSet::new());
    let mut out = row_problems(bench, &known, &mut by_tutorial, &mut oxipix_measured);
    out.extend(coverage_problems(coverage, &by_tutorial, &oxipix_measured));
    out
}

pub(crate) fn fmt_ms(ms: Option<f64>) -> String {
    ms.map_or_else(|| "—".into(), |v| format!("{v:.3} ms"))
}

pub(crate) fn oxi_cell(r: &BenchRow) -> String {
    match (r.oxipix_ms, r.oxipix_ticket.as_deref()) {
        (Some(_), _) => fmt_ms(r.oxipix_ms),
        (None, Some(t)) => format!("— ({t})"),
        (None, None) => "—".into(),
    }
}

/// Makes `text` safe inside a Markdown/MDX table cell: `|` would end the cell and a bare `<` would start a JSX tag.
pub(crate) fn clean(text: &str) -> String {
    text.replace('|', "\\|").replace('<', "&lt;")
}

/// The environment line for the `oxipix` backend, or nothing when the catalog has none.
fn source_line(source: &str) -> String {
    if source.is_empty() {
        String::new()
    } else {
        format!("- **oxipix source:** {source}\n")
    }
}

/// Renders the tutorial's per-page performance table and automatic divergence warning, if any.
pub fn tutorial_section(tutorial_id: &str, bench: &Benchmarks) -> String {
    let rows: Vec<&BenchRow> = bench
        .benchmarks
        .iter()
        .filter(|r| r.tutorial == tutorial_id)
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    let mut lines = vec![
        "\n## Performance comparison\n".to_string(),
        format!("{}\n", tier::LEGEND),
        format!("| {} |", tier::HEADER),
        "|---|---|---|---|---|---|---|".to_string(),
    ];
    lines.extend(
        rows.iter()
            .map(|r| format!("| {} |", tier::cells(r, bench, "className"))),
    );
    lines.extend(tier::notes(&rows, bench));
    lines.push(String::new());
    lines.join("\n")
}

/// Renders the site-wide `website/docs/benchmarks.md` reference page.
pub fn page(catalog: &Catalog, bench: &Benchmarks) -> Page {
    let titles: BTreeMap<&str, &str> = catalog
        .tutorials
        .iter()
        .map(|t| (t.id.as_str(), t.title.as_str()))
        .collect();
    let e = &bench.environment;
    let mut lines = vec![
        "---\ntitle: Performance benchmarks\n---\n".into(),
        "Every implemented tutorial measured with native **OpenCV** (C++), the Rust **`opencv`** crate, **`oxipix`** and the pure-Rust snippet (`image` + `imageproc`).\n".into(),
        format!("{}\n", tier::LEGEND),
        format!(
            "- **Host / profile:** {} {} (`cargo run --{}`)\n- **OpenCV:** {}\n- **Crates:** `imageproc` {}\n{}{}",
            e.os, e.arch, e.rust_profile, e.opencv_version, e.imageproc_version, source_line(&e.oxipix_source), load_line(e)
        ),
        format!("| Tutorial | {} | Notes |", tier::HEADER),
        "|---|---|---|---|---|---|---|---|---|".into(),
    ];
    for r in &bench.benchmarks {
        let title = titles
            .get(r.tutorial.as_str())
            .copied()
            .unwrap_or(&r.tutorial);
        let link = format!(
            "[{}](opencv/{}/{}.mdx)",
            clean(title),
            r.section,
            r.tutorial
        );
        lines.push(format!(
            "| {link} | {} | {} |",
            tier::cells(r, bench, "class"),
            clean(tier::note(r).unwrap_or("—"))
        ));
    }
    let summary = crate::perf_queue::summary(&crate::perf_queue::build(bench, &Default::default()));
    Page {
        path: "docs/benchmarks.md".into(),
        content: format!("{}\n\n{summary}", lines.join("\n")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::fixtures::{catalog, coverage};
    use rstest::rstest;

    #[rstest]
    #[case("", "")]
    #[case("git branch x", "- **oxipix source:** git branch x\n")]
    fn the_oxipix_source_line_is_optional(#[case] source: &str, #[case] want: &str) {
        assert_eq!(source_line(source), want);
    }

    #[rstest]
    #[case(None, None)]
    #[case(Some(3.2), Some("highest load average 3.2 during the run."))]
    #[case(Some(88.0), Some("indicative only"))]
    fn the_load_line_flags_a_busy_machine(#[case] load: Option<f64>, #[case] want: Option<&str>) {
        let line = load_line(&Environment {
            max_load_average: load,
            ..Environment::default()
        });
        match want {
            Some(w) => assert!(line.contains(w), "{line}"),
            None => assert!(line.is_empty()),
        }
    }

    #[rstest]
    #[case("a | b", "a \\| b")]
    #[case("<= 32 bits", "&lt;= 32 bits")]
    #[case("plain", "plain")]
    fn table_cells_are_escaped(#[case] text: &str, #[case] want: &str) {
        assert_eq!(clean(text), want);
    }

    #[rstest]
    #[case(0.0, 1.0, 0.0)]
    #[case(1.0, 0.1, 0.2)]
    fn noise_is_twice_the_relative_mad(#[case] median: f64, #[case] mad: f64, #[case] want: f64) {
        assert!((Stats { median, mad }.noise() - want).abs() < 1e-9);
    }

    fn sample_row(
        id: &str,
        tut: &str,
        r: Option<f64>,
        o: Option<f64>,
        note: Option<&str>,
    ) -> BenchRow {
        let ratio = match (r, o) {
            (Some(rv), Some(ov)) if rv > 0.0 => Some(ov / rv),
            _ => None,
        };
        BenchRow {
            id: id.into(),
            tutorial: tut.into(),
            section: "core".into(),
            operation: "op | 1".into(),
            input: "4x4".into(),
            opencv_ms: Some(0.1),
            rust_ms: r,
            oxipix_ms: o,
            oxipix_vs_rust: ratio,
            rust_vs_opencv: r.map(|v| v / 0.1),
            oxipix_vs_opencv: o.map(|v| v / 0.1),
            oxipix_ticket: None,
            warning_note: note.map(str::to_string),
            ..BenchRow::default()
        }
    }

    #[rstest]
    #[case("OXI-87", true)]
    #[case("OXI-1", true)]
    #[case("OXI-", false)]
    #[case("OXI-abc", false)]
    #[case("DEN-1", false)]
    fn ticket_validation(#[case] s: &str, #[case] ok: bool) {
        assert_eq!(valid_ticket(s), ok);
    }

    #[test]
    fn problems_detect_missing_and_divergent_rows() {
        let bench = Benchmarks::default();
        let mut cov = coverage(Status::Covered, &["ndarray"]);
        cov.tutorials.get_mut("tutorial_mat").unwrap().oxipix_ticket = Some("BAD".into());
        let found = problems(&catalog(), &cov, &bench);
        assert!(found.iter().any(|p| p.contains("invalid oxipix_ticket")));
        assert!(
            found
                .iter()
                .any(|p| p.contains("no entry in catalog/benchmarks.json"))
        );
        assert!(found.iter().any(|p| p.contains("no oxipix_ticket")));

        let div_bench = Benchmarks {
            benchmarks: vec![sample_row("x", "unknown", Some(1.0), Some(5.0), None)],
            ..Benchmarks::default()
        };
        let found2 = problems(&catalog(), &cov, &div_bench);
        assert!(
            found2
                .iter()
                .any(|p| p.contains("unknown tutorial unknown"))
        );
        assert!(found2.iter().any(|p| p.contains("without a warning_note")));

        let mut stale = coverage(Status::Covered, &["image"]);
        stale
            .tutorials
            .get_mut("tutorial_mat")
            .unwrap()
            .oxipix_ticket = Some("OXI-91".into());
        let measured = Benchmarks {
            benchmarks: vec![sample_row("d", "tutorial_mat", Some(1.0), Some(1.1), None)],
            ..Benchmarks::default()
        };
        assert!(
            problems(&catalog(), &stale, &measured)
                .iter()
                .any(|p| p.contains("omits oxipix in catalog/coverage"))
        );
    }

    #[test]
    fn valid_oxipix_entry_has_no_problems() {
        let cov = coverage(Status::Covered, &["oxipix"]);
        let row = BenchRow {
            oxipix_vs_opencv: Some(25.0),
            ..sample_row(
                "ok",
                "tutorial_mat",
                Some(1.0),
                Some(1.0),
                Some("slow vs ocv"),
            )
        };
        let bench = Benchmarks {
            benchmarks: vec![row],
            ..Benchmarks::default()
        };
        assert!(problems(&catalog(), &cov, &bench).is_empty());
    }

    #[test]
    fn renders_page_and_tutorial_section_with_warning() {
        let row = sample_row("s", "tutorial_mat", Some(1.0), Some(5.0), Some("too slow"));
        assert!(
            page(
                &catalog(),
                &Benchmarks {
                    benchmarks: vec![sample_row("g", "tutorial_mat", None, Some(0.5), None)],
                    ..Benchmarks::default()
                }
            )
            .content
            .contains("<span class=\"perf-gap\">5.00x</span>")
        );
        let plain = BenchRow {
            oxipix_ms: None,
            rust_ms: None,
            opencv_ms: None,
            oxipix_ticket: None,
            warning_note: None,
            oxipix_vs_rust: None,
            rust_vs_opencv: None,
            oxipix_vs_opencv: None,
            ..sample_row("p", "plain", None, None, None)
        };
        let missing = BenchRow {
            oxipix_ms: None,
            oxipix_ticket: Some("OXI-88".into()),
            ..sample_row("m", "other", Some(1.0), None, None)
        };
        let bench = Benchmarks {
            benchmarks: vec![row, plain, missing],
            ..Benchmarks::default()
        };
        assert_eq!(tutorial_section("absent", &bench), "");
        assert!(!tutorial_section("plain", &bench).contains(":::"));
        let sec = tutorial_section("tutorial_mat", &bench);
        assert!(
            sec.contains("## Performance comparison")
                && sec.contains(":::danger 3x or more slower than OpenCV")
                && sec.contains("`opencv` crate")
                && sec.contains("too slow")
        );
        let p = page(&catalog(), &bench);
        assert!(
            p.path == "docs/benchmarks.md"
                && p.content.contains("— (OXI-88)")
                && p.content.contains("| — | — | — |")
                && p.content.contains("op \\| 1")
        );
    }
}
