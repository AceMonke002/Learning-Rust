// ex03_const_static: compile-time constants and statics
//
// TODO: give each item the right value, and implement `seconds_in_hours`.
//
// Test: ./x 02 ex03

const SECONDS_PER_MINUTE: u32 = 60; // TODO
const MINUTES_PER_HOUR: u32 = 60; // TODO
// TODO: define this from the two constants above (constants can use other constants)
const SECONDS_PER_HOUR: u32 = SECONDS_PER_MINUTE * MINUTES_PER_HOUR;
// TODO: one million, written with `_` digit separators so it's readable
const ONE_MILLION: u64 = 1_000_000;
// TODO: should be "rust-learning"
static APP_NAME: &str = "rust-learning";

/// Use SECONDS_PER_HOUR.
fn seconds_in_hours(hours: u32) -> u32 {
    hours * SECONDS_PER_HOUR
}

fn main() {
    println!("{APP_NAME}: {SECONDS_PER_HOUR} s/h, {ONE_MILLION}");
    println!("2 hours = {} s", seconds_in_hours(2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn per_hour() {
        assert_eq!(SECONDS_PER_HOUR, 3600);
    }

    #[test]
    fn million() {
        assert_eq!(ONE_MILLION, 1_000_000);
    }

    #[test]
    fn hours() {
        assert_eq!(seconds_in_hours(2), 7200);
    }

    #[test]
    fn name() {
        assert_eq!(APP_NAME, "rust-learning");
    }
}
