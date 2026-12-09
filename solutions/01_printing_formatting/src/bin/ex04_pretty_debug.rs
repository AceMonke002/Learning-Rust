// ex04_pretty_debug: {:?} vs {:#?} on a struct
//
// `#[derive(Debug)]` asks the compiler to generate Debug formatting for a
// type. (Structs are lesson 10 and derive is lesson 16. Treat it as magic for now.)
//
// TODO: implement `compact` and `pretty`.
//
// Test: ./x 01 ex04

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

/// compact(&Point { x: 1, y: 2 }) == "Point { x: 1, y: 2 }"
fn compact(p: &Point) -> String {
    format!("{p:?}")
}

/// Pretty-printed: one field per line, indented by 4 spaces, trailing commas.
fn pretty(p: &Point) -> String {
    format!("{p:#?}")
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", compact(&p));
    println!("{}", pretty(&p));
    println!("x + y = {}", p.x + p.y);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_form() {
        assert_eq!(compact(&Point { x: 1, y: 2 }), "Point { x: 1, y: 2 }");
    }

    #[test]
    fn pretty_form() {
        assert_eq!(
            pretty(&Point { x: 1, y: -2 }),
            "Point {\n    x: 1,\n    y: -2,\n}"
        );
    }
}
