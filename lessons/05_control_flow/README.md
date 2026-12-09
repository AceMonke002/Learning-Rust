# 05 · Control Flow

📖 Book: [ch. 3.5 Control Flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html)

## The idea
```rust
let label = if n < 0 { "neg" } else if n == 0 { "zero" } else { "pos" }; // if is an expression

let mut i = 0;
let found = loop {               // infinite loop; `break value` returns from it
    i += 1;
    if i * i > 50 { break i; }
};

while n > 0 { n /= 10; }

for i in 0..5 { }                // 0,1,2,3,4   (half-open range)
for i in 1..=5 { }               // 1..5 inclusive
for i in (1..=3).rev() { }       // 3,2,1

'outer: for x in 0..10 {         // loop labels
    for y in 0..10 {
        if x * y == 42 { break 'outer; }   // also `continue 'outer;`
    }
}
```
- The condition must be a `bool`. There's no truthiness.
- No parentheses around conditions, but braces are always required.
- Both `if` branches must have the same type when the `if` is used as a value.

## Coming from C/C++
| C/C++ | Rust |
|---|---|
| `if (n)` | `if n != 0`: ints aren't bools |
| `for (int i = 0; i < n; i++)` | `for i in 0..n` |
| `i++` | `i += 1` (no `++`/`--`) |
| `while (1)` / `for (;;)` | `loop`, which can also `break` with a value |
| `goto` / flag to exit nested loops | labeled `break 'outer` |
| `cond ? a : b` | `if cond { a } else { b }` |
| `do { } while (c);` | `loop { ...; if !c { break; } }` |
| `switch` | `match` (lesson 11): exhaustive, no fall-through |

The braces-always rule makes the classic `goto fail;` bug (an unbraced `if`
followed by two statements) impossible.

## Exercises
- `ex01_if_else`
- `ex02_if_expression`
- `ex03_loops`
- `ex04_labels`
- `ex05_fizzbuzz`
- `ex06_collatz`

**Fix the compiler error** (in `fix_errors/`):
- `fix01_if_types`
- `fix02_truthy`
- `fix03_c_style_for`

Run: `./x 05 ex01` · `./x 05 fix01`
