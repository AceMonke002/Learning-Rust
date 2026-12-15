// fix03_int_float: FIX THE COMPILER ERROR
//
// Two problems: an i32 / i32 can't become an f64, and integer division
// would throw away the .5 anyway. Fix it (`f64::from` is lossless for i32).
//
// Test: ./x 03 fix03

fn mean(total: i32, count: i32) -> f64 {
    let x = f64::from(total);
    let y = f64::from(count);
    x / y
}

fn main() {
    println!("{}", mean(7, 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half() {
        assert_eq!(mean(7, 2), 3.5);
    }
}
