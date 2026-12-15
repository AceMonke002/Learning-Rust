// ex03_multiple_returns: return several values with a tuple
//
// In C you'd use out-parameters (int *quot, int *rem). In Rust, return a tuple.
// TODO: implement each function.
//
// Test: ./x 04 ex03

/// (quotient, remainder)
fn div_rem(a: i32, b: i32) -> (i32, i32) {
    (a / b, a % b)
}

/// (smallest, largest) of three. Hint: integers have `.min()` and `.max()` methods.
fn min_max(a: i32, b: i32, c: i32) -> (i32, i32) {
    let min: i32 = a.min(b).min(c);
    let max: i32 = a.max(b).max(c);
    (min, max)
}

/// Split "Ada Lovelace" into ("Ada", "Lovelace") at the first space.
/// Hint: `full.split_once(' ')` returns an Option. Call `.unwrap()` on it for now.
fn split_name(full: &str) -> (&str, &str) {
    full.split_once(' ').unwrap()
}

fn main() {
    let (q, r) = div_rem(17, 5);
    println!("17 / 5 = {q} remainder {r}");
    println!("{:?} {:?}", min_max(3, 9, -2), split_name("Ada Lovelace"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn division() {
        assert_eq!(div_rem(17, 5), (3, 2));
        assert_eq!(div_rem(-7, 2), (-3, -1)); // truncates toward zero, like C99
    }

    #[test]
    fn extremes() {
        assert_eq!(min_max(3, 9, -2), (-2, 9));
        assert_eq!(min_max(1, 1, 1), (1, 1));
    }

    #[test]
    fn names() {
        assert_eq!(split_name("Ada Lovelace"), ("Ada", "Lovelace"));
    }
}
