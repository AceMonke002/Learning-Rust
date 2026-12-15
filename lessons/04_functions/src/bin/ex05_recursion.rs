// ex05_recursion: functions that call themselves
//
// TODO: implement both recursively.
//
// Test: ./x 04 ex05

/// 0! = 1, n! = n * (n-1)!
fn factorial(n: u64) -> u64 {
    if n == 0 {
        1
    } else {
        n * factorial(n - 1)
    }
}

/// gcd(a, 0) = a, gcd(a, b) = gcd(b, a % b)   (Euclid)
fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

fn main() {
    println!("10! = {}", factorial(10));
    println!("gcd(48, 18) = {}", gcd(48, 18));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fact() {
        assert_eq!(factorial(0), 1);
        assert_eq!(factorial(5), 120);
        assert_eq!(factorial(20), 2_432_902_008_176_640_000);
    }

    #[test]
    fn euclid() {
        assert_eq!(gcd(48, 18), 6);
        assert_eq!(gcd(7, 0), 7);
        assert_eq!(gcd(17, 5), 1);
    }
}
