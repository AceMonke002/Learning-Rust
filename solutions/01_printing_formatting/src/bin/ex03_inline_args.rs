// ex03_inline_args: named, positional and escaped arguments
//
// TODO: implement each function with `format!`.
//
// Test: ./x 01 ex03

/// intro("Ferris", 7) == "Ferris is 7 years old"
/// Use inline names: `{name}` instead of `{}`.
fn intro(name: &str, age: u32) -> String {
    format!("{name} is {age} years old")
}

/// echo_twice("hey") == "hey hey"
/// Pass `word` as ONE argument and refer to it twice by position: `{0}`.
fn echo_twice(word: &str) -> String {
    format!("{0} {0}", word)
}

/// in_braces("x") == "{x}"
/// Hint: a literal brace is written `{{` or `}}`.
fn in_braces(word: &str) -> String {
    format!("{{{word}}}")
}

fn main() {
    println!("{}", intro("Ferris", 7));
    println!("{}", echo_twice("hey"));
    println!("{}", in_braces("x"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named() {
        assert_eq!(intro("Ferris", 7), "Ferris is 7 years old");
    }

    #[test]
    fn positional() {
        assert_eq!(echo_twice("hey"), "hey hey");
    }

    #[test]
    fn escaped() {
        assert_eq!(in_braces("x"), "{x}");
        assert_eq!(in_braces(""), "{}");
    }
}
