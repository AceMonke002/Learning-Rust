// fix03_c_style_for: FIX THE COMPILER ERROR
//
// Rust has no C-style `for (init; cond; step)` and no `++`.
// Rewrite the loop as a `for` over a range.
//
// Test: ./x 05 fix03

fn sum_below(n: u32) -> u32 {
    let mut total = 0;
    for (let mut i = 0; i < n; i++) {
        total += i;
    }
    total
}

fn main() {
    println!("{}", sum_below(10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        assert_eq!(sum_below(10), 45);
        assert_eq!(sum_below(0), 0);
    }
}
