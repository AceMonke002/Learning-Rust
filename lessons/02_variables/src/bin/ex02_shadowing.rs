// ex02_shadowing: re-declaring a name with `let`
//
// TODO: finish both functions using shadowing (a new `let` with the same name).
//
// Test: ./x 02 ex02

/// doubled_from_text(" 21 ") == 42
/// Shadow `text` with a number: `let text: i32 = text.trim().parse().unwrap();`
/// (parse and unwrap are covered properly in lessons 06 and 14).
fn doubled_from_text(text: &str) -> i32 {
    let text: i32 = text.trim().parse().unwrap();
    let answer: i32 = text * 2;
    answer
}

/// Shadowing inside a block only lasts until the end of that block.
/// Expected result: (51, 5)
fn scoped_shadow() -> (i32, i32) {
    let x = 5;
    let inner = {
        let x: i32 = x * 10;
        x + 1
    };
    (inner, x)
}

fn main() {
    println!("{}", doubled_from_text(" 21 "));
    println!("{:?}", scoped_shadow());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_then_double() {
        assert_eq!(doubled_from_text(" 21 "), 42);
        assert_eq!(doubled_from_text("-4"), -8);
    }

    #[test]
    fn shadow_ends_with_block() {
        assert_eq!(scoped_shadow(), (51, 5));
    }
}
