// ex05_fizzbuzz: the classic
//
// TODO 1: fizzbuzz(n): "FizzBuzz" if divisible by 15, "Fizz" by 3, "Buzz" by 5,
//         otherwise the number itself as text (`n.to_string()`).
//         `n % 3 == 0` works, but clippy prefers `n.is_multiple_of(3)`.
// TODO 2: fizzbuzz_upto(n): the results for 1..=n joined by single spaces.
//
// Test: ./x 05 ex05

fn fizzbuzz(n: u32) -> String {
    if n.is_multiple_of(3) && n.is_multiple_of(5) {
        "FizzBuzz".to_string()
    } else if n.is_multiple_of(5) {
        "Buzz".to_string()
    } else if n.is_multiple_of(3) {
        "Fizz".to_string()
    } else {
        n.to_string()
    }
}

fn fizzbuzz_upto(n: u32) -> String {
    let mut response = String::new();
    for i in 1 .. n + 1 {
        if !response.is_empty(){
            response += " ";
        }
        response += &fizzbuzz(i);
    }
    response
}

fn main() {
    println!("{}", fizzbuzz_upto(15));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single() {
        assert_eq!(fizzbuzz(1), "1");
        assert_eq!(fizzbuzz(9), "Fizz");
        assert_eq!(fizzbuzz(10), "Buzz");
        assert_eq!(fizzbuzz(30), "FizzBuzz");
    }

    #[test]
    fn sequence() {
        assert_eq!(
            fizzbuzz_upto(15),
            "1 2 Fizz 4 Buzz Fizz 7 8 Fizz Buzz 11 Fizz 13 14 FizzBuzz"
        );
        assert_eq!(fizzbuzz_upto(0), "");
    }
}
