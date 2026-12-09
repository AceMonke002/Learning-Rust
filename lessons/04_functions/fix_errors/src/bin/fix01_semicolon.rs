// fix01_semicolon: FIX THE COMPILER ERROR
//
// Read the error carefully. The compiler even suggests the fix.
//
// Test: ./x 04 fix01

fn square(x: i32) -> i32 {
    x * x;
}

fn main() {
    println!("{}", square(7));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares() {
        assert_eq!(square(7), 49);
        assert_eq!(square(-3), 9);
    }
}
