// ex04_first_function: write a function and call it from main
//
// TODO 1: implement `shout`: return the word in uppercase followed by "!".
//         shout("hello") == "HELLO!"
//         Hint: `word.to_uppercase()` gives you a String, and `+ "!"` appends to it.
// TODO 2: in `main`, call `shout` on your name and print the result.
//
// Run:  ./x 00 ex04 run
// Test: ./x 00 ex04

fn shout(word: &str) -> String {
    todo!("uppercase + exclamation mark")
}

fn main() {
    // TODO 2: call `shout` and print what it returns
    println!("{}", shout("todo"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shouts_a_word() {
        assert_eq!(shout("hello"), "HELLO!");
    }

    #[test]
    fn already_loud() {
        assert_eq!(shout("RUST"), "RUST!");
    }

    #[test]
    fn empty_word() {
        assert_eq!(shout(""), "!");
    }
}
