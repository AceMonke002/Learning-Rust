// fix02_truthy: FIX THE COMPILER ERROR
//
// C treats any nonzero int as true. Rust conditions must be `bool`.
// Bonus: once it compiles, simplify the whole body to one expression.
//
// Test: ./x 05 fix02

fn is_nonzero(n: i32) -> bool {
    // if n { true } else { false }
    n != 0
}

fn main() {
    println!("{}", is_nonzero(5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nonzero() {
        assert!(is_nonzero(5));
        assert!(is_nonzero(-1));
        assert!(!is_nonzero(0));
    }
}
