// fix03_return_type: FIX THE COMPILER ERROR
//
// A function with no `->` returns `()`, the empty tuple (C's `void`).
//
// Test: ./x 04 fix03

fn is_even(n: i32) -> bool {
    n % 2 == 0
}

fn main() {
    println!("{}", is_even(4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn even_odd() {
        assert!(is_even(4));
        assert!(!is_even(7));
        assert!(is_even(-2));
    }
}
