//! Where the `oxipix` dependency comes from, read from the lock file so that `Cargo.toml` stays the only
//! place that names it.

/// The resolved `oxipix` package as `<version> (<source>)`, for example `0.2.0 (crates.io)` or
/// `0.2.0 (git+<url>?rev=..#<commit>)`, or `unknown`.
pub fn oxipix() -> String {
    describe(include_str!("../Cargo.lock"))
}

/// The `oxipix` entry of a `Cargo.lock` text.
fn describe(lock: &str) -> String {
    let Some(block) = lock
        .split("[[package]]")
        .find(|b| b.lines().any(|l| l.trim() == "name = \"oxipix\""))
    else {
        return "unknown".into();
    };
    let field = |key: &str| {
        block
            .lines()
            .find_map(|l| l.trim().strip_prefix(key))
            .map(|v| v.trim_matches('"').to_string())
    };
    let version = field("version = ").unwrap_or_else(|| "?".into());
    let source = match field("source = ") {
        Some(s) if s.starts_with("registry+") && s.contains("crates.io") => "crates.io".into(),
        Some(s) => s,
        None => "path".into(),
    };
    format!("{version} ({source})")
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case(
        "[[package]]\nname = \"oxipix\"\nversion = \"0.2.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n",
        "0.2.0 (crates.io)"
    )]
    #[case(
        "[[package]]\nname = \"oxipix\"\nversion = \"0.1.0\"\nsource = \"git+https://x/oxipix?rev=a#abc\"\n",
        "0.1.0 (git+https://x/oxipix?rev=a#abc)"
    )]
    #[case(
        "[[package]]\nname = \"oxipix-core\"\nversion = \"0.2.0\"\n",
        "unknown"
    )]
    fn describes_the_oxipix_entry(#[case] lock: &str, #[case] expected: &str) {
        assert_eq!(super::describe(lock), expected);
    }

    #[test]
    fn the_lock_file_names_oxipix() {
        assert!(super::oxipix().starts_with("0.2"));
    }
}
