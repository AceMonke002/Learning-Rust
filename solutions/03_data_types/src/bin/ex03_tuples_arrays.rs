// ex03_tuples_arrays: compound types
//
// TODO: implement each function.
//
// Test: ./x 03 ex03

/// Destructure the tuple with `let (n, c) = pair;` and return it reversed.
fn swap_pair(pair: (i32, char)) -> (char, i32) {
    let (n, c) = pair;
    (c, n)
}

/// Return the middle element using tuple indexing (`t.0`, `t.1`, ...).
fn middle_of(t: (i32, f64, bool)) -> f64 {
    t.1
}

/// An array of five 7s. Use the repeat syntax `[value; count]`.
fn sevens() -> [u8; 5] {
    [7; 5]
}

/// first + last element of the array
fn ends_sum(a: [i32; 4]) -> i32 {
    a[0] + a[a.len() - 1]
}

fn main() {
    println!("{:?}", swap_pair((1, 'x')));
    println!("{}", middle_of((1, 2.5, true)));
    println!("{:?}", sevens());
    println!("{}", ends_sum([1, 2, 3, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swap() {
        assert_eq!(swap_pair((1, 'x')), ('x', 1));
    }

    #[test]
    fn middle() {
        assert_eq!(middle_of((1, 2.5, true)), 2.5);
    }

    #[test]
    fn repeat() {
        assert_eq!(sevens(), [7, 7, 7, 7, 7]);
    }

    #[test]
    fn ends() {
        assert_eq!(ends_sum([1, 2, 3, 4]), 5);
        assert_eq!(ends_sum([-1, 0, 0, 1]), 0);
    }
}
