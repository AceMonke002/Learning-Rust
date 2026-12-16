// ex02_if_expression: `if` produces a value (Rust's version of C's ?:)
//
// TODO: implement each function. Use `let x = if ... { } else { };` or
// return the `if` directly.
//
// Test: ./x 05 ex02

fn abs_value(n: i32) -> i32 {
    if n < 0 { n.abs() } else { n }
}

/// Members get 10% off.
fn final_price(price: f64, member: bool) -> f64 {
    if member { price * 0.9 } else { price }
}

/// "1 item" or "N items"
fn pluralize(n: u32) -> String {
    if n == 1 {
        "1 item".to_string()
    } else {
        format!("{n} items")
    }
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
