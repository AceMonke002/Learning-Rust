// fix01_mixed_ints: FIX THE COMPILER ERROR
//
// C would silently promote `count` to 64 bits here. Rust makes you say so.
// Fix it. Prefer the lossless `u64::from(...)` over `as`.
//
// Test: ./x 03 fix01

fn total_bytes(count: u32, size: u64) -> u64 {
    u64::from(count) * size
}

fn main() {
    println!("{}", total_bytes(3, 4096));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplies() {
        assert_eq!(total_bytes(3, 4096), 12288);
        assert_eq!(total_bytes(u32::MAX, 2), 8_589_934_590);
    }
}
