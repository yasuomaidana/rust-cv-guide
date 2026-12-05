//! Where the `oxipix_next` dependency comes from, read from the lock file so that `Cargo.toml` stays the only
//! place that names it.

/// The resolved git source of `oxipix_next` (`git+<url>?rev=..#<commit>`), or `unknown`.
pub fn oxipix_next() -> &'static str {
    include_str!("../Cargo.lock")
        .lines()
        .filter_map(|l| l.strip_prefix("source = \"git+"))
        .find(|l| l.contains("/oxipix"))
        .map_or("unknown", |l| l.trim_end_matches('"'))
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_lock_file_names_the_commit() {
        assert!(super::oxipix_next().contains('#'));
    }
}
