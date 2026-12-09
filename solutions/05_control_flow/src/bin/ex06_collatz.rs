// ex06_collatz: put it all together
//
// Collatz step: if n is even, n = n / 2; otherwise n = 3n + 1. Repeat until n == 1.
//
// TODO 1: collatz_steps(n): how many steps to reach 1 (n >= 1).
// TODO 2: longest_below(limit): the start value in 1..limit with the most
//         steps, as (start, steps). On a tie, keep the smaller start.
//
// Test: ./x 05 ex06

fn collatz_steps(n: u64) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = if n.is_multiple_of(2) {
            n / 2
        } else {
            3 * n + 1
        };
        steps += 1;
    }
    steps
}

fn longest_below(limit: u64) -> (u64, u32) {
    let mut best = (1, 0);
    for start in 1..limit {
        let steps = collatz_steps(start);
        if steps > best.1 {
            best = (start, steps);
        }
    }
    best
}

fn main() {
    println!("27 takes {} steps", collatz_steps(27));
    println!("{:?}", longest_below(10_000));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps() {
        assert_eq!(collatz_steps(1), 0);
        assert_eq!(collatz_steps(6), 8);
        assert_eq!(collatz_steps(27), 111);
    }

    #[test]
    fn longest() {
        assert_eq!(longest_below(10), (9, 19));
        assert_eq!(longest_below(1000), (871, 178));
    }
}
