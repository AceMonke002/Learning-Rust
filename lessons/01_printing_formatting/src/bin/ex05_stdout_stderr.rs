// ex05_stdout_stderr: println! vs eprintln!
//
// TODO 1: implement `log_line` so that log_line("warn", "disk full") == "[WARN] disk full"
//         (the level is uppercased: `level.to_uppercase()`).
// TODO 2: in `main`, print the "ok" message with println! and the "error" message
//         with eprintln!. Then run it twice and compare:
//             ./x 01 ex05 run
//             cargo run -q -p l01_printing_formatting --bin ex05_stdout_stderr 2>/dev/null
//         The second run hides stderr, so only the ok line should show.
//
// Test: ./x 01 ex05

fn log_line(level: &str, msg: &str) -> String {
    let lev = level.to_uppercase();
    format!("[{lev}] {msg}")
}

fn main() {
    let ok = log_line("info", "all good");
    let err = log_line("error", "something broke");
    // TODO 2: send `ok` to stdout and `err` to stderr
    println!("{ok}");
    eprintln!("{err}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_level() {
        assert_eq!(log_line("warn", "disk full"), "[WARN] disk full");
        assert_eq!(log_line("Info", "hi"), "[INFO] hi");
    }
}
