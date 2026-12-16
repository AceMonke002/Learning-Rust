// fix01_if_types: FIX THE COMPILER ERROR
//
// Both branches of an `if` expression must have the same type.
//
// Test: ./x 05 fix01

fn describe(n: i32) -> String {
    let label = if n % 2 == 0 { "even".to_string() } else { "odd".to_string() };
    format!("{n} is {label}")
}

fn main() {
    println!("{}", describe(3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parity() {
        assert_eq!(describe(4), "4 is even");
        assert_eq!(describe(3), "3 is odd");
    }
}
