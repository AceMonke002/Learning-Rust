// ex01_display_vs_debug: {} vs {:?}
//
// `format!` works like `println!` but returns a String instead of printing.
// TODO: implement each function using `format!`.
//
// Test: ./x 01 ex01

/// show_number(42) == "n = 42"   (Display: `{}`)
fn show_number(n: i32) -> String {
    format!("n = {}", n)
}

/// show_quoted("hi") == "\"hi\""   (Debug of a &str includes the quotes)
fn show_quoted(s: &str) -> String {
    format!("{:?}", s)
}

/// show_list(&[1, 2, 3]) == "[1, 2, 3]"   (slices only implement Debug)
fn show_list(v: &[i32]) -> String {
    format!("{:?}", v)
}

/// show_scores("ann", &[7, 9]) == "scores for ann: [7, 9]"
fn show_scores(name: &str, scores: &[i32]) -> String {
    format!("scores for {}: {:?}", name, scores)
}

fn main() {
    println!("{}", show_number(42));
    println!("{}", show_quoted("hi"));
    println!("{}", show_list(&[1, 2, 3]));
    println!("{}", show_scores("ann", &[7, 9]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number() {
        assert_eq!(show_number(42), "n = 42");
        assert_eq!(show_number(-7), "n = -7");
    }

    #[test]
    fn quoted() {
        assert_eq!(show_quoted("hi"), "\"hi\"");
    }

    #[test]
    fn list() {
        assert_eq!(show_list(&[1, 2, 3]), "[1, 2, 3]");
        assert_eq!(show_list(&[]), "[]");
    }

    #[test]
    fn scores() {
        assert_eq!(show_scores("ann", &[7, 9]), "scores for ann: [7, 9]");
    }
}
