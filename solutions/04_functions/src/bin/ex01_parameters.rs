// ex01_parameters: functions with parameters and return values
//
// TODO: implement each function. Every parameter needs a type, and so does
// the return value if there is one.
//
// Test: ./x 04 ex01

fn rectangle_area(width: u32, height: u32) -> u32 {
    width * height
}

fn rectangle_perimeter(width: u32, height: u32) -> u32 {
    2 * (width + height)
}

/// Reuse `rectangle_area`: a square is a rectangle with equal sides.
fn square_area(side: u32) -> u32 {
    rectangle_area(side, side)
}

fn main() {
    println!(
        "{} {} {}",
        rectangle_area(3, 4),
        rectangle_perimeter(3, 4),
        square_area(5)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area() {
        assert_eq!(rectangle_area(3, 4), 12);
    }

    #[test]
    fn perimeter() {
        assert_eq!(rectangle_perimeter(3, 4), 14);
    }

    #[test]
    fn square() {
        assert_eq!(square_area(5), 25);
    }
}
