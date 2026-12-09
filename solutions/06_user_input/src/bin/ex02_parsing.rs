// ex02_parsing: turning text into numbers
//
// `str::parse` returns a Result: Ok(value) or Err(reason). Lesson 14 covers
// errors properly. Here you only need `match` and `unwrap_or`.
//
// TODO: implement each function.
//
// Test: ./x 06 ex02

use std::num::ParseIntError;

/// Trim, then parse. Return the Result as-is.
fn parse_number(s: &str) -> Result<i32, ParseIntError> {
    s.trim().parse()
}

/// Like parse_number, but return `default` if parsing fails. Hint: `.unwrap_or(...)`.
fn parse_or(s: &str, default: i32) -> i32 {
    parse_number(s).unwrap_or(default)
}

/// Sum the whitespace-separated numbers in a line, skipping words that aren't
/// numbers. Loop over `line.split_whitespace()` and `match` on each parse:
///     match word.parse::<i32>() { Ok(n) => ..., Err(_) => ... }
fn sum_valid(line: &str) -> i32 {
    let mut total = 0;
    for word in line.split_whitespace() {
        match word.parse::<i32>() {
            Ok(n) => total += n,
            Err(_) => continue,
        }
    }
    total
}

fn main() {
    println!("{:?}", parse_number(" 42 "));
    println!("{:?}", parse_number("forty-two"));
    println!("{}", parse_or("x", -1));
    println!("{}", sum_valid("10 apples 20 -5 pears"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        assert_eq!(parse_number(" 42 "), Ok(42));
        assert_eq!(parse_number("-7"), Ok(-7));
        assert!(parse_number("4 2").is_err());
        assert!(parse_number("").is_err());
    }

    #[test]
    fn defaults() {
        assert_eq!(parse_or("12", 0), 12);
        assert_eq!(parse_or("twelve", 0), 0);
    }

    #[test]
    fn sums() {
        assert_eq!(sum_valid("10 apples 20 -5 pears"), 25);
        assert_eq!(sum_valid("no numbers here"), 0);
    }
}
