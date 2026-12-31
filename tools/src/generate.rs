//! The pages of implemented tutorials, and the roadmap that lists everything else.

use crate::benchmarks::{self, Benchmarks};
use crate::check::OPENCV;
use crate::model::{Catalog, Coverage, Entry, Sources, Status, Tutorial};
use crate::roadmap;
use std::collections::BTreeSet;

/// A file to write, relative to `website/`.
pub struct Page {
    pub path: String,
    pub content: String,
}

pub(crate) const BLOB: &str = "https://github.com/opencv/opencv/blob/5.1.0/";
pub(crate) const TREE: &str = "https://github.com/opencv/opencv/tree/5.1.0/";

/// Every generated page: implemented tutorials, category labels, roadmap, and benchmarks.
pub fn pages(
    catalog: &Catalog,
    coverage: &Coverage,
    sources: &Sources,
    bench: &Benchmarks,
) -> Vec<Page> {
    let mut out = Vec::new();
    for t in catalog
        .tutorials
        .iter()
        .filter(|t| implemented(coverage, t))
    {
        let path = format!("docs/opencv/{}/{}.mdx", t.section, t.id);
        let entry = coverage.tutorials.get(&t.id);
        let body = render_body(&format!("{}/{}", t.section, t.id), entry, sources);
        let body = with_browser_note(body, entry, &t.id, bench);
        let perf = benchmarks::tutorial_section(&t.id, bench);
        out.push(item_page(path, t, entry, &body, &perf));
    }
    out.extend(category_pages(catalog, coverage));
    out.push(roadmap::page(catalog, coverage));
    out.push(benchmarks::page(catalog, bench));
    out.extend(crate::sweep::page(bench));
    out.extend(crate::choose::page(bench));
    out
}

/// A status with compiled code and a guide page behind it, so the site shows a page for it.
pub(crate) fn is_implemented(status: Status) -> bool {
    matches!(status, Status::Covered | Status::Partial)
}

fn implemented(coverage: &Coverage, tutorial: &Tutorial) -> bool {
    is_implemented(status_of(coverage.tutorials.get(&tutorial.id)).0)
}

pub(crate) fn status_of(entry: Option<&Entry>) -> (Status, &[String]) {
    entry.map_or((Status::Unreviewed, &[]), |e| {
        (e.status, e.crates.as_slice())
    })
}

fn yaml_quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn code_block(source: &str) -> String {
    format!("```rust\n{}\n```", source.trim_end())
}

/// The compiled example's code; with alternatives, one tab per crate so readers compare the solutions.
fn snippet_markup(entry: Option<&Entry>, sources: &Sources) -> String {
    let Some(entry) = entry else {
        return String::new();
    };
    let main = entry
        .snippet
        .as_ref()
        .and_then(|name| sources.snippets.get(name))
        .map(|source| code_block(source))
        .unwrap_or_default();
    if entry.alternatives.is_empty() {
        return main;
    }
    let others: Vec<&str> = entry
        .alternatives
        .iter()
        .map(|a| a.crate_name.as_str())
        .collect();
    let first: Vec<&str> = entry
        .crates
        .iter()
        .map(String::as_str)
        .filter(|c| !others.contains(c))
        .collect();
    let alternatives = entry.alternatives.iter().map(|a| {
        let code = sources.snippets.get(&a.snippet).map(|s| code_block(s));
        (a.tab().to_owned(), code.unwrap_or_default())
    });
    let tabs = std::iter::once((first.join(" + "), main)).chain(alternatives);
    let items = tabs.enumerate().map(|(i, (label, code))| {
        let default = if i == 0 { " default" } else { "" };
        format!("<TabItem value=\"{label}\" label=\"{label}\"{default}>\n\n{code}\n\n</TabItem>")
    });
    let items: Vec<String> = items.collect();
    format!(
        "<Tabs groupId=\"implementation\">\n{}\n</Tabs>",
        items.join("\n")
    )
}

/// The hand-written guide body with `{{snippet}}` replaced by the compiled example's source.
fn render_body(key: &str, entry: Option<&Entry>, sources: &Sources) -> String {
    let Some(body) = sources.bodies.get(key) else {
        return String::new();
    };
    let code = snippet_markup(entry, sources);
    format!("\n{}\n", body.replace("{{snippet}}", &code).trim_end())
}

/// Says why the live view has no OpenCV column, under the last live example of a page that has an `opencv` tab.
fn with_browser_note(body: String, entry: Option<&Entry>, id: &str, bench: &Benchmarks) -> String {
    let has_opencv = entry.is_some_and(|e| e.alternatives.iter().any(|a| a.crate_name == OPENCV));
    let start = body
        .rfind("<LiveExample")
        .into_iter()
        .chain(body.rfind("<TemplateTrackExample"))
        .max();
    let end = start.and_then(|s| body[s..].find("/>").map(|at| s + at + 2));
    match end {
        Some(end) if has_opencv => {
            let mut out = body;
            out.insert_str(end, &browser_note(id, bench));
            out
        }
        _ => body,
    }
}

fn browser_note(id: &str, bench: &Benchmarks) -> String {
    let times: Vec<String> = bench
        .benchmarks
        .iter()
        .filter(|r| r.tutorial == id && r.opencv_crate_ms.is_some())
        .map(|r| {
            format!(
                "- **{}:** `opencv` crate {}, OpenCV (C++) {}.",
                r.operation,
                benchmarks::fmt_ms(r.opencv_crate_ms),
                benchmarks::fmt_ms(r.opencv_ms)
            )
        })
        .collect();
    let measured = if times.is_empty() {
        String::new()
    } else {
        format!(
            "\n\nMeasured natively (see [Performance comparison](#performance-comparison)):\n\n{}",
            times.join("\n")
        )
    };
    format!(
        "\n\n:::note OpenCV is not run in the browser\n\nThe live view runs the Rust code as WebAssembly. The `opencv` crate links a native OpenCV, which cannot be loaded there, so its tab has code but no live picture.{measured}\n\n:::"
    )
}

/// MDX imports for the tabs, needed only on pages that show alternatives.
fn imports(entry: Option<&Entry>) -> &'static str {
    match entry {
        Some(e) if !e.alternatives.is_empty() => {
            "import Tabs from '@theme/Tabs';\nimport TabItem from '@theme/TabItem';\n\n"
        }
        _ => "",
    }
}

fn item_page(
    path: String,
    tutorial: &Tutorial,
    entry: Option<&Entry>,
    body: &str,
    perf: &str,
) -> Page {
    let (status, crates) = status_of(entry);
    let list = if crates.is_empty() {
        "No crate named yet.".to_string()
    } else {
        let link = |c: &String| format!("- [{c}](https://crates.io/crates/{c})");
        crates.iter().map(link).collect::<Vec<_>>().join("\n")
    };
    let reason = entry
        .and_then(|e| e.reason.as_deref())
        .map(|r| format!("\n**Reason:** {r}\n"))
        .unwrap_or_default();
    let content = format!(
        "---\ntitle: {}\n---\n\n{}**Status:** {}\n{reason}\nOpenCV tutorial: [source at 5.1.0]({BLOB}{}).\n\n## Rust crates\n\n{list}\n{body}{perf}",
        yaml_quote(&tutorial.title),
        imports(entry),
        status.label(),
        tutorial.source
    );
    Page { path, content }
}

fn category_pages(catalog: &Catalog, coverage: &Coverage) -> Vec<Page> {
    let labels: BTreeSet<&str> = catalog
        .tutorials
        .iter()
        .filter(|t| implemented(coverage, t))
        .map(|t| t.section.as_str())
        .collect();
    let page = |label: &&str| Page {
        path: format!("docs/opencv/{label}/_category_.json"),
        content: format!("{{\"label\": \"{label}\"}}\n"),
    };
    labels.iter().map(page).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::fixtures::{
        catalog, coverage, entry_with_alternative, sources, sources_with_alternative,
    };
    use rstest::rstest;

    fn find<'a>(pages: &'a [Page], path: &str) -> &'a str {
        &pages.iter().find(|p| p.path == path).unwrap().content
    }

    #[rstest]
    #[case(
        "docs/opencv/core/tutorial_mat.mdx",
        "title: \"The \\\"Mat\\\" class\""
    )]
    #[case(
        "docs/opencv/core/tutorial_mat.mdx",
        "- [ndarray](https://crates.io/crates/ndarray)"
    )]
    #[case(
        "docs/opencv/core/tutorial_mat.mdx",
        "blob/5.1.0/doc/tutorials/core/mat.markdown"
    )]
    #[case("docs/opencv/core/_category_.json", "\"label\": \"core\"")]
    #[case("docs/opencv/core/tutorial_mat.mdx", "**Reason:** shown below")]
    #[case(
        "docs/opencv/core/tutorial_mat.mdx",
        "Body.\n\n```rust\nfn main() {}\n```"
    )]
    #[case("docs/roadmap.md", "| covered | 1 | 1 |")]
    #[case("docs/benchmarks.md", "Performance benchmarks")]
    fn renders_expected_text(#[case] path: &str, #[case] expected: &str) {
        let mut cov = coverage(Status::Covered, &["ndarray"]);
        let tutorial = cov.tutorials.get_mut("tutorial_mat").unwrap();
        tutorial.snippet = Some("core/blend".into());
        tutorial.reason = Some("shown below".into());
        let pages = pages(&catalog(), &cov, &sources(), &Benchmarks::default());
        assert!(
            find(&pages, path).contains(expected),
            "{}",
            find(&pages, path)
        );
    }

    #[rstest]
    #[case(Status::Unreviewed)]
    #[case(Status::Gap)]
    #[case(Status::NotPlanned)]
    fn only_implemented_tutorials_get_pages(#[case] status: Status) {
        let pages = pages(
            &catalog(),
            &coverage(status, &[]),
            &Sources::default(),
            &Benchmarks::default(),
        );
        let paths: Vec<&str> = pages.iter().map(|p| p.path.as_str()).collect();
        assert_eq!(paths, ["docs/roadmap.md", "docs/benchmarks.md"]);
    }

    #[test]
    fn alternatives_become_tabs_with_their_own_code() {
        let mut cov = coverage(Status::Covered, &["ndarray", "oxipix"]);
        let tutorial = cov.tutorials.get_mut("tutorial_mat").unwrap();
        *tutorial = Entry {
            crates: vec!["ndarray".into(), "oxipix".into()],
            ..entry_with_alternative("oxipix", "alt/blend")
        };
        let pages = pages(
            &catalog(),
            &cov,
            &sources_with_alternative(),
            &Benchmarks::default(),
        );
        let text = find(&pages, "docs/opencv/core/tutorial_mat.mdx");
        for expected in [
            "import Tabs from '@theme/Tabs';",
            "<TabItem value=\"ndarray\" label=\"ndarray\" default>",
            "<TabItem value=\"oxipix\" label=\"oxipix\">",
            "fn alt() {}",
            "fn main() {}",
        ] {
            assert!(text.contains(expected), "{expected}: {text}");
        }
    }

    #[test]
    fn no_entry_means_no_code() {
        assert_eq!(snippet_markup(None, &sources()), "");
    }

    #[rstest]
    #[case("opencv", Some(1.5), true, true, "<LiveExample")]
    #[case("opencv", None, true, false, "<LiveExample")]
    #[case("opencv", Some(1.5), true, true, "<TemplateTrackExample")]
    #[case("oxipix", Some(1.5), false, false, "<LiveExample")]
    fn the_browser_note_follows_the_live_example(
        #[case] alternative: &str,
        #[case] crate_ms: Option<f64>,
        #[case] noted: bool,
        #[case] timed: bool,
        #[case] tag: &str,
    ) {
        let bench = Benchmarks {
            benchmarks: vec![crate::benchmarks::BenchRow {
                tutorial: "t".into(),
                operation: "Blur".into(),
                opencv_crate_ms: crate_ms,
                opencv_ms: Some(1.0),
                ..Default::default()
            }],
            ..Benchmarks::default()
        };
        let entry = entry_with_alternative(alternative, "alt/blend");
        let body = format!("A\n{tag} fn=\"f\" />\nB");
        let out = with_browser_note(body.clone(), Some(&entry), "t", &bench);
        assert_eq!(
            out.contains("/>\n\n:::note OpenCV is not run"),
            noted,
            "{out}"
        );
        assert_eq!(out.contains("`opencv` crate 1.500 ms"), timed, "{out}");
        assert!(out.ends_with("\nB"));
        let none = with_browser_note("no live".into(), Some(&entry), "t", &bench);
        assert_eq!(none, "no live");
    }

    #[test]
    fn a_page_without_crates_says_so() {
        let pages = pages(
            &catalog(),
            &coverage(Status::Partial, &[]),
            &Sources::default(),
            &Benchmarks::default(),
        );
        let text = find(&pages, "docs/opencv/core/tutorial_mat.mdx");
        assert!(text.contains("No crate named yet.") && text.contains("**Status:** partial"));
    }
}
