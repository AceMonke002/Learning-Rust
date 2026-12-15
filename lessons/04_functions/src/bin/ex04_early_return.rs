// ex04_early_return: `return` for early exits
//
// Use `return` for guard clauses, and let the final expression handle the
// normal case.
// TODO: implement each function.
//
// Test: ./x 04 ex04

/// None when dividing by zero, otherwise Some(a / b).
fn safe_divide(a: i32, b: i32) -> Option<i32> {
    if b == 0{
        None
    } else {
        Some(a / b)
    }
}

/// below 0 -> "freezing", below 20 -> "mild", otherwise "hot"
fn classify_temp(t: i32) -> &'static str {
    if t < 0 {
        return "freezing"
    } 
    if t < 20 {
        "mild"
    } 
    else {
        "hot" 
    }
}

fn main() {
    println!("{:?} {:?}", safe_divide(10, 2), safe_divide(1, 0));
    println!("{}", classify_temp(25));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divide() {
        assert_eq!(safe_divide(10, 2), Some(5));
        assert_eq!(safe_divide(1, 0), None);
    }

    #[test]
    fn temps() {
        assert_eq!(classify_temp(-5), "freezing");
        assert_eq!(classify_temp(0), "mild");
        assert_eq!(classify_temp(19), "mild");
        assert_eq!(classify_temp(20), "hot");
    }
}
