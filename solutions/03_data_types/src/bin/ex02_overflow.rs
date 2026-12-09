// ex02_overflow: choose what happens when arithmetic overflows
//
// Plain `a + b` on u8 panics in debug builds if it overflows and wraps in
// release builds. When overflow is possible, say what you want explicitly.
//
// TODO: implement each function with the matching integer method
// (checked_add, wrapping_add, saturating_add, overflowing_add).
//
// Test: ./x 03 ex02

/// Some(sum), or None if it overflowed.
fn add_checked(a: u8, b: u8) -> Option<u8> {
    a.checked_add(b)
}

/// Wrap around modulo 256, like unsigned arithmetic in C.
fn add_wrapping(a: u8, b: u8) -> u8 {
    a.wrapping_add(b)
}

/// Clamp at u8::MAX.
fn add_saturating(a: u8, b: u8) -> u8 {
    a.saturating_add(b)
}

/// (wrapped result, did it overflow?)
fn add_overflowing(a: u8, b: u8) -> (u8, bool) {
    a.overflowing_add(b)
}

fn main() {
    println!("{:?}", add_checked(250, 10));
    println!("{}", add_wrapping(250, 10));
    println!("{}", add_saturating(250, 10));
    println!("{:?}", add_overflowing(250, 10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked() {
        assert_eq!(add_checked(200, 55), Some(255));
        assert_eq!(add_checked(250, 10), None);
    }

    #[test]
    fn wrapping() {
        assert_eq!(add_wrapping(250, 10), 4);
        assert_eq!(add_wrapping(1, 2), 3);
    }

    #[test]
    fn saturating() {
        assert_eq!(add_saturating(250, 10), 255);
        assert_eq!(add_saturating(1, 2), 3);
    }

    #[test]
    fn overflowing() {
        assert_eq!(add_overflowing(250, 10), (4, true));
        assert_eq!(add_overflowing(1, 2), (3, false));
    }
}
