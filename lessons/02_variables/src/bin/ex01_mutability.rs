// ex01_mutability: `let` vs `let mut`
//
// TODO: finish both functions. You'll need `mut` to make them work.
//
// Test: ./x 02 ex01

/// Start temp at 10, then add 5, then multiply by 2. Expected result: 30.
fn adjusted_temp() -> i32 {
    let mut temp = 10;
    // TODO: make `temp` mutable and update it in place (use += and *=)
    temp += 5;
    temp *= 2;
    temp
}

/// Swap the values of `a` and `b`, then return them.
/// Hint: `std::mem::swap(&mut a, &mut b)` needs both to be mutable.
fn swapped() -> (i32, i32) {
    let mut a = 1;
    let mut b = 2;
    // TODO: swap them
    std::mem::swap(&mut a, &mut b);
    (a, b)
}

fn main() {
    println!("adjusted_temp = {}", adjusted_temp());
    println!("swapped = {:?}", swapped());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temp() {
        assert_eq!(adjusted_temp(), 30);
    }

    #[test]
    fn swap() {
        assert_eq!(swapped(), (2, 1));
    }
}
