// fix03_uninitialized: FIX THE COMPILER ERROR
//
// In C, reading an uninitialized local is undefined behavior. Rust refuses
// to compile it. Make sure `label` always has a value. Even better, return
// an `if` expression directly.
//
// Test: ./x 02 fix03

fn describe(n: i32) -> &'static str {
    let mut label: &str = "not positive";
    if n > 0 {
        label = "positive";
    }
    label
}

fn main() {
    println!("{}", describe(3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive() {
        assert_eq!(describe(3), "positive");
    }

    #[test]
    fn not_positive() {
        assert_eq!(describe(0), "not positive");
        assert_eq!(describe(-2), "not positive");
    }
}
