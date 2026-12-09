// fix02_array_index: FIX THE COMPILER ERROR
//
// In C this reads past the end of the array (undefined behavior). Rust catches
// constant out-of-bounds indexes at compile time. With a runtime index it
// would panic instead of reading garbage.
// Fix it so it returns the last element.
//
// Test: ./x 03 fix02

fn last_of_three() -> i32 {
    let values = [10, 20, 30];
    values[2]
}

fn main() {
    println!("{}", last_of_three());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last() {
        assert_eq!(last_of_three(), 30);
    }
}
