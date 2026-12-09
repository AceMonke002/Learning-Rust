// ex03_guessing_game: the Book's chapter 2 game, made testable
//
// TODO 1: compare(guess, secret) -> std::cmp::Ordering (Less / Greater / Equal).
//         Hint: `guess.cmp(&secret)`.
// TODO 2: play(input, secret): keep reading lines from `input`.
//         - Lines that don't parse as a u32 print "Please type a number!" and
//           don't count as attempts.
//         - Valid guesses print "Too small!", "Too big!" or "You win!" (use
//           `match` on `compare`) and count as attempts.
//         - Return Some(attempts) on a correct guess, or None if the input runs
//           out first. `read_line` returns Ok(0) at end of input.
//
// Play: ./x 06 ex03 run
// Test: ./x 06 ex03

use std::cmp::Ordering;
use std::io::{self, BufRead};

fn compare(guess: u32, secret: u32) -> Ordering {
    guess.cmp(&secret)
}

fn play(input: &mut impl BufRead, secret: u32) -> Option<u32> {
    let mut attempts = 0;
    loop {
        println!("Please input your guess.");
        let mut line = String::new();
        let bytes = input.read_line(&mut line).expect("read failed");
        if bytes == 0 {
            return None;
        }
        let guess: u32 = match line.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Please type a number!");
                continue;
            }
        };
        attempts += 1;
        match compare(guess, secret) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                return Some(attempts);
            }
        }
    }
}

fn main() {
    println!("Guess the number (1-100)!");
    let secret: u32 = rand::random_range(1..=100);
    match play(&mut io::stdin().lock(), secret) {
        Some(n) => println!("Got it in {n} attempts."),
        None => println!("Giving up? The number was {secret}."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comparisons() {
        assert_eq!(compare(1, 5), Ordering::Less);
        assert_eq!(compare(9, 5), Ordering::Greater);
        assert_eq!(compare(5, 5), Ordering::Equal);
    }

    #[test]
    fn counts_attempts() {
        let mut input = "50\n25\n37\n".as_bytes();
        assert_eq!(play(&mut input, 37), Some(3));
    }

    #[test]
    fn ignores_garbage() {
        let mut input = "abc\n\n -3\n 10 \n".as_bytes();
        assert_eq!(play(&mut input, 10), Some(1));
    }

    #[test]
    fn runs_out_of_input() {
        let mut input = "1\n2\n".as_bytes();
        assert_eq!(play(&mut input, 9), None);
    }
}
