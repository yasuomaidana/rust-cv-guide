//! Consistency rules between the catalog, the coverage file, the crate list, and benchmarks.

use crate::benchmarks::Benchmarks;
use crate::model::{Catalog, Coverage, Crates, Entry, Sources, Status};
use std::collections::{BTreeMap, BTreeSet};

/// Name of the crate that calls the native OpenCV.
pub(crate) const OPENCV: &str = "opencv";

/// Every way the catalog, coverage, crates, sources, and benchmarks disagree.
pub fn problems(
    catalog: &Catalog,
    coverage: &Coverage,
    crates: &Crates,
    sources: &Sources,
    benchmarks: &Benchmarks,
) -> Vec<String> {
    let known: BTreeSet<&str> = crates.crates.iter().map(|c| c.name.as_str()).collect();
    let modules = catalog.modules.iter().map(|m| m.name.as_str());
    let tutorials = catalog.tutorials.iter().map(|t| t.id.as_str());
    let mut out = compare("module", modules, &coverage.modules);
    out.extend(compare("tutorial", tutorials, &coverage.tutorials));
    out.extend(entry_problems("module", &coverage.modules, &known));
    out.extend(entry_problems("tutorial", &coverage.tutorials, &known));
    out.extend(evidence_problems(catalog, coverage, sources));
    out.extend(opencv_issues(coverage, &known));
    out.extend(crate::proof::problems(catalog, coverage, sources));
    out.extend(crate::benchmarks::problems(catalog, coverage, benchmarks));
    out
}

/// Once the guide knows the `opencv` crate, every implemented tutorial shows it in its own tab.
fn opencv_issues(coverage: &Coverage, known: &BTreeSet<&str>) -> Vec<String> {
    if !known.contains(OPENCV) {
        return Vec::new();
    }
    coverage
        .tutorials
        .iter()
        .filter(|(_, e)| matches!(e.status, Status::Covered | Status::Partial))
        .filter(|(_, e)| !e.alternatives.iter().any(|a| a.crate_name == OPENCV))
        .map(|(id, _)| format!("tutorial {id} has no opencv alternative"))
        .collect()
}

/// What a tutorial's status must be backed by: compiled code and a page, or a reason.
fn evidence_problems(catalog: &Catalog, coverage: &Coverage, sources: &Sources) -> Vec<String> {
    let key = |t: &crate::model::Tutorial| format!("{}/{}", t.section, t.id);
    let keys: BTreeSet<String> = catalog.tutorials.iter().map(key).collect();
    let orphans = sources
        .bodies
        .keys()
        .filter(|k| !keys.contains(*k))
        .map(|k| format!("guide page {k} matches no tutorial"));
    let backed = catalog
        .tutorials
        .iter()
        .filter_map(|t| coverage.tutorials.get(&t.id).map(|e| (t, e)))
        .flat_map(|(t, e)| entry_evidence(&t.id, &key(t), e, sources));
    orphans.chain(backed).collect()
}

fn entry_evidence(id: &str, key: &str, entry: &Entry, sources: &Sources) -> Vec<String> {
    let label = entry.status.label();
    match entry.status {
        Status::Covered | Status::Partial => {
            let page = (!sources.bodies.contains_key(key))
                .then(|| format!("tutorial {id} is {label} but has no guide page {key}.md"));
            snippet_issue(id, entry, sources)
                .into_iter()
                .chain(page)
                .chain(alternative_issues(id, entry, sources))
                .collect()
        }
        Status::Gap | Status::NotPlanned
            if entry.reason.as_deref().is_none_or(|r| r.trim().is_empty()) =>
        {
            vec![format!("tutorial {id} is {label} but gives no reason")]
        }
        _ => Vec::new(),
    }
}

fn snippet_issue(id: &str, entry: &Entry, sources: &Sources) -> Option<String> {
    match entry.snippet.as_deref() {
        None => Some(format!("tutorial {id} names no snippet")),
        Some(s) if !sources.snippets.contains_key(s) => Some(format!(
            "tutorial {id} snippet {s} has no snippets/examples/{s}.rs"
        )),
        Some(_) => None,
    }
}

fn alternative_issues(id: &str, entry: &Entry, sources: &Sources) -> Vec<String> {
    let issues = entry.alternatives.iter().flat_map(|a| {
        let missing = (!sources.snippets.contains_key(&a.snippet)).then(|| {
            format!(
                "tutorial {id} alternative {} has no snippets/examples/{}.rs",
                a.crate_name, a.snippet
            )
        });
        let unlisted = (!entry.crates.contains(&a.crate_name)).then(|| {
            format!(
                "tutorial {id} alternative {} is not in its crates",
                a.crate_name
            )
        });
        missing.into_iter().chain(unlisted)
    });
    let mut tabs = BTreeSet::new();
    let repeated = entry.alternatives.iter().map(|a| a.tab());
    let repeated = repeated.filter(|tab| !tabs.insert(*tab)).map(|tab| {
        format!("tutorial {id} has two alternative tabs titled {tab}; give them a label")
    });
    issues.chain(repeated).collect()
}

fn compare<'a>(
    kind: &str,
    ids: impl Iterator<Item = &'a str>,
    entries: &BTreeMap<String, Entry>,
) -> Vec<String> {
    let ids: BTreeSet<&str> = ids.collect();
    let missing = ids
        .iter()
        .filter(|id| !entries.contains_key(**id))
        .map(|id| format!("{kind} {id} has no coverage entry"));
    let unknown = entries
        .keys()
        .filter(|key| !ids.contains(key.as_str()))
        .map(|key| format!("coverage names unknown {kind} {key}"));
    missing.chain(unknown).collect()
}

fn entry_problems(
    kind: &str,
    entries: &BTreeMap<String, Entry>,
    known: &BTreeSet<&str>,
) -> Vec<String> {
    let mut out = Vec::new();
    for (id, entry) in entries {
        let unknown = entry.crates.iter().filter(|c| !known.contains(c.as_str()));
        out.extend(unknown.map(|c| format!("{kind} {id} names unknown crate {c}")));
        let needs_crate = matches!(entry.status, Status::Covered | Status::Partial);
        if needs_crate && entry.crates.is_empty() {
            out.push(format!(
                "{kind} {id} is {} but names no crate",
                entry.status.label()
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::benchmarks::{BenchRow, Benchmarks};
    use crate::model::fixtures::{
        catalog, coverage, coverage_for, crates, entry, entry_with_alternative, full_entry,
        sources, sources_with_alternative,
    };
    use rstest::rstest;

    fn mat_bench() -> Benchmarks {
        Benchmarks {
            benchmarks: vec![BenchRow {
                id: "m".into(),
                tutorial: "tutorial_mat".into(),
                section: "core".into(),
                operation: "op".into(),
                input: "4x4".into(),
                opencv_ms: Some(0.1),
                rust_ms: Some(0.2),
                oxipix_ms: Some(0.2),
                oxipix_vs_rust: Some(1.0),
                rust_vs_opencv: Some(2.0),
                oxipix_vs_opencv: Some(2.0),
                oxipix_ticket: Some("OXI-1".into()),
                warning_note: None,
                ..BenchRow::default()
            }],
            ..Benchmarks::default()
        }
    }

    #[test]
    fn consistent_files_have_no_problems() {
        let mut cov = coverage_for(full_entry(Status::Covered));
        cov.modules
            .insert("core".into(), entry(Status::Covered, &["ndarray"]));
        assert!(problems(&catalog(), &cov, &crates(), &sources(), &mat_bench()).is_empty());
    }

    #[rstest]
    #[case(Status::Covered, false, true)]
    #[case(Status::Partial, false, true)]
    #[case(Status::Covered, true, false)]
    #[case(Status::Gap, false, false)]
    fn implemented_tutorials_need_an_opencv_alternative(
        #[case] status: Status,
        #[case] has_alternative: bool,
        #[case] reported: bool,
    ) {
        let mut tutorial = entry_with_alternative(OPENCV, "alt/blend");
        tutorial.status = status;
        if !has_alternative {
            tutorial.alternatives.clear();
        }
        let cov = coverage_for(tutorial);
        let found = opencv_issues(&cov, &BTreeSet::from([OPENCV]));
        assert_eq!(!found.is_empty(), reported, "{found:?}");
        assert!(opencv_issues(&cov, &BTreeSet::new()).is_empty());
    }

    #[rstest]
    #[case(Status::Covered, &["nope"], "tutorial tutorial_mat names unknown crate nope")]
    #[case(Status::Partial, &[], "module core is partial but names no crate")]
    #[case(Status::Covered, &[], "tutorial tutorial_mat is covered but names no crate")]
    fn entry_rules(#[case] status: Status, #[case] names: &[&str], #[case] expected: &str) {
        let b = Benchmarks::default();
        let found = problems(
            &catalog(),
            &coverage(status, names),
            &crates(),
            &sources(),
            &b,
        );
        assert!(found.iter().any(|p| p == expected), "{found:?}");
    }

    #[rstest]
    #[case("module")]
    #[case("tutorial")]
    fn missing_and_unknown_entries(#[case] kind: &str) {
        let mut cov = coverage(Status::Gap, &[]);
        let map = if kind == "module" {
            &mut cov.modules
        } else {
            &mut cov.tutorials
        };
        let removed = map.keys().next().cloned().unwrap();
        map.remove(&removed);
        map.insert("stray".into(), entry(Status::Gap, &[]));
        let b = Benchmarks::default();
        let found = problems(&catalog(), &cov, &crates(), &sources(), &b);
        assert!(found.contains(&format!("{kind} {removed} has no coverage entry")));
        assert!(found.contains(&format!("coverage names unknown {kind} stray")));
    }

    fn no_snippet() -> Entry {
        Entry {
            snippet: None,
            ..full_entry(Status::Covered)
        }
    }

    fn wrong_snippet() -> Entry {
        Entry {
            snippet: Some("zzz".into()),
            ..full_entry(Status::Partial)
        }
    }

    fn blank_reason(status: Status) -> Entry {
        Entry {
            reason: Some("  ".into()),
            ..entry(status, &[])
        }
    }

    fn assert_problem(tutorial: Entry, src: &Sources, expected: &str) {
        let found = problems(
            &catalog(),
            &coverage_for(tutorial),
            &crates(),
            src,
            &Benchmarks::default(),
        );
        assert!(found.iter().any(|p| p == expected), "{found:?}");
    }

    #[rstest]
    #[case(no_snippet(), "tutorial tutorial_mat names no snippet")]
    #[case(
        wrong_snippet(),
        "tutorial tutorial_mat snippet zzz has no snippets/examples/zzz.rs"
    )]
    #[case(entry(Status::Gap, &[]), "tutorial tutorial_mat is gap but gives no reason")]
    #[case(
        blank_reason(Status::NotPlanned),
        "tutorial tutorial_mat is not-planned but gives no reason"
    )]
    fn evidence_rules(#[case] tutorial: Entry, #[case] expected: &str) {
        assert_problem(tutorial, &sources(), expected);
    }

    #[rstest]
    #[case(
        entry_with_alternative("ndarray", "alt/zzz"),
        "tutorial tutorial_mat alternative ndarray has no snippets/examples/alt/zzz.rs"
    )]
    #[case(
        entry_with_alternative("nalgebra", "alt/blend"),
        "tutorial tutorial_mat alternative nalgebra is not in its crates"
    )]
    #[case(
        twin_alternatives(None),
        "tutorial tutorial_mat has two alternative tabs titled ndarray; give them a label"
    )]
    fn alternatives_need_a_snippet_and_a_listed_crate(
        #[case] tutorial: Entry,
        #[case] expected: &str,
    ) {
        assert_problem(tutorial, &sources_with_alternative(), expected);
    }

    /// An entry with the `alt/blend` alternative twice, the second titled `label`.
    fn twin_alternatives(label: Option<&str>) -> Entry {
        let mut tutorial = entry_with_alternative("ndarray", "alt/blend");
        tutorial.alternatives.push(crate::model::Alternative {
            crate_name: "ndarray".into(),
            snippet: "alt/blend".into(),
            label: label.map(Into::into),
        });
        tutorial
    }

    #[test]
    fn labelled_twin_alternatives_have_distinct_tabs() {
        let found = problems(
            &catalog(),
            &coverage_for(twin_alternatives(Some("ndarray (second)"))),
            &crates(),
            &sources_with_alternative(),
            &Benchmarks::default(),
        );
        assert!(
            !found.iter().any(|p| p.contains("alternative tabs")),
            "{found:?}"
        );
    }

    #[test]
    fn covered_items_need_a_guide_page() {
        let mut none = sources();
        none.bodies.clear();
        let found = problems(
            &catalog(),
            &coverage_for(full_entry(Status::Covered)),
            &crates(),
            &none,
            &Benchmarks::default(),
        );
        assert!(
            found.contains(
                &"tutorial tutorial_mat is covered but has no guide page core/tutorial_mat.md"
                    .to_string()
            )
        );
    }

    #[test]
    fn guide_pages_must_match_a_tutorial() {
        let mut extra = sources();
        extra.bodies.insert("core/stray".into(), "x".into());
        let found = problems(
            &catalog(),
            &coverage_for(entry(Status::Unreviewed, &[])),
            &crates(),
            &extra,
            &Benchmarks::default(),
        );
        assert!(found.contains(&"guide page core/stray matches no tutorial".to_string()));
    }
}
