// ex04_labels: breaking out of nested loops
//
// C needs a goto or a flag variable for this. Rust has loop labels: 'outer: for ...
//
// TODO: find the first pair (i, j) with 2 <= i <= j < n and i * j == n, scanning
// i from small to large. Return Some((i, j)), or None if n is prime (or < 4).
// Use a labeled `break 'outer;` to stop both loops as soon as you find it.
//
// Test: ./x 05 ex04

fn smallest_factor_pair(n: u32) -> Option<(u32, u32)> {
    let mut found = None;
    'outer: for i in 2..n {
        for j in i..n {
            if i * j == n { 
                found = Some((i, j)); 
                break 'outer;
            }
        }
    }
    found
}

fn main() {
    println!("{:?}", smallest_factor_pair(91));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composites() {
        assert_eq!(smallest_factor_pair(12), Some((2, 6)));
        assert_eq!(smallest_factor_pair(91), Some((7, 13)));
        assert_eq!(smallest_factor_pair(49), Some((7, 7)));
    }

    #[test]
    fn primes_and_small() {
        assert_eq!(smallest_factor_pair(13), None);
        assert_eq!(smallest_factor_pair(2), None);
    }
}
