# 06 · User Input & the Guessing Game

📖 Book: [ch. 2 Programming a Guessing Game](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html)

## The idea
```rust
use std::io::{self, BufRead};

let mut line = String::new();
io::stdin().lock().read_line(&mut line).expect("read failed"); // appends, keeps '\n'
let n: u32 = match line.trim().parse() {
    Ok(n) => n,
    Err(_) => { println!("not a number"); 0 }
};
```
- `read_line` **appends** to the String and keeps the newline, so `trim()` it.
  It returns `Ok(0)` at end of input (Ctrl-D in the terminal).
- `parse()` needs to know the target type: annotate the variable or use `parse::<u32>()`.
- `parse` returns `Result<T, E>`. Handle it with `match`, `unwrap_or(default)`, or
  (for now) `expect("msg")`. Lesson 14 covers this in depth.
- **Testable I/O:** write functions that take `&mut impl BufRead` rather than calling
  `stdin()` directly. Tests can pass `"42\n".as_bytes()`, and `main` passes `stdin().lock()`.
- This lesson uses its first external crate, `rand` (see `Cargo.toml`):
  `rand::random_range(1..=100)`. Add crates yourself with `cargo add <name>`.

## Coming from C/C++
| C/C++ | Rust |
|---|---|
| `scanf("%d", &n)`, ignoring the return value | `parse()` returns a `Result` you **must** deal with |
| `atoi("abc")` silently returns 0 | `"abc".parse::<i32>()` is `Err(...)` |
| `fgets(buf, sizeof buf, stdin)`, fixed buffer | `read_line(&mut String)`: grows as needed, no overflow |
| `std::getline(std::cin, s)` | `stdin().lock().read_line(&mut s)` (but it keeps the `\n`) |
| iostream exceptions/fail bits | `io::Result<T>` return values |
| `std::istream&` parameter for testability | `impl BufRead` parameter |

## Exercises
- `ex01_read_line`
- `ex02_parsing`
- `ex03_guessing_game`: then actually play it with `./x 06 ex03 run`

Run: `./x 06 ex01`
