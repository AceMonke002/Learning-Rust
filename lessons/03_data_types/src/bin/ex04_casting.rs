// ex04_casting: `as` conversions and their surprises
//
// Rust never converts numbers implicitly. `as` is the explicit, C-like cast.
// TODO: implement each function, then read the tests: some results may
// surprise you.
//
// Test: ./x 03 ex04

/// Keep only the low 8 bits.
fn truncate_to_u8(x: i32) -> u8 {
    x as u8
}

/// Float to int with `as`: truncates toward zero, saturates, NaN becomes 0.
fn float_to_int(f: f64) -> i32 {
    f as i32
}

/// The Unicode code point of a char.
fn code_point(c: char) -> u32 {
    c as u32
}

/// digit_to_char(7) == '7'. Hint: b'0' is a u8, and only u8 can be cast to char with `as`.
fn digit_to_char(d: u8) -> char {
    (b'0' + d) as char
}

/// average(3, 4) == 3.5. Convert to f64 BEFORE dividing.
fn average(a: i32, b: i32) -> f64 {
    let x = a as f64;
    let y = b as f64;
    (x + y) / 2.0
}

fn main() {
    println!(
        "{} {} {}",
        truncate_to_u8(300),
        float_to_int(-1.9),
        code_point('A')
    );
    println!("{} {}", digit_to_char(7), average(3, 4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncation() {
        assert_eq!(truncate_to_u8(300), 44);
        assert_eq!(truncate_to_u8(-1), 255);
    }

    #[test]
    fn float_cast() {
        assert_eq!(float_to_int(3.99), 3);
        assert_eq!(float_to_int(-1.9), -1);
        assert_eq!(float_to_int(1e20), i32::MAX); // C: undefined behavior
        assert_eq!(float_to_int(f64::NAN), 0);
    }

    #[test]
    fn chars() {
        assert_eq!(code_point('A'), 65);
        assert_eq!(code_point('é'), 233);
    }

    #[test]
    fn digits() {
        assert_eq!(digit_to_char(0), '0');
        assert_eq!(digit_to_char(7), '7');
    }

    #[test]
    fn avg() {
        assert_eq!(average(3, 4), 3.5);
        assert_eq!(average(i32::MAX, i32::MAX), i32::MAX as f64);
    }
}
