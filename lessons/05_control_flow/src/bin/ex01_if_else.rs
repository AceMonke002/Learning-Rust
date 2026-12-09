// ex01_if_else: branching
//
// TODO: implement both with if / else if / else.
//
// Test: ./x 05 ex01

/// "positive", "negative" or "zero"
fn sign(n: i32) -> &'static str {
    todo!()
}

/// 90+ 'A', 80+ 'B', 70+ 'C', 60+ 'D', otherwise 'F'
fn grade(score: u32) -> char {
    todo!()
}

fn main() {
    println!("{} {}", sign(-3), grade(85));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs() {
        assert_eq!(sign(5), "positive");
        assert_eq!(sign(-3), "negative");
        assert_eq!(sign(0), "zero");
    }

    #[test]
    fn grades() {
        assert_eq!(grade(100), 'A');
        assert_eq!(grade(90), 'A');
        assert_eq!(grade(89), 'B');
        assert_eq!(grade(70), 'C');
        assert_eq!(grade(65), 'D');
        assert_eq!(grade(10), 'F');
    }
}
