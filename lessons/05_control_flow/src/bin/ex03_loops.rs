// ex03_loops: loop, while, for
//
// TODO: implement each function with the loop kind named in its comment.
//
// Test: ./x 05 ex03

/// Smallest power of two that is >= n (n >= 1).
/// Use `loop` and `break <value>` to get the result out of the loop.
fn next_power_of_two(n: u32) -> u32 {
    let mut p = 1;
    loop {
        if p >= n {
            break p;
        }
        p *= 2;
    }
}

/// Number of decimal digits in n (0 has 1 digit). Use `while`.
fn digit_count(n: u32) -> u32 {
    let mut p = n;
    let mut c = 0;
    if p == 0 {
        return 1;
    }
    while p > 0 {
        p /= 10;
        c += 1
    }
    c
}

/// Sum of all numbers from a to b, both included. Use `for` with `a..=b`.
fn sum_inclusive(a: u32, b: u32) -> u32 {
    let mut n = 0;
    for i in a..=b {
        n += i;
    }
    n
}

/// countdown(3) == "3 2 1 liftoff". Use `for` over `(1..=n).rev()`.
/// Hint: `let mut s = String::new(); s.push_str(...)`, or `s += &format!(...)`.
fn countdown(n: u32) -> String {
    let mut s = String::new();
    for i in (1..=n).rev() {
        s += &format!("{i} ");
    }
    s += "liftoff";
    s
}

fn main() {
    println!("{}", next_power_of_two(100));
    println!("{}", digit_count(12345));
    println!("{}", sum_inclusive(1, 100));
    println!("{}", countdown(5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn powers() {
        assert_eq!(next_power_of_two(1), 1);
        assert_eq!(next_power_of_two(5), 8);
        assert_eq!(next_power_of_two(64), 64);
    }

    #[test]
    fn digits() {
        assert_eq!(digit_count(0), 1);
        assert_eq!(digit_count(9), 1);
        assert_eq!(digit_count(10), 2);
        assert_eq!(digit_count(4_000_000_000), 10);
    }

    #[test]
    fn sums() {
        assert_eq!(sum_inclusive(1, 100), 5050);
        assert_eq!(sum_inclusive(5, 5), 5);
    }

    #[test]
    fn liftoff() {
        assert_eq!(countdown(3), "3 2 1 liftoff");
        assert_eq!(countdown(0), "liftoff");
    }
}
