// ex02_if_expression: `if` produces a value (Rust's version of C's ?:)
//
// TODO: implement each function. Use `let x = if ... { } else { };` or
// return the `if` directly.
//
// Test: ./x 05 ex02

fn abs_value(n: i32) -> i32 {
    if n < 0 { -n } else { n }
}

/// Members get 10% off.
fn final_price(price: f64, member: bool) -> f64 {
    let discount = if member { 0.10 } else { 0.0 };
    price * (1.0 - discount)
}

/// "1 item" or "N items"
fn pluralize(n: u32) -> String {
    let word = if n == 1 { "item" } else { "items" };
    format!("{n} {word}")
}

fn main() {
    println!(
        "{} {} {}",
        abs_value(-4),
        final_price(50.0, true),
        pluralize(3)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abs() {
        assert_eq!(abs_value(-4), 4);
        assert_eq!(abs_value(4), 4);
    }

    #[test]
    fn price() {
        assert_eq!(final_price(50.0, true), 45.0);
        assert_eq!(final_price(50.0, false), 50.0);
    }

    #[test]
    fn plural() {
        assert_eq!(pluralize(1), "1 item");
        assert_eq!(pluralize(0), "0 items");
        assert_eq!(pluralize(3), "3 items");
    }
}
