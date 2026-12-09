// ex02_cargo_commands: know your tools
//
// TODO: replace each "TODO" with the full cargo command that does the job,
// for example "cargo something --flag". Try each one in a scratch project
// (see this lesson's README) before you answer.
//
// Test: ./x 00 ex02

/// Create a new binary project in a folder called `hello`.
const CREATE_PROJECT: &str = "cargo new hello";
/// Compile the project and then run the binary.
const COMPILE_AND_RUN: &str = "cargo run";
/// Compile (debug profile) without running.
const COMPILE_ONLY: &str = "cargo build";
/// Type-check only: fastest feedback, produces no binary.
const TYPECHECK_ONLY: &str = "cargo check";
/// Compile with optimizations (output goes to target/release).
const OPTIMIZED_BUILD: &str = "cargo build --release";

fn main() {
    println!("new:     {CREATE_PROJECT}");
    println!("run:     {COMPILE_AND_RUN}");
    println!("build:   {COMPILE_ONLY}");
    println!("check:   {TYPECHECK_ONLY}");
    println!("release: {OPTIMIZED_BUILD}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create() {
        assert_eq!(CREATE_PROJECT, "cargo new hello");
    }

    #[test]
    fn run() {
        assert_eq!(COMPILE_AND_RUN, "cargo run");
    }

    #[test]
    fn build() {
        assert_eq!(COMPILE_ONLY, "cargo build");
    }

    #[test]
    fn check() {
        assert_eq!(TYPECHECK_ONLY, "cargo check");
    }

    #[test]
    fn release() {
        assert_eq!(OPTIMIZED_BUILD, "cargo build --release");
    }
}
