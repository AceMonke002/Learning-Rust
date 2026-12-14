// fix01_immutable: FIX THE COMPILER ERROR
//
// This file doesn't compile. Read the error, fix it with the smallest change,
// then make the tests pass.
//
// Test: ./x 02 fix01

fn total_after_bonus(base: u32) -> u32 {
    let mut score = base;
    score += 10;
    score
}

fn main() {
    println!("{}", total_after_bonus(5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_bonus() {
        assert_eq!(total_after_bonus(5), 15);
    }
}
