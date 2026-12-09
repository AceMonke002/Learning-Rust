// ex01_read_line: reading text from stdin
//
// The functions take `&mut impl BufRead` instead of using stdin directly. That
// way `main` can pass the real stdin and the tests can pass a fixed string.
// (`impl Trait` is lesson 16. For now read it as "any buffered reader".)
//
// TODO 1: read_trimmed_line: read ONE line into a String with `read_line`,
//         and return it with surrounding whitespace (including '\n') removed.
//         read_line returns io::Result<usize>; call `.expect("read failed")` on it.
// TODO 2: read_two: read two lines with read_trimmed_line and return both.
//
// Run:  ./x 06 ex01 run     (type your name, then press Enter)
// Test: ./x 06 ex01

use std::io::{self, BufRead};

fn read_trimmed_line(input: &mut impl BufRead) -> String {
    let mut line = String::new();
    input.read_line(&mut line).expect("read failed");
    line.trim().to_string()
}

fn read_two(input: &mut impl BufRead) -> (String, String) {
    let first = read_trimmed_line(input);
    let second = read_trimmed_line(input);
    (first, second)
}

fn main() {
    println!("What's your name?");
    let name = read_trimmed_line(&mut io::stdin().lock());
    println!("Hello, {name}!");

    println!("Favorite language? Then least favorite? (one per line)");
    let (best, worst) = read_two(&mut io::stdin().lock());
    println!("{best} > {worst}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line() {
        let mut input = "Ferris\n".as_bytes();
        assert_eq!(read_trimmed_line(&mut input), "Ferris");
    }

    #[test]
    fn windows_line_ending_and_spaces() {
        let mut input = "  spaced out \r\n".as_bytes();
        assert_eq!(read_trimmed_line(&mut input), "spaced out");
    }

    #[test]
    fn empty_input() {
        let mut input = "".as_bytes();
        assert_eq!(read_trimmed_line(&mut input), "");
    }

    #[test]
    fn two_lines() {
        let mut input = "first\nsecond\nthird\n".as_bytes();
        assert_eq!(
            read_two(&mut input),
            ("first".to_string(), "second".to_string())
        );
    }
}
