// fix02_shadow_type: FIX THE COMPILER ERROR
//
// A `mut` variable can change its value but never its type.
// Fix this so that `level` goes from text to a number. Hint: shadowing.
//
// Test: ./x 02 fix02

fn next_level(input: &str) -> u8 {
    let level = input.trim();
    let level: u8 = level.parse().unwrap();
    level + 1
}

fn main() {
    println!("{}", next_level(" 4 "));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_increments() {
        assert_eq!(next_level(" 4 "), 5);
    }
}
