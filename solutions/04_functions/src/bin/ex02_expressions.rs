// ex02_expressions: the last expression is the return value
//
// TODO: implement each function WITHOUT the `return` keyword and without a
// trailing semicolon on the final expression.
//
// Test: ./x 04 ex02

/// F = C * 9 / 5 + 32
fn c_to_f(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

/// C = (F - 32) * 5 / 9
fn f_to_c(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

/// a² + b², computed with a block expression:
///     let a_sq = { ... };  // the block's last expression is its value
fn sum_of_squares(a: i32, b: i32) -> i32 {
    let a_sq = { a * a };
    let b_sq = { b * b };
    a_sq + b_sq
}

fn main() {
    println!(
        "{} {} {}",
        c_to_f(100.0),
        f_to_c(212.0),
        sum_of_squares(3, 4)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_fahrenheit() {
        assert_eq!(c_to_f(100.0), 212.0);
        assert_eq!(c_to_f(-40.0), -40.0);
    }

    #[test]
    fn to_celsius() {
        assert_eq!(f_to_c(212.0), 100.0);
    }

    #[test]
    fn squares() {
        assert_eq!(sum_of_squares(3, 4), 25);
    }
}
