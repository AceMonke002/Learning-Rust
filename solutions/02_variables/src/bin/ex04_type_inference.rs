// ex04_type_inference: what type does Rust pick?
//
// TODO: for each `let` shown in the comments, write the type Rust infers when
// nothing else constrains it, as a string (e.g. "u8").
//
// Trick: if you're not sure, write `let () = <expr>;` in main and read the
// compiler error. It tells you the real type.
//
// Test: ./x 02 ex04

const A: &str = "i32"; // let a = 42;
const B: &str = "f64"; // let b = 2.5;
const C: &str = "char"; // let c = 'z';
const D: &str = "&str"; // let d = "hi";
const E: &str = "bool"; // let e = 3 > 2;
const F: &str = "(i32, f64)"; // let f = (1, 2.0);
const G: &str = "[i32; 3]"; // let g = [1, 2, 3];

fn main() {
    println!("{A} {B} {C} {D} {E} {F} {G}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn norm(s: &str) -> String {
        s.chars().filter(|c| !c.is_whitespace()).collect()
    }

    #[test]
    fn integer_literal() {
        assert_eq!(norm(A), "i32");
    }

    #[test]
    fn float_literal() {
        assert_eq!(norm(B), "f64");
    }

    #[test]
    fn char_literal() {
        assert_eq!(norm(C), "char");
    }

    #[test]
    fn string_literal() {
        assert!(norm(D) == "&str" || norm(D) == "&'staticstr");
    }

    #[test]
    fn comparison() {
        assert_eq!(norm(E), "bool");
    }

    #[test]
    fn tuple() {
        assert_eq!(norm(F), "(i32,f64)");
    }

    #[test]
    fn array() {
        assert_eq!(norm(G), "[i32;3]");
    }
}
