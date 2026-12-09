// fix02_param_types: FIX THE COMPILER ERROR
//
// Rust infers types inside function bodies, but never in signatures.
//
// Test: ./x 04 fix02

fn add(a: i64, b: i64) -> i64 {
    a + b
}

fn main() {
    println!("{}", add(2, 40));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds() {
        assert_eq!(add(2, 40), 42);
        assert_eq!(add(-5_000_000_000, 1), -4_999_999_999);
    }
}
