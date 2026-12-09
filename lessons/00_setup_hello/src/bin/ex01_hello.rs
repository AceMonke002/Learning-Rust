// ex01_hello: your first Rust function
//
// `main` prints whatever `greeting()` returns.
// TODO: make `greeting` return the text "Hello, world!".
//
// Run:  cargo run  -p l00_setup_hello --bin ex01_hello   (or: ./x 00 ex01 run)
// Test: cargo test -p l00_setup_hello --bin ex01_hello   (or: ./x 00 ex01)

fn greeting() -> &'static str {
    todo!("return the greeting")
}

fn main() {
    println!("{}", greeting());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_hello() {
        assert_eq!(greeting(), "Hello, world!");
    }
}
