// ex03_project_layout: where things live in a Cargo project
//
// TODO: replace each "TODO" with the right path or name, relative to the
// package root (the folder that contains Cargo.toml). Use forward slashes.
//
// Test: ./x 00 ex03

/// The manifest: package name, version, edition, dependencies.
const MANIFEST_FILE: &str = "Cargo.toml";
/// Records the exact dependency versions that were resolved.
const LOCK_FILE: &str = "Cargo.lock";
/// Source file of the default binary that `cargo new` creates.
const DEFAULT_BINARY_SOURCE: &str = "src/main.rs";
/// Folder where each .rs file becomes an extra binary (like these exercises).
const EXTRA_BINARIES_DIR: &str = "src/bin";
/// Where `cargo build` puts the debug executable.
const DEBUG_OUTPUT_DIR: &str = "target/debug";
/// The function every binary starts executing in.
const ENTRY_FUNCTION: &str = "main";

fn main() {
    println!("{MANIFEST_FILE} {LOCK_FILE} {DEFAULT_BINARY_SOURCE}");
    println!("{EXTRA_BINARIES_DIR} {DEBUG_OUTPUT_DIR} {ENTRY_FUNCTION}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn norm(s: &str) -> &str {
        s.trim().trim_start_matches("./").trim_end_matches('/')
    }

    #[test]
    fn manifest() {
        assert_eq!(norm(MANIFEST_FILE), "Cargo.toml");
    }

    #[test]
    fn lock() {
        assert_eq!(norm(LOCK_FILE), "Cargo.lock");
    }

    #[test]
    fn default_binary() {
        assert_eq!(norm(DEFAULT_BINARY_SOURCE), "src/main.rs");
    }

    #[test]
    fn extra_binaries() {
        assert_eq!(norm(EXTRA_BINARIES_DIR), "src/bin");
    }

    #[test]
    fn debug_output() {
        assert_eq!(norm(DEBUG_OUTPUT_DIR), "target/debug");
    }

    #[test]
    fn entry() {
        assert_eq!(norm(ENTRY_FUNCTION).trim_end_matches("()"), "main");
    }
}
