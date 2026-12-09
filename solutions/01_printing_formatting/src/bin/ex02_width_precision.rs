// ex02_width_precision: alignment, padding, precision, number bases
//
// TODO: implement each function with a single `format!` call.
// The README has a table of the format specifiers you need.
//
// Test: ./x 01 ex02

/// two_decimals(1.23456) == "1.23"
fn two_decimals(x: f64) -> String {
    format!("{x:.2}")
}

/// zero_pad(7) == "007"   (always at least 3 digits)
fn zero_pad(n: u32) -> String {
    format!("{n:03}")
}

/// right_align("ab", 5) == "   ab"   (the width comes from a variable!)
fn right_align(s: &str, width: usize) -> String {
    format!("{s:>width$}")
}

/// receipt_line("coffee", 3.5) == "coffee          3.50"
/// The item is left-aligned in 12 columns, the price is right-aligned
/// in 8 columns with 2 decimals.
fn receipt_line(item: &str, price: f64) -> String {
    format!("{item:<12}{price:>8.2}")
}

/// hex_and_binary(255) == "0xff 0b11111111"
fn hex_and_binary(n: u32) -> String {
    format!("{n:#x} {n:#b}")
}

fn main() {
    println!("[{}]", two_decimals(1.23456));
    println!("[{}]", zero_pad(7));
    println!("[{}]", right_align("ab", 5));
    println!("[{}]", receipt_line("coffee", 3.5));
    println!("[{}]", hex_and_binary(255));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimals() {
        assert_eq!(two_decimals(1.23456), "1.23");
        assert_eq!(two_decimals(2.0), "2.00");
    }

    #[test]
    fn padding() {
        assert_eq!(zero_pad(7), "007");
        assert_eq!(zero_pad(1234), "1234");
    }

    #[test]
    fn align() {
        assert_eq!(right_align("ab", 5), "   ab");
        assert_eq!(right_align("abc", 3), "abc");
    }

    #[test]
    fn receipt() {
        assert_eq!(receipt_line("coffee", 3.5), "coffee          3.50");
        assert_eq!(receipt_line("bagel", 12.0), "bagel          12.00");
    }

    #[test]
    fn bases() {
        assert_eq!(hex_and_binary(255), "0xff 0b11111111");
        assert_eq!(hex_and_binary(5), "0x5 0b101");
    }
}
