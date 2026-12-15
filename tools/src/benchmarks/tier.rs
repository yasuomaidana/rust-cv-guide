//! OpenCV is the reference of every benchmark: how far a row is from it, the columns both benchmark tables share
//! and the notes under a tutorial's table.

use crate::benchmarks::{BenchRow, Benchmarks, clean, fmt_ms, oxi_cell};

/// Where a backend stands against OpenCV (its time divided by OpenCV's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// At least 5 % faster.
    Faster,
    /// Within 5 %.
    Par,
    /// Slower, but less than 3x.
    Slower,
    /// 3x or more slower.
    Gap,
}

impl Tier {
    /// The tier of a time ratio against the catalog's limits.
    #[must_use]
    pub fn of(ratio: f64, bench: &Benchmarks) -> Self {
        if ratio >= bench.gap_tier {
            Tier::Gap
        } else if ratio > bench.slower_tier {
            Tier::Slower
        } else if ratio > bench.faster_tier {
            Tier::Par
        } else {
            Tier::Faster
        }
    }

    /// The CSS class that colours a ratio of this tier.
    fn class(self) -> Option<&'static str> {
        match self {
            Tier::Faster => Some("perf-faster"),
            Tier::Par => None,
            Tier::Slower => Some("perf-slower"),
            Tier::Gap => Some("perf-gap"),
        }
    }
}

/// The `oxipix` time against OpenCV, or the pure-Rust one for a row `oxipix` does not cover yet.
fn ratio(row: &BenchRow) -> Option<f64> {
    row.oxipix_vs_opencv.or(row.rust_vs_opencv)
}

/// The tier of a row, when it has a ratio.
#[must_use]
pub fn tier(row: &BenchRow, bench: &Benchmarks) -> Option<Tier> {
    ratio(row).map(|r| Tier::of(r, bench))
}

/// How many times faster the pure-Rust snippet is than `oxipix`, when it is the faster of the two.
#[must_use]
pub fn rust_lead(row: &BenchRow) -> Option<f64> {
    match (row.rust_ms, row.oxipix_ms) {
        (Some(rust), Some(oxipix)) if rust > 0.0 && rust < oxipix => Some(oxipix / rust),
        _ => None,
    }
}

/// True when the row must say why: a gap against OpenCV, or a pure-Rust snippet far ahead of `oxipix`.
#[must_use]
pub fn needs_note(row: &BenchRow, bench: &Benchmarks) -> bool {
    tier(row, bench) == Some(Tier::Gap) || rust_lead(row).is_some_and(|l| l >= bench.gap_tier)
}

/// The row's note, when it has a non-blank one.
#[must_use]
pub fn note(row: &BenchRow) -> Option<&str> {
    row.warning_note.as_deref().filter(|n| !n.trim().is_empty())
}

/// The `oxipix / OpenCV` cell; `attribute` is `className` in MDX pages and `class` in Markdown ones.
fn ratio_cell(row: &BenchRow, bench: &Benchmarks, attribute: &str) -> String {
    let Some(value) = row.oxipix_vs_opencv else {
        return "—".into();
    };
    let text = format!("{value:.2}x");
    match Tier::of(value, bench).class() {
        Some(class) => format!("<span {attribute}=\"{class}\">{text}</span>"),
        None => text,
    }
}

/// The header of the columns both benchmark tables share.
pub const HEADER: &str =
    "Operation | Input | OpenCV (C++) | `opencv` crate | oxipix | oxipix / OpenCV | Pure Rust";

/// Says what the colours and the `opencv` crate column mean.
pub const LEGEND: &str = "OpenCV is the reference. The ratio is green when `oxipix` is at least 5% faster than OpenCV, amber when it is more than 5% slower and red from 3x. The `opencv` crate column calls the same OpenCV from Rust, including the copies between `image` buffers and `Mat`s.";

/// The shared cells of one row, without the outer pipes.
#[must_use]
pub fn cells(row: &BenchRow, bench: &Benchmarks, attribute: &str) -> String {
    format!(
        "{} | {} | {} | {} | {} | {} | {}",
        clean(&row.operation),
        clean(&row.input),
        fmt_ms(row.opencv_ms),
        fmt_ms(row.opencv_crate_ms),
        oxi_cell(row),
        ratio_cell(row, bench, attribute),
        fmt_ms(row.rust_ms)
    )
}

/// One admonition listing `items`, or nothing when there are none.
fn admonition(kind: &str, title: &str, items: Vec<String>) -> Vec<String> {
    if items.is_empty() {
        return Vec::new();
    }
    let mut out = vec![String::new(), format!(":::{kind} {title}"), String::new()];
    out.extend(items);
    out.extend([String::new(), ":::".into()]);
    out
}

fn tier_item(row: &BenchRow) -> String {
    let who = if row.oxipix_vs_opencv.is_some() {
        ""
    } else {
        " (pure Rust, `oxipix` has no version yet)"
    };
    let value = ratio(row).unwrap_or_default();
    let why = note(row).map(|n| format!(" {n}")).unwrap_or_default();
    format!(
        "- **{}**{who}: {value:.2}x of OpenCV's time.{why}",
        row.operation
    )
}

/// The line for a row whose pure-Rust snippet beats `oxipix`; the note is repeated only if no tier showed it.
fn lead_item(row: &BenchRow, bench: &Benchmarks) -> Option<String> {
    let lead = rust_lead(row)?;
    let shown = matches!(tier(row, bench), Some(Tier::Slower | Tier::Gap));
    let why = note(row)
        .filter(|_| !shown)
        .map(|n| format!(" {n}"))
        .unwrap_or_default();
    Some(format!(
        "- **{}:** the pure-Rust snippet is {lead:.1}x faster than `oxipix` here.{why}",
        row.operation
    ))
}

/// The notes under a tutorial's table, worst first.
#[must_use]
pub fn notes(rows: &[&BenchRow], bench: &Benchmarks) -> Vec<String> {
    let mut out = Vec::new();
    for (wanted, kind, title) in [
        (Tier::Gap, "danger", "3x or more slower than OpenCV"),
        (Tier::Slower, "warning", "Slower than OpenCV"),
        (Tier::Faster, "tip", "Faster than OpenCV"),
    ] {
        let items = rows
            .iter()
            .filter(|r| tier(r, bench) == Some(wanted))
            .map(|r| tier_item(r))
            .collect();
        out.extend(admonition(kind, title, items));
    }
    let leads = rows.iter().filter_map(|r| lead_item(r, bench)).collect();
    out.extend(admonition("info", "Pure Rust is faster here", leads));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    fn row(oxipix: Option<f64>, rust: Option<f64>, note: Option<&str>) -> BenchRow {
        BenchRow {
            operation: "Blur".into(),
            input: "4x4".into(),
            opencv_ms: Some(1.0),
            opencv_crate_ms: Some(1.1),
            rust_ms: rust,
            oxipix_ms: oxipix,
            oxipix_vs_opencv: oxipix,
            rust_vs_opencv: rust,
            warning_note: note.map(str::to_string),
            ..BenchRow::default()
        }
    }

    #[rstest]
    #[case(0.5, Tier::Faster)]
    #[case(0.95, Tier::Faster)]
    #[case(0.96, Tier::Par)]
    #[case(1.0, Tier::Par)]
    #[case(1.05, Tier::Par)]
    #[case(1.06, Tier::Slower)]
    #[case(2.99, Tier::Slower)]
    #[case(3.0, Tier::Gap)]
    fn the_ratio_decides_the_tier(#[case] ratio: f64, #[case] want: Tier) {
        assert_eq!(Tier::of(ratio, &Benchmarks::default()), want);
    }

    #[rstest]
    #[case(Some(0.5), "<span className=\"perf-faster\">0.50x</span>")]
    #[case(Some(1.0), "1.00x")]
    #[case(Some(2.0), "<span className=\"perf-slower\">2.00x</span>")]
    #[case(Some(4.0), "<span className=\"perf-gap\">4.00x</span>")]
    #[case(None, "—")]
    fn the_ratio_cell_is_coloured(#[case] oxipix: Option<f64>, #[case] want: &str) {
        let cell = ratio_cell(
            &row(oxipix, None, None),
            &Benchmarks::default(),
            "className",
        );
        assert_eq!(cell, want);
    }

    #[rstest]
    #[case(Some(2.0), Some(1.0), Some(2.0))]
    #[case(Some(1.0), Some(2.0), None)]
    #[case(None, Some(1.0), None)]
    fn only_a_faster_snippet_leads(
        #[case] oxipix: Option<f64>,
        #[case] rust: Option<f64>,
        #[case] want: Option<f64>,
    ) {
        assert_eq!(rust_lead(&row(oxipix, rust, None)), want);
    }

    #[rstest]
    #[case(Some(3.0), None, true)]
    #[case(Some(2.0), None, false)]
    #[case(None, Some(3.0), true)]
    #[case(Some(3.0), Some(0.9), true)]
    #[case(Some(0.9), Some(0.3), true)]
    #[case(Some(0.9), Some(0.5), false)]
    fn gaps_and_big_leads_need_a_note(
        #[case] oxipix: Option<f64>,
        #[case] rust: Option<f64>,
        #[case] want: bool,
    ) {
        let r = row(oxipix, rust, None);
        assert_eq!(needs_note(&r, &Benchmarks::default()), want);
    }

    #[rstest]
    #[case(
        Some(0.5),
        Some(1.0),
        ":::tip Faster than OpenCV",
        "0.50x of OpenCV's time."
    )]
    #[case(
        Some(2.0),
        Some(3.0),
        ":::warning Slower than OpenCV",
        "2.00x of OpenCV's time. why"
    )]
    #[case(
        Some(4.0),
        Some(5.0),
        ":::danger 3x or more",
        "4.00x of OpenCV's time. why"
    )]
    #[case(
        None,
        Some(4.0),
        ":::danger 3x or more",
        "(pure Rust, `oxipix` has no version yet)"
    )]
    #[case(
        Some(2.0),
        Some(1.0),
        ":::info Pure Rust is faster here",
        "2.0x faster than `oxipix`"
    )]
    fn each_tier_has_its_admonition(
        #[case] oxipix: Option<f64>,
        #[case] rust: Option<f64>,
        #[case] heading: &str,
        #[case] text: &str,
    ) {
        let note = oxipix.is_none_or(|v| v > 1.0).then_some("why");
        let r = row(oxipix, rust, note);
        let text_of = notes(&[&r], &Benchmarks::default()).join("\n");
        assert!(text_of.contains(heading), "{text_of}");
        assert!(text_of.contains(text), "{text_of}");
    }

    #[test]
    fn parity_is_silent_and_a_note_is_not_repeated() {
        let bench = Benchmarks::default();
        assert!(notes(&[&row(Some(1.0), Some(2.0), Some("why"))], &bench).is_empty());
        let slow_and_beaten = row(Some(2.0), Some(1.0), Some("why"));
        let text = notes(&[&slow_and_beaten], &bench).join("\n");
        assert_eq!(text.matches("why").count(), 1, "{text}");
        let level = row(Some(1.0), Some(0.5), Some("why"));
        assert!(notes(&[&level], &bench).join("\n").contains("here. why"));
    }

    #[test]
    fn the_shared_cells_name_both_opencv_times() {
        let cells = cells(
            &row(Some(2.0), Some(3.0), None),
            &Benchmarks::default(),
            "class",
        );
        assert_eq!(
            cells,
            "Blur | 4x4 | 1.000 ms | 1.100 ms | 2.000 ms | <span class=\"perf-slower\">2.00x</span> | 3.000 ms"
        );
    }
}
