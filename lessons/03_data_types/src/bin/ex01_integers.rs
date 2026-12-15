// ex01_integers: sizes, limits and literals
//
// TODO: implement each function. Use the associated constants on the types
// (like `u8::MAX`) instead of typing out the numbers.
//
// Test: ./x 03 ex01

fn u8_max() -> u8 {
    u8::MAX
}

/// (smallest i16, largest i16)
fn i16_range() -> (i16, i16) {
    (i16::MIN, i16::MAX)
}

/// How many bits are in a u64? (there's a constant for this too)
fn bits_in_u64() -> u32 {
    u64::BITS
}

/// Size of `usize` in bytes on this machine. Hint: std::mem::size_of::<usize>()
fn usize_bytes() -> usize {
    std::mem::size_of::<usize>()
}

/// Return (255 written as hex, 15 written as octal, 10 written as binary,
/// the ASCII code of 'A' written as a byte literal).
fn literals() -> (u32, u32, u32, u8) {
    (0xff, 0o17, 0b1010, b'A')
}

fn main() {
    println!(
        "{} {:?} {} {}",
        u8_max(),
        i16_range(),
        bits_in_u64(),
        usize_bytes()
    );
    println!("{:?}", literals());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_u8() {
        assert_eq!(u8_max(), 255);
    }

    #[test]
    fn range_i16() {
        assert_eq!(i16_range(), (-32768, 32767));
    }

    #[test]
    fn bits() {
        assert_eq!(bits_in_u64(), 64);
    }

    #[test]
    fn pointer_sized() {
        assert_eq!(usize_bytes(), 8); // x86_64
    }

    #[test]
    fn literal_forms() {
        assert_eq!(literals(), (255, 15, 10, 65));
    }
}
